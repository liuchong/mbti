use crate::account_store::{
    AccountRepository, AccountSnapshot, AssessmentDraft, SqliteAccountRepository, StoredAssessment,
    TeamMember,
};
use crate::assessment::{
    create_report_id, normalize_question_count, parse_answers, question_count_from_query, score,
    serialize_report_answers, valid_report_id, CONTINUOUS_BASE_COUNT, CONTINUOUS_BATCH_SIZE,
    DEFAULT_QUESTION_COUNT,
};
use crate::content::{
    career_by_slug, growth_task_by_id, growth_task_lock_reason, personality_avatar_asset,
    valid_kind, valid_service_topic, valid_type_topic, MBTI_ICON_SVG, MBTI_LOGO_SVG,
    MIN_CHECKIN_PROOF_CHARS, PERSONALITY_ATLAS,
};
use crate::entitlement::{
    EntitlementProvider, EntitlementSnapshot, FeatureGate, LocalEntitlementProvider, PlanTier,
    FREE_CIRCLE_LIMIT,
};
use crate::export::{
    build_docx, build_pdf, build_share_card_svg, cached_export_in_dir, report_lines,
};
use crate::{app_ui, web_ui};
use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock, RwLock};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

static DATA_ROOT: OnceLock<RwLock<PathBuf>> = OnceLock::new();
static EMBEDDED_SERVER_PORT: Mutex<Option<u16>> = Mutex::new(None);
const MAX_HTTP_REQUEST_BYTES: usize = 4 * 1024 * 1024;

pub fn run_desktop_server() -> std::io::Result<()> {
    let data_dir = env::var("MBTI_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("data"));
    set_data_root(data_dir);
    initialize_account_storage()?;

    let addr = env::var("MBTI_ADDR").unwrap_or_else(|_| {
        let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
        format!("127.0.0.1:{port}")
    });
    let listener = TcpListener::bind(&addr)?;
    println!("MBTI running at http://{addr}");

    serve_listener(listener)
}

pub fn start_embedded_server(data_root: PathBuf) -> std::io::Result<u16> {
    set_data_root(data_root);
    initialize_account_storage()?;
    let mut state = EMBEDDED_SERVER_PORT
        .lock()
        .map_err(|_| std::io::Error::other("embedded server state poisoned"))?;
    if let Some(port) = *state {
        return Ok(port);
    }

    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    thread::Builder::new()
        .name("mbti-local-server".to_string())
        .spawn(move || {
            if let Err(error) = serve_listener(listener) {
                eprintln!("embedded MBTI server failed: {error}");
            }
        })?;
    *state = Some(port);
    Ok(port)
}

pub fn start_ephemeral_test_server(data_root: PathBuf) -> std::io::Result<u16> {
    set_data_root(data_root);
    initialize_account_storage()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    thread::Builder::new()
        .name("mbti-test-server".to_string())
        .spawn(move || {
            let _ = serve_listener(listener);
        })?;
    Ok(port)
}

pub fn set_data_root(data_root: PathBuf) {
    let root = DATA_ROOT.get_or_init(|| RwLock::new(PathBuf::from("data")));
    if let Ok(mut current) = root.write() {
        *current = data_root;
    }
}

pub fn data_root() -> PathBuf {
    DATA_ROOT
        .get_or_init(|| RwLock::new(PathBuf::from("data")))
        .read()
        .map(|root| root.clone())
        .unwrap_or_else(|_| PathBuf::from("data"))
}

pub fn account_repository() -> SqliteAccountRepository {
    SqliteAccountRepository::new(data_root().join("mbti-profiles.sqlite3"))
}

pub fn entitlement_provider() -> LocalEntitlementProvider {
    LocalEntitlementProvider::new(account_repository())
}

pub fn entitlement_snapshot() -> EntitlementSnapshot {
    entitlement_provider().snapshot()
}

pub fn initialize_account_storage() -> std::io::Result<()> {
    let repository = account_repository();
    repository
        .initialize()
        .map_err(|error| std::io::Error::other(format!("initialize profile database: {error}")))?;
    migrate_legacy_reports(&repository)
}

fn migrate_legacy_reports(repository: &SqliteAccountRepository) -> std::io::Result<()> {
    let account_id = repository
        .active_account_id()
        .map_err(|error| std::io::Error::other(format!("load active account: {error}")))?;
    let directory = report_storage_dir();
    let Ok(entries) = fs::read_dir(&directory) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) != Some("answers") {
            continue;
        }
        let Some(report_id) = path.file_stem().and_then(|value| value.to_str()) else {
            continue;
        };
        let Some(answers) = load_report_answers_from_file(report_id) else {
            continue;
        };
        let result = score(&answers);
        let completed_at = entry
            .metadata()
            .ok()
            .and_then(|metadata| metadata.modified().ok())
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|duration| duration.as_secs() as i64)
            .unwrap_or_default();
        let assessment = StoredAssessment {
            report_id: report_id.to_string(),
            account_id: account_id.clone(),
            kind: result.kind,
            confidence: result.confidence,
            question_count: answers.len(),
            answers,
            completed_at,
            revision: 1,
            sync_state: "pending".to_string(),
        };
        repository
            .import_legacy_assessment(&assessment)
            .map_err(|error| {
                std::io::Error::other(format!("migrate report {report_id}: {error}"))
            })?;
    }
    Ok(())
}

pub fn account_snapshot() -> Option<AccountSnapshot> {
    let repo = account_repository();
    if let Ok(snap) = repo.snapshot() {
        return Some(snap);
    }
    let _ = initialize_account_storage();
    repo.snapshot().ok()
}

pub fn report_storage_dir() -> PathBuf {
    data_root().join("reports")
}

pub fn save_report_answers(report_id: &str, answers: &HashMap<String, i32>) -> std::io::Result<()> {
    let dir = report_storage_dir();
    fs::create_dir_all(&dir)?;
    fs::write(
        dir.join(format!("{report_id}.answers")),
        serialize_report_answers(answers),
    )
}

fn load_report_answers_from_file(report_id: &str) -> Option<HashMap<String, i32>> {
    if !valid_report_id(report_id) {
        return None;
    }
    let content =
        fs::read_to_string(report_storage_dir().join(format!("{report_id}.answers"))).ok()?;
    let mut answers = HashMap::new();
    for line in content.lines() {
        let mut parts = line.splitn(2, '=');
        let key = parts.next().unwrap_or_default();
        let value = parts.next().unwrap_or_default();
        if key.starts_with('q') {
            if let Ok(number) = value.parse::<i32>() {
                answers.insert(key.to_string(), number.clamp(-3, 3));
            }
        }
    }
    if answers.is_empty() {
        None
    } else {
        Some(answers)
    }
}

pub fn load_report_answers(report_id: &str) -> Option<HashMap<String, i32>> {
    if !valid_report_id(report_id) {
        return None;
    }
    if let Ok(Some(stored)) = account_repository().find_assessment_by_id(report_id) {
        if !stored.answers.is_empty() {
            return Some(stored.answers);
        }
    }
    load_report_answers_from_file(report_id)
}

fn serve_listener(listener: TcpListener) -> std::io::Result<()> {
    for stream in listener.incoming().flatten() {
        match catch_unwind(AssertUnwindSafe(|| handle(stream))) {
            Ok(Ok(())) => {}
            Ok(Err(err)) => eprintln!("request failed: {err}"),
            Err(_) => eprintln!("request panicked; server kept alive"),
        }
    }
    Ok(())
}

fn content_length(head: &[u8]) -> std::io::Result<usize> {
    let head = String::from_utf8_lossy(head);
    for line in head.lines() {
        if let Some((name, value)) = line.split_once(':') {
            if name.trim().eq_ignore_ascii_case("content-length") {
                return value.trim().parse::<usize>().map_err(|_| {
                    std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        "invalid HTTP Content-Length",
                    )
                });
            }
        }
    }
    Ok(0)
}

pub fn read_http_request(reader: &mut impl Read) -> std::io::Result<Vec<u8>> {
    let mut request = Vec::with_capacity(8192);
    let mut expected_len = None;
    let mut chunk = [0_u8; 4096];

    loop {
        if expected_len.is_some_and(|expected| request.len() >= expected) {
            break;
        }
        let read = reader.read(&mut chunk)?;
        if read == 0 {
            break;
        }
        request.extend_from_slice(&chunk[..read]);
        if request.len() > MAX_HTTP_REQUEST_BYTES {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "HTTP request exceeds size limit",
            ));
        }
        if expected_len.is_none() {
            if let Some(header_end) = request.windows(4).position(|part| part == b"\r\n\r\n") {
                let body_len = content_length(&request[..header_end])?;
                let total = header_end + 4 + body_len;
                if total > MAX_HTTP_REQUEST_BYTES {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        "HTTP request body exceeds size limit",
                    ));
                }
                expected_len = Some(total);
            }
        }
    }

    let expected = expected_len.ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::UnexpectedEof,
            "HTTP headers were not received completely",
        )
    })?;
    if request.len() < expected {
        return Err(std::io::Error::new(
            std::io::ErrorKind::UnexpectedEof,
            "HTTP body was not received completely",
        ));
    }
    request.truncate(expected);
    Ok(request)
}

pub fn parse_form_fields(input: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for pair in input.split('&') {
        let Some((k, v)) = pair.split_once('=') else {
            continue;
        };
        let key = percent_decode(k);
        let value = percent_decode(v);
        if !key.is_empty() {
            map.insert(key, value);
        }
    }
    map
}

pub fn parse_query_params(query: &str) -> HashMap<String, String> {
    parse_form_fields(query)
}

pub fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                    out.push((hi << 4) | lo);
                    i += 3;
                } else {
                    out.push(b'%');
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn safe_redirect_target(raw: Option<&str>, fallback: &str) -> String {
    let Some(candidate) = raw.map(str::trim) else {
        return fallback.to_string();
    };
    if candidate.starts_with('/')
        && !candidate.starts_with("//")
        && !candidate.contains('\r')
        && !candidate.contains('\n')
    {
        candidate.to_string()
    } else {
        fallback.to_string()
    }
}

fn parse_team_members_from_fields(fields: &HashMap<String, String>) -> Vec<TeamMember> {
    let mut members = Vec::new();
    for idx in 1..=8 {
        let kind = fields
            .get(&format!("member_kind_{idx}"))
            .map(|s| s.trim().to_ascii_uppercase())
            .unwrap_or_default();
        if !valid_kind(&kind) {
            continue;
        }
        let name = fields
            .get(&format!("member_name_{idx}"))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("成员 {idx}"));
        let role = fields
            .get(&format!("member_role_{idx}"))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        members.push(TeamMember { name, role, kind });
    }
    members
}

fn handle(mut stream: TcpStream) -> std::io::Result<()> {
    let raw = read_http_request(&mut stream)?;
    let request = String::from_utf8_lossy(&raw).into_owned();
    let (head, body) = request.split_once("\r\n\r\n").unwrap_or((&request, ""));
    let request_line = head.lines().next().unwrap_or_default();
    let route: Vec<&str> = request_line.split_whitespace().collect();
    let method = route.first().copied().unwrap_or("GET");
    let target = route.get(1).copied().unwrap_or("/");
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let query_params = parse_query_params(query);
    let app_request = head.lines().any(|line| {
        line.get(..11)
            .map(|prefix| prefix.eq_ignore_ascii_case("user-agent:"))
            .unwrap_or(false)
            && line.contains("MBTIApp/")
    });

    let entitlement = entitlement_snapshot();
    let is_pro = entitlement.tier == PlanTier::Pro;

    match (method, path) {
        // ==================== Home ====================
        ("GET", "/") => {
            let snapshot = account_snapshot();
            let html = if app_request {
                app_ui::render_home_page(snapshot.as_ref(), &entitlement)
            } else {
                web_ui::render_home_page(snapshot.as_ref(), &entitlement)
            };
            respond_html(&mut stream, &html)
        }

        // ==================== Assessment ====================
        ("GET", "/test") => {
            let continuous = query_params.get("continuous").map(String::as_str) == Some("1");
            let restart = query_params.get("restart").map(String::as_str) == Some("1");
            let snapshot = account_snapshot();

            if continuous {
                if !is_pro {
                    let html = render_pro_gate_page(
                        app_request,
                        FeatureGate::DeepAssessment,
                        &entitlement,
                    );
                    return respond_html(&mut stream, &html);
                }
                let target_count = snapshot
                    .as_ref()
                    .and_then(|value| value.best.as_ref())
                    .filter(|best| best.question_count >= CONTINUOUS_BASE_COUNT)
                    .map(|best| best.question_count + CONTINUOUS_BATCH_SIZE);
                if restart {
                    if let (Ok(account_id), Some(target_count)) =
                        (account_repository().active_account_id(), target_count)
                    {
                        let _ = account_repository().clear_draft(&account_id, target_count);
                    }
                }
                let page = if app_request {
                    app_ui::render_continuous_test_page(snapshot.as_ref())
                } else {
                    web_ui::render_continuous_test_page(snapshot.as_ref())
                };
                if let Some(html) = page {
                    respond_html(&mut stream, &html)
                } else {
                    respond_redirect(&mut stream, "/")
                }
            } else {
                let question_count = question_count_from_query(query);
                if question_count > 40 && !is_pro {
                    let html = render_pro_gate_page(
                        app_request,
                        FeatureGate::DeepAssessment,
                        &entitlement,
                    );
                    return respond_html(&mut stream, &html);
                }
                if restart {
                    if let Ok(account_id) = account_repository().active_account_id() {
                        let _ = account_repository().clear_draft(&account_id, question_count);
                    }
                }
                let html = if app_request {
                    app_ui::render_test_page(question_count, snapshot.as_ref())
                } else {
                    web_ui::render_test_page(question_count, snapshot.as_ref())
                };
                respond_html(&mut stream, &html)
            }
        }

        ("POST", "/api/draft") => {
            let fields = parse_form_fields(body);
            let continuous = fields.get("continuous").map(String::as_str) == Some("1");
            let requested_count = fields
                .get("question_count")
                .and_then(|value| value.parse::<usize>().ok())
                .unwrap_or(DEFAULT_QUESTION_COUNT);
            let question_count = if continuous {
                requested_count.max(CONTINUOUS_BASE_COUNT + CONTINUOUS_BATCH_SIZE)
            } else {
                normalize_question_count(Some(requested_count))
            };
            let step = fields
                .get("step")
                .and_then(|value| value.parse::<usize>().ok())
                .unwrap_or_default()
                .min(if continuous {
                    CONTINUOUS_BATCH_SIZE - 1
                } else {
                    question_count.saturating_sub(1)
                });
            let answers = fields
                .iter()
                .filter_map(|(key, value)| {
                    if !key.starts_with('q') {
                        return None;
                    }
                    value
                        .parse::<i32>()
                        .ok()
                        .map(|val| (key.clone(), val.clamp(-3, 3)))
                })
                .collect::<HashMap<_, _>>();
            let repository = account_repository();
            let saved = repository.active_account_id().and_then(|account_id| {
                repository.save_draft(&AssessmentDraft {
                    account_id,
                    question_count,
                    step,
                    answers,
                    updated_at: now_unix_secs(),
                    revision: 1,
                })
            });
            match saved {
                Ok(()) => respond(
                    &mut stream,
                    "204 No Content",
                    "text/plain; charset=utf-8",
                    b"",
                    None,
                ),
                Err(error) => respond(
                    &mut stream,
                    "500 Internal Server Error",
                    "text/plain; charset=utf-8",
                    format!("save draft: {error}").as_bytes(),
                    None,
                ),
            }
        }

        ("POST", "/report") => {
            let continuous = query_params.get("continuous").map(String::as_str) == Some("1");
            let submitted_answers = parse_answers(body);
            let mut answers = if continuous {
                account_snapshot()
                    .and_then(|snapshot| snapshot.best)
                    .filter(|best| best.question_count >= CONTINUOUS_BASE_COUNT)
                    .map(|best| best.answers)
                    .unwrap_or_default()
            } else {
                HashMap::new()
            };
            answers.extend(submitted_answers);
            if answers.is_empty() {
                return respond(
                    &mut stream,
                    "400 Bad Request",
                    "text/plain; charset=utf-8",
                    b"No assessment answers submitted",
                    None,
                );
            }
            let result = score(&answers);
            let report_id = create_report_id(&answers, &result.kind);
            let saved = save_report_answers(&report_id, &answers).and_then(|_| {
                let repository = account_repository();
                let account_id = repository
                    .active_account_id()
                    .map_err(|error| std::io::Error::other(format!("active account: {error}")))?;
                repository
                    .record_assessment(&StoredAssessment {
                        report_id: report_id.clone(),
                        account_id: account_id.clone(),
                        kind: result.kind.clone(),
                        confidence: result.confidence,
                        question_count: answers.len(),
                        answers: answers.clone(),
                        completed_at: now_unix_secs(),
                        revision: 1,
                        sync_state: "pending".to_string(),
                    })
                    .and_then(|_| repository.clear_draft(&account_id, answers.len()))
                    .map_err(|error| std::io::Error::other(format!("save profile result: {error}")))
            });
            match saved {
                Ok(()) => respond_redirect(&mut stream, &format!("/report/{report_id}")),
                Err(err) => respond(
                    &mut stream,
                    "500 Internal Server Error",
                    "text/plain; charset=utf-8",
                    format!("failed to save report: {err}").as_bytes(),
                    None,
                ),
            }
        }

        // ==================== Report Exports & Share Card ====================
        ("GET", path) if path.starts_with("/report/") && path.ends_with("/card.svg") => {
            if !is_pro {
                let html = render_pro_gate_page(
                    app_request,
                    FeatureGate::ReportExportsAndCard,
                    &entitlement,
                );
                return respond(
                    &mut stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                );
            }
            let report_id = path
                .trim_start_matches("/report/")
                .strip_suffix("/card.svg")
                .unwrap_or_default();
            if let Some(answers) = load_report_answers(report_id) {
                let result = score(&answers);
                let svg = build_share_card_svg(&result);
                let disposition = if query_params.get("download").map(String::as_str) == Some("1") {
                    Some(format!(
                        "attachment; filename=\"mbti-{}-{report_id}.svg\"",
                        result.kind
                    ))
                } else {
                    None
                };
                respond(
                    &mut stream,
                    "200 OK",
                    "image/svg+xml; charset=utf-8",
                    svg.as_bytes(),
                    disposition.as_deref(),
                )
            } else {
                respond(
                    &mut stream,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    b"Report not found",
                    None,
                )
            }
        }

        ("GET", path)
            if path.starts_with("/report/")
                && (path.ends_with("/export.docx") || path.ends_with("/export.pdf")) =>
        {
            if !is_pro {
                let html = render_pro_gate_page(
                    app_request,
                    FeatureGate::ReportExportsAndCard,
                    &entitlement,
                );
                return respond(
                    &mut stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                );
            }
            let trimmed = path.trim_start_matches("/report/");
            let (report_id, format) = if let Some(id) = trimmed.strip_suffix("/export.docx") {
                (id, "docx")
            } else if let Some(id) = trimmed.strip_suffix("/export.pdf") {
                (id, "pdf")
            } else {
                ("", "")
            };
            if let Some(answers) = load_report_answers(report_id) {
                let result = score(&answers);
                if let Some(bytes) =
                    cached_export_in_dir(&report_storage_dir(), report_id, &result, format)
                {
                    let (content_type, extension) = if format == "docx" {
                        ("application/vnd.openxmlformats-officedocument.wordprocessingml.document", "docx")
                    } else {
                        ("application/pdf", "pdf")
                    };
                    return respond(
                        &mut stream,
                        "200 OK",
                        content_type,
                        &bytes,
                        Some(&format!(
                            "attachment; filename=\"mbti-{}-{report_id}.{extension}\"",
                            result.kind
                        )),
                    );
                }
            }
            respond(
                &mut stream,
                "404 Not Found",
                "text/plain; charset=utf-8",
                b"Report export not found",
                None,
            )
        }

        ("GET", path) if path.starts_with("/report/") => {
            let report_id = path.trim_start_matches("/report/").trim_end_matches('/');
            if let Some(answers) = load_report_answers(report_id) {
                let result = score(&answers);
                let html = if app_request {
                    app_ui::render_report_page(&answers, &result, Some(report_id), &entitlement)
                } else {
                    web_ui::render_report_page(&answers, &result, Some(report_id), &entitlement)
                };
                respond_html(&mut stream, &html)
            } else {
                respond(
                    &mut stream,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    b"Report not found",
                    None,
                )
            }
        }

        ("POST", "/export.docx") => {
            if !is_pro {
                let html = render_pro_gate_page(
                    app_request,
                    FeatureGate::ReportExportsAndCard,
                    &entitlement,
                );
                return respond(
                    &mut stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                );
            }
            let answers = parse_answers(body);
            let result = score(&answers);
            let bytes = build_docx(&report_lines(&result));
            respond(
                &mut stream,
                "200 OK",
                "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
                &bytes,
                Some(&format!(
                    "attachment; filename=\"mbti-{}.docx\"",
                    result.kind
                )),
            )
        }

        ("POST", "/export.pdf") => {
            if !is_pro {
                let html = render_pro_gate_page(
                    app_request,
                    FeatureGate::ReportExportsAndCard,
                    &entitlement,
                );
                return respond(
                    &mut stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                );
            }
            let answers = parse_answers(body);
            let result = score(&answers);
            let bytes = build_pdf(&report_lines(&result));
            respond(
                &mut stream,
                "200 OK",
                "application/pdf",
                &bytes,
                Some(&format!(
                    "attachment; filename=\"mbti-{}.pdf\"",
                    result.kind
                )),
            )
        }

        // ==================== History & Accounts & Backup ====================
        ("GET", "/history") => {
            let snapshot = account_snapshot();
            let html = if app_request {
                app_ui::render_history_page(snapshot.as_ref(), &entitlement)
            } else {
                web_ui::render_history_page(snapshot.as_ref(), &entitlement)
            };
            respond_html(&mut stream, &html)
        }

        ("GET", "/accounts") => {
            if let Some(snapshot) = account_snapshot() {
                let notice = query_params.get("notice").map(String::as_str);
                let error = query_params.get("error").map(String::as_str);
                let html = if app_request {
                    app_ui::render_accounts_page(&snapshot, &entitlement, notice, error)
                } else {
                    web_ui::render_accounts_page(&snapshot, &entitlement, notice, error)
                };
                respond_html(&mut stream, &html)
            } else {
                respond(
                    &mut stream,
                    "500 Internal Server Error",
                    "text/plain; charset=utf-8",
                    b"Profile database unavailable",
                    None,
                )
            }
        }

        ("POST", "/accounts/create") => {
            let fields = parse_form_fields(body);
            let name = fields
                .get("display_name")
                .map(String::as_str)
                .unwrap_or_default();
            match account_repository().create_account(name) {
                Ok(_) => respond_redirect(&mut stream, "/"),
                Err(error) => respond(
                    &mut stream,
                    "500 Internal Server Error",
                    "text/plain; charset=utf-8",
                    format!("create account: {error}").as_bytes(),
                    None,
                ),
            }
        }

        ("POST", "/accounts/switch") => {
            let fields = parse_form_fields(body);
            let id = fields
                .get("account_id")
                .map(String::as_str)
                .unwrap_or_default();
            match account_repository().switch_account(id) {
                Ok(()) => respond_redirect(&mut stream, "/"),
                Err(_) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "text/plain; charset=utf-8",
                    b"Unknown account",
                    None,
                ),
            }
        }

        ("POST", "/accounts/rename") => {
            let fields = parse_form_fields(body);
            let id = fields
                .get("account_id")
                .map(String::as_str)
                .unwrap_or_default();
            let name = fields
                .get("display_name")
                .map(String::as_str)
                .unwrap_or_default();
            match account_repository().rename_account(id, name) {
                Ok(()) => respond_redirect(&mut stream, "/accounts?notice=renamed"),
                Err(_) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "text/plain; charset=utf-8",
                    b"Unable to rename account",
                    None,
                ),
            }
        }

        ("POST", "/accounts/delete") => {
            let fields = parse_form_fields(body);
            let id = fields
                .get("account_id")
                .map(String::as_str)
                .unwrap_or_default();
            match account_repository().delete_account(id) {
                Ok(()) => respond_redirect(&mut stream, "/accounts?notice=deleted"),
                Err(_) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "text/plain; charset=utf-8",
                    b"Cannot delete the last remaining account or unknown account",
                    None,
                ),
            }
        }

        ("GET", "/accounts/backup.json") => match account_repository().export_backup_json() {
            Ok(json) => respond(
                &mut stream,
                "200 OK",
                "application/json; charset=utf-8",
                json.as_bytes(),
                Some("attachment; filename=\"mbti-local-backup.json\""),
            ),
            Err(error) => respond(
                &mut stream,
                "500 Internal Server Error",
                "text/plain; charset=utf-8",
                format!("backup failed: {error}").as_bytes(),
                None,
            ),
        },

        ("POST", "/accounts/restore") => {
            let trimmed = body.trim();
            let raw_json = if trimmed.starts_with('{') {
                trimmed.to_string()
            } else {
                let fields = parse_form_fields(body);
                fields.get("backup_json").cloned().unwrap_or_default()
            };
            match account_repository().import_backup_json(&raw_json) {
                Ok(summary) => {
                    if trimmed.starts_with('{') {
                        let resp = format!(
                            "{{\"ok\":true,\"accounts\":{},\"assessments\":{},\"contacts\":{},\"teams\":{},\"checkins\":{},\"notes\":{}}}",
                            summary.accounts_imported,
                            summary.assessments_imported,
                            summary.contacts_imported,
                            summary.teams_imported,
                            summary.checkins_imported,
                            summary.notes_imported
                        );
                        respond(
                            &mut stream,
                            "200 OK",
                            "application/json; charset=utf-8",
                            resp.as_bytes(),
                            None,
                        )
                    } else {
                        respond_redirect(&mut stream, "/accounts?notice=restored")
                    }
                }
                Err(error) => {
                    if trimmed.starts_with('{') {
                        respond(
                            &mut stream,
                            "400 Bad Request",
                            "text/plain; charset=utf-8",
                            error.as_bytes(),
                            None,
                        )
                    } else {
                        respond_redirect(&mut stream, "/accounts?error=invalid_backup")
                    }
                }
            }
        }

        // ==================== Types & Topics ====================
        ("GET", "/types") => {
            let html = if app_request {
                app_ui::render_types_page()
            } else {
                web_ui::render_types_page()
            };
            respond_html(&mut stream, &html)
        }

        ("GET", path) if path.starts_with("/type/") => {
            let parts: Vec<&str> = path
                .trim_start_matches("/type/")
                .trim_end_matches('/')
                .split('/')
                .collect();
            let kind = parts
                .first()
                .map(|s| s.to_ascii_uppercase())
                .unwrap_or_default();
            let topic = parts.get(1).copied();
            if valid_kind(&kind) && parts.len() <= 2 && topic.map(valid_type_topic).unwrap_or(true)
            {
                let html = if app_request {
                    app_ui::render_type_page(&kind, topic, &entitlement)
                } else {
                    web_ui::render_type_page(&kind, topic, &entitlement)
                };
                respond_html(&mut stream, &html)
            } else {
                respond(
                    &mut stream,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    b"Personality page not found",
                    None,
                )
            }
        }

        // ==================== Careers Explorer ====================
        ("GET", "/careers") => {
            let snapshot = account_snapshot();
            let cat = query_params.get("category").map(String::as_str);
            let kind = query_params.get("kind").map(String::as_str);
            let q = query_params.get("q").map(String::as_str);
            let html = if app_request {
                app_ui::render_careers_page(cat, kind, q, snapshot.as_ref(), &entitlement)
            } else {
                web_ui::render_careers_page(cat, kind, q, snapshot.as_ref(), &entitlement)
            };
            respond_html(&mut stream, &html)
        }

        ("GET", path) if path.starts_with("/careers/") => {
            let slug = path.trim_start_matches("/careers/").trim_end_matches('/');
            if let Some(entry) = career_by_slug(slug) {
                let snapshot = account_snapshot();
                let html = if app_request {
                    app_ui::render_career_detail_page(entry, snapshot.as_ref(), &entitlement)
                } else {
                    web_ui::render_career_detail_page(entry, snapshot.as_ref(), &entitlement)
                };
                respond_html(&mut stream, &html)
            } else {
                respond(
                    &mut stream,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    b"Career not found",
                    None,
                )
            }
        }

        // ==================== Compatibility ====================
        ("GET", "/compatibility") => {
            let snapshot = account_snapshot();
            let html = if app_request {
                app_ui::render_compatibility_landing(snapshot.as_ref())
            } else {
                web_ui::render_compatibility_landing(snapshot.as_ref())
            };
            respond_html(&mut stream, &html)
        }

        ("GET", path) if path.starts_with("/compatibility/") => {
            let parts: Vec<&str> = path
                .trim_start_matches("/compatibility/")
                .trim_end_matches('/')
                .split('/')
                .collect();
            let left = parts
                .first()
                .map(|s| s.to_ascii_uppercase())
                .unwrap_or_default();
            let right = parts
                .get(1)
                .map(|s| s.to_ascii_uppercase())
                .unwrap_or_default();
            if parts.len() == 2 && valid_kind(&left) && valid_kind(&right) {
                let html = if app_request {
                    app_ui::render_compatibility_page(&left, &right, &entitlement)
                } else {
                    web_ui::render_compatibility_page(&left, &right, &entitlement)
                };
                respond_html(&mut stream, &html)
            } else {
                respond(
                    &mut stream,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    b"Personality pairing not found",
                    None,
                )
            }
        }

        // ==================== Side-by-side Compare ====================
        ("GET", "/compare") => {
            let left = query_params
                .get("left")
                .map(|s| s.to_ascii_uppercase())
                .filter(|s| valid_kind(s));
            let right = query_params
                .get("right")
                .map(|s| s.to_ascii_uppercase())
                .filter(|s| valid_kind(s));
            let html = if app_request {
                app_ui::render_compare_page(left.as_deref(), right.as_deref())
            } else {
                web_ui::render_compare_page(left.as_deref(), right.as_deref())
            };
            respond_html(&mut stream, &html)
        }

        ("GET", path) if path.starts_with("/compare/") => {
            let parts: Vec<&str> = path
                .trim_start_matches("/compare/")
                .trim_end_matches('/')
                .split('/')
                .collect();
            let left = parts
                .first()
                .map(|s| s.to_ascii_uppercase())
                .unwrap_or_default();
            let right = parts
                .get(1)
                .map(|s| s.to_ascii_uppercase())
                .unwrap_or_default();
            if parts.len() == 2 && valid_kind(&left) && valid_kind(&right) {
                let html = if app_request {
                    app_ui::render_compare_page(Some(&left), Some(&right))
                } else {
                    web_ui::render_compare_page(Some(&left), Some(&right))
                };
                respond_html(&mut stream, &html)
            } else {
                respond(
                    &mut stream,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    b"Compare types not found",
                    None,
                )
            }
        }

        // ==================== Relationship Circle ====================
        ("GET", "/circle") => {
            let snapshot = account_snapshot();
            let notice = query_params.get("notice").map(String::as_str);
            let html = if app_request {
                app_ui::render_circle_page(snapshot.as_ref(), &entitlement, notice)
            } else {
                web_ui::render_circle_page(snapshot.as_ref(), &entitlement, notice)
            };
            respond_html(&mut stream, &html)
        }

        ("POST", "/circle/add") => {
            let fields = parse_form_fields(body);
            let name = fields.get("name").map(String::as_str).unwrap_or_default();
            let relation_role = fields
                .get("relation_role")
                .map(String::as_str)
                .unwrap_or("friend");
            let kind = fields
                .get("kind")
                .map(|s| s.trim().to_ascii_uppercase())
                .unwrap_or_default();
            let note = fields.get("note").map(String::as_str).unwrap_or_default();
            if !valid_kind(&kind) {
                return respond(
                    &mut stream,
                    "400 Bad Request",
                    "text/plain; charset=utf-8",
                    b"Invalid MBTI type",
                    None,
                );
            }
            if !is_pro {
                let current_count = account_snapshot()
                    .map(|s| s.circle_contacts.len())
                    .unwrap_or(0);
                if current_count >= FREE_CIRCLE_LIMIT {
                    return respond_redirect(&mut stream, "/circle?notice=pro_limit");
                }
            }
            let repo = account_repository();
            let added = repo
                .active_account_id()
                .and_then(|acc| repo.add_circle_contact(&acc, name, relation_role, &kind, note));
            match added {
                Ok(_) => respond_redirect(&mut stream, "/circle?notice=added"),
                Err(_) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "text/plain; charset=utf-8",
                    b"Unable to add contact",
                    None,
                ),
            }
        }

        ("POST", "/circle/delete") => {
            let fields = parse_form_fields(body);
            let contact_id = fields
                .get("contact_id")
                .map(String::as_str)
                .unwrap_or_default();
            let repo = account_repository();
            let _ = repo
                .active_account_id()
                .and_then(|acc| repo.delete_circle_contact(&acc, contact_id));
            respond_redirect(&mut stream, "/circle")
        }

        // ==================== Team Dynamics Analyzer ====================
        ("GET", "/team") => {
            let snapshot = account_snapshot();
            let selected_id = query_params.get("id").map(String::as_str);
            let from_circle = query_params.get("from_circle").map(String::as_str) == Some("1");
            let error = query_params.get("error").map(String::as_str);
            let html = if app_request {
                app_ui::render_team_page(
                    snapshot.as_ref(),
                    &entitlement,
                    selected_id,
                    from_circle,
                    None,
                    error,
                )
            } else {
                web_ui::render_team_page(
                    snapshot.as_ref(),
                    &entitlement,
                    selected_id,
                    from_circle,
                    None,
                    error,
                )
            };
            respond_html(&mut stream, &html)
        }

        ("POST", "/team/analyze") => {
            let snapshot = account_snapshot();
            let fields = parse_form_fields(body);
            let members = parse_team_members_from_fields(&fields);
            let (preview, error) = if members.len() >= 2 {
                (Some(members), None)
            } else {
                (None, Some("need_two"))
            };
            let html = if app_request {
                app_ui::render_team_page(
                    snapshot.as_ref(),
                    &entitlement,
                    None,
                    false,
                    preview.as_deref(),
                    error,
                )
            } else {
                web_ui::render_team_page(
                    snapshot.as_ref(),
                    &entitlement,
                    None,
                    false,
                    preview.as_deref(),
                    error,
                )
            };
            respond_html(&mut stream, &html)
        }

        ("POST", "/team/save") => {
            if !is_pro {
                let html = render_pro_gate_page(
                    app_request,
                    FeatureGate::CircleAndTeamTools,
                    &entitlement,
                );
                return respond(
                    &mut stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                );
            }
            let fields = parse_form_fields(body);
            let name = fields
                .get("team_name")
                .map(String::as_str)
                .unwrap_or("未命名团队");
            let members = parse_team_members_from_fields(&fields);
            if members.len() < 2 {
                return respond_redirect(&mut stream, "/team?error=need_two");
            }
            let repo = account_repository();
            match repo
                .active_account_id()
                .and_then(|acc| repo.save_team_workspace(&acc, name, &members))
            {
                Ok(ws) => respond_redirect(&mut stream, &format!("/team?id={}", ws.id)),
                Err(_) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "text/plain; charset=utf-8",
                    b"Failed to save team",
                    None,
                ),
            }
        }

        ("POST", "/team/delete") => {
            let fields = parse_form_fields(body);
            let team_id = fields
                .get("team_id")
                .map(String::as_str)
                .unwrap_or_default();
            let repo = account_repository();
            let _ = repo
                .active_account_id()
                .and_then(|acc| repo.delete_team_workspace(&acc, team_id));
            respond_redirect(&mut stream, "/team")
        }

        // ==================== Growth Check-ins & Observation Journal ====================
        ("GET", "/journal") => {
            let snapshot = account_snapshot();
            let kind_override = query_params
                .get("kind")
                .map(|s| s.to_ascii_uppercase())
                .filter(|s| valid_kind(s));
            let category_filter = query_params.get("category").map(String::as_str);
            let notice = query_params.get("notice").map(String::as_str);
            let html = if app_request {
                app_ui::render_journal_page(
                    snapshot.as_ref(),
                    &entitlement,
                    kind_override.as_deref(),
                    category_filter,
                    notice,
                )
            } else {
                web_ui::render_journal_page(
                    snapshot.as_ref(),
                    &entitlement,
                    kind_override.as_deref(),
                    category_filter,
                    notice,
                )
            };
            respond_html(&mut stream, &html)
        }

        ("POST", "/journal/start") => {
            if !is_pro {
                let html =
                    render_pro_gate_page(app_request, FeatureGate::GrowthJournal, &entitlement);
                return respond(
                    &mut stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                );
            }
            let fields = parse_form_fields(body);
            let kind = fields
                .get("kind")
                .map(|s| s.trim().to_ascii_uppercase())
                .filter(|s| valid_kind(s))
                .unwrap_or_else(|| "INTP".to_string());
            let repo = account_repository();
            let _ = repo
                .active_account_id()
                .and_then(|acc| repo.start_growth_plan(&acc, &kind));
            respond_redirect(&mut stream, &format!("/journal?kind={kind}&notice=started"))
        }

        ("POST", "/journal/reset") => {
            if !is_pro {
                let html =
                    render_pro_gate_page(app_request, FeatureGate::GrowthJournal, &entitlement);
                return respond(
                    &mut stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                );
            }
            let fields = parse_form_fields(body);
            let kind = fields
                .get("kind")
                .map(|s| s.trim().to_ascii_uppercase())
                .filter(|s| valid_kind(s))
                .unwrap_or_else(|| "INTP".to_string());
            let repo = account_repository();
            let _ = repo
                .active_account_id()
                .and_then(|acc| repo.reset_growth_plan(&acc, &kind));
            respond_redirect(&mut stream, &format!("/journal?kind={kind}&notice=reset"))
        }

        ("POST", "/journal/checkin") => {
            if !is_pro {
                let html =
                    render_pro_gate_page(app_request, FeatureGate::GrowthJournal, &entitlement);
                return respond(
                    &mut stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                );
            }
            let fields = parse_form_fields(body);
            let kind = fields
                .get("kind")
                .map(|s| s.trim().to_ascii_uppercase())
                .filter(|s| valid_kind(s))
                .unwrap_or_else(|| "INTP".to_string());
            let task_id = fields
                .get("task_id")
                .map(String::as_str)
                .unwrap_or_default();
            let completed = fields.get("completed").map(String::as_str) == Some("1");
            let proof_note = fields
                .get("proof_note")
                .map(|s| s.trim())
                .unwrap_or_default();
            let feeling = fields.get("feeling").map(String::as_str).unwrap_or("great");
            let sync_note = fields.get("sync_note").map(String::as_str) == Some("1");

            let Some(task) = growth_task_by_id(&kind, task_id) else {
                return respond_redirect(&mut stream, &format!("/journal?kind={kind}"));
            };

            let repo = account_repository();
            if completed {
                // Safeguard 1: Sequential stage unlock verification
                let completed_ids: std::collections::HashSet<String> = account_snapshot()
                    .map(|snap| {
                        snap.growth_checkins
                            .iter()
                            .filter(|c| c.kind == kind && c.completed)
                            .map(|c| c.task_id.clone())
                            .collect()
                    })
                    .unwrap_or_default();
                if growth_task_lock_reason(&kind, task_id, &completed_ids).is_some() {
                    return respond_redirect(
                        &mut stream,
                        &format!("/journal?kind={kind}&notice=locked"),
                    );
                }
                // Safeguard 2: Mandatory real completion reflection (>= 8 chars)
                if proof_note.chars().count() < MIN_CHECKIN_PROOF_CHARS {
                    return respond_redirect(
                        &mut stream,
                        &format!("/journal?kind={kind}&notice=need_proof"),
                    );
                }
                let _ = repo.active_account_id().and_then(|acc| {
                    repo.record_growth_checkin(&acc, &kind, task_id, true, proof_note, feeling)?;
                    if sync_note {
                        let energy = match feeling {
                            "great" => "high",
                            "retry" => "drained",
                            _ => "steady",
                        };
                        let note_title = format!("成长打卡：{}", task.title);
                        let _ =
                            repo.add_growth_note(&acc, "growth", energy, &note_title, proof_note);
                    }
                    Ok(())
                });
                respond_redirect(&mut stream, &format!("/journal?kind={kind}&notice=checked"))
            } else {
                let _ = repo.active_account_id().and_then(|acc| {
                    repo.record_growth_checkin(&acc, &kind, task_id, false, "", "")
                });
                respond_redirect(
                    &mut stream,
                    &format!("/journal?kind={kind}&notice=unchecked"),
                )
            }
        }

        ("POST", "/journal/note") => {
            if !is_pro {
                let html =
                    render_pro_gate_page(app_request, FeatureGate::GrowthJournal, &entitlement);
                return respond(
                    &mut stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                );
            }
            let fields = parse_form_fields(body);
            let category = fields
                .get("category")
                .map(String::as_str)
                .unwrap_or("growth");
            let energy_level = fields
                .get("energy_level")
                .map(String::as_str)
                .unwrap_or("steady");
            let title = fields.get("title").map(String::as_str).unwrap_or_default();
            let note_body = fields.get("body").map(String::as_str).unwrap_or_default();
            let repo = account_repository();
            let _ = repo.active_account_id().and_then(|acc| {
                repo.add_growth_note(&acc, category, energy_level, title, note_body)
            });
            respond_redirect(&mut stream, "/journal")
        }

        ("POST", "/journal/delete-note") => {
            let fields = parse_form_fields(body);
            let note_id = fields
                .get("note_id")
                .map(String::as_str)
                .unwrap_or_default();
            let repo = account_repository();
            let _ = repo
                .active_account_id()
                .and_then(|acc| repo.delete_growth_note(&acc, note_id));
            respond_redirect(&mut stream, "/journal")
        }

        // ==================== Services, Theory, Pro, Privacy ====================
        ("GET", "/services") => {
            let snapshot = account_snapshot();
            let html = if app_request {
                app_ui::render_services_page(None, snapshot.as_ref(), &entitlement)
            } else {
                web_ui::render_services_page(None, snapshot.as_ref(), &entitlement)
            };
            respond_html(&mut stream, &html)
        }

        ("GET", path) if path.starts_with("/services/") => {
            let topic = path.trim_start_matches("/services/").trim_end_matches('/');
            if valid_service_topic(topic) {
                let snapshot = account_snapshot();
                let html = if app_request {
                    app_ui::render_services_page(Some(topic), snapshot.as_ref(), &entitlement)
                } else {
                    web_ui::render_services_page(Some(topic), snapshot.as_ref(), &entitlement)
                };
                respond_html(&mut stream, &html)
            } else {
                respond(
                    &mut stream,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    b"Consulting service not found",
                    None,
                )
            }
        }

        ("GET", "/theory") => {
            let html = if app_request {
                app_ui::render_theory_page()
            } else {
                web_ui::render_theory_page()
            };
            respond_html(&mut stream, &html)
        }

        ("GET", "/pro") => {
            let html = if app_request {
                app_ui::render_pro_page(&entitlement)
            } else {
                web_ui::render_pro_page(&entitlement)
            };
            respond_html(&mut stream, &html)
        }

        ("POST", "/pro/mode") => {
            let fields = parse_form_fields(body);
            let tier_raw = fields.get("tier").map(String::as_str).unwrap_or("pro");
            let redirect_to = safe_redirect_target(fields.get("next").map(String::as_str), "/pro");
            let provider = entitlement_provider();
            if tier_raw == "reset" {
                let _ = provider.clear_preview_tier();
            } else if let Some(tier) = PlanTier::parse(tier_raw) {
                let _ = provider.set_preview_tier(tier);
            }
            respond_redirect(&mut stream, &redirect_to)
        }

        ("GET", "/privacy") => {
            let html = if app_request {
                app_ui::render_privacy_page()
            } else {
                web_ui::render_privacy_page()
            };
            respond_html(&mut stream, &html)
        }

        // ==================== Assets & Health ====================
        ("GET", "/assets/app.css") => respond(
            &mut stream,
            "200 OK",
            "text/css; charset=utf-8",
            web_ui::CSS.as_bytes(),
            None,
        ),
        ("GET", "/assets/app-native.css") => respond(
            &mut stream,
            "200 OK",
            "text/css; charset=utf-8",
            app_ui::CSS.as_bytes(),
            None,
        ),
        ("GET", "/assets/personality-atlas.png") => {
            respond(&mut stream, "200 OK", "image/png", PERSONALITY_ATLAS, None)
        }
        ("GET", path) if path.starts_with("/assets/personality-avatars/") => {
            let kind = path
                .trim_start_matches("/assets/personality-avatars/")
                .strip_suffix(".webp")
                .unwrap_or_default();
            if let Some(bytes) = personality_avatar_asset(kind) {
                respond(&mut stream, "200 OK", "image/webp", bytes, None)
            } else {
                respond(
                    &mut stream,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    b"Personality avatar not found",
                    None,
                )
            }
        }
        ("GET", "/assets/mbti-icon.svg") => respond(
            &mut stream,
            "200 OK",
            "image/svg+xml; charset=utf-8",
            MBTI_ICON_SVG.as_bytes(),
            None,
        ),
        ("GET", "/assets/mbti-logo.svg") => respond(
            &mut stream,
            "200 OK",
            "image/svg+xml; charset=utf-8",
            MBTI_LOGO_SVG.as_bytes(),
            None,
        ),
        ("GET", "/health") => respond(
            &mut stream,
            "200 OK",
            "text/plain; charset=utf-8",
            b"ok",
            None,
        ),

        _ => respond(
            &mut stream,
            "404 Not Found",
            "text/plain; charset=utf-8",
            b"Not found",
            None,
        ),
    }
}

fn render_pro_gate_page(
    app_request: bool,
    gate: FeatureGate,
    entitlement: &EntitlementSnapshot,
) -> String {
    if app_request {
        app_ui::render_pro_gate_page(gate, entitlement)
    } else {
        web_ui::render_pro_gate_page(gate, entitlement)
    }
}

fn now_unix_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or_default()
}

fn respond_html(stream: &mut TcpStream, html: &str) -> std::io::Result<()> {
    respond(
        stream,
        "200 OK",
        "text/html; charset=utf-8",
        html.as_bytes(),
        None,
    )
}

fn respond_redirect(stream: &mut TcpStream, location: &str) -> std::io::Result<()> {
    let body = format!("See other: {location}");
    let headers = format!(
        "HTTP/1.1 303 See Other\r\nLocation: {location}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\n\r\n",
        body.len()
    );
    stream.write_all(headers.as_bytes())?;
    stream.write_all(body.as_bytes())?;
    stream.flush()
}

fn respond(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &[u8],
    disposition: Option<&str>,
) -> std::io::Result<()> {
    let mut headers = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\n",
        body.len()
    );
    if let Some(disposition) = disposition {
        headers.push_str(&format!("Content-Disposition: {disposition}\r\n"));
    }
    headers.push_str("\r\n");
    stream.write_all(headers.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    struct ChunkedReader<'a> {
        data: &'a [u8],
        pos: usize,
        max_chunk: usize,
    }

    impl<'a> Read for ChunkedReader<'a> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.pos >= self.data.len() {
                return Ok(0);
            }
            let n = buf
                .len()
                .min(self.max_chunk)
                .min(self.data.len() - self.pos);
            buf[..n].copy_from_slice(&self.data[self.pos..self.pos + n]);
            self.pos += n;
            Ok(n)
        }
    }

    #[test]
    fn reads_fragmented_120_question_post_body_completely() {
        let body = (1..=120)
            .map(|n| format!("q{n}=-2"))
            .collect::<Vec<_>>()
            .join("&");
        let req = format!(
            "POST /report HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        );
        let mut reader = ChunkedReader {
            data: req.as_bytes(),
            pos: 0,
            max_chunk: 29,
        };
        let received = read_http_request(&mut reader).expect("complete fragmented request");
        assert_eq!(received, req.as_bytes());
    }

    #[test]
    fn rejects_truncated_or_oversized_http_requests() {
        let truncated = b"POST /report HTTP/1.1\r\nContent-Length: 500\r\n\r\nq1=1";
        let mut reader = &truncated[..];
        assert!(read_http_request(&mut reader).is_err());

        let oversized = format!(
            "POST /report HTTP/1.1\r\nContent-Length: {}\r\n\r\n",
            MAX_HTTP_REQUEST_BYTES + 1
        );
        let mut reader2 = oversized.as_bytes();
        assert!(read_http_request(&mut reader2).is_err());
    }

    #[test]
    fn percent_decode_and_safe_redirect_block_injections() {
        assert_eq!(
            percent_decode("hello+world%21%E4%B8%AD%E6%96%87"),
            "hello world!中文"
        );
        assert_eq!(percent_decode("bad%ZZhex"), "bad%ZZhex");

        assert_eq!(safe_redirect_target(Some("/pro?ok=1"), "/"), "/pro?ok=1");
        assert_eq!(
            safe_redirect_target(Some("//evil.example/x"), "/pro"),
            "/pro"
        );
        assert_eq!(
            safe_redirect_target(Some("https://evil.example"), "/pro"),
            "/pro"
        );
        assert_eq!(
            safe_redirect_target(Some("/ok\r\nSet-Cookie: a=1"), "/pro"),
            "/pro"
        );
    }
}
