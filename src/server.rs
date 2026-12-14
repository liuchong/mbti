use crate::account_store::{
    AccountRepository, AccountSnapshot, AssessmentDraft, SqliteAccountRepository, StoredAssessment,
    TeamMember,
};
use crate::assessment::{
    create_report_id, normalize_question_count, parse_answers, question_count_from_query, score,
    serialize_report_answers, valid_report_id, CONTINUOUS_BASE_COUNT, CONTINUOUS_BATCH_SIZE,
    DEFAULT_QUESTION_COUNT,
};
use crate::billing::{process_webhook_event, verify_webhook_signature, BillingWebhookEvent};
use crate::content::{
    career_by_slug, growth_task_by_id, growth_task_lock_reason, personality_avatar_asset,
    valid_kind, valid_service_topic, valid_type_topic, MBTI_ICON_SVG, MBTI_LOGO_SVG,
    MIN_CHECKIN_PROOF_CHARS, PERSONALITY_ATLAS,
};
use crate::entitlement::{
    mask_receipt_ref, normalize_plan_code, CommercialConfig, EntitlementSnapshot,
    EntitlementStatus, FeatureGate, LocalEntitlementProvider, PlanTier, PurchaseGrant,
    FREE_ACCOUNT_LIMIT, FREE_CIRCLE_LIMIT,
};
use crate::export::{
    build_docx, build_pdf, build_share_card_svg, cached_export_in_dir, report_lines,
};
use crate::license::verify_license;
use crate::{app_ui, web_ui};
use serde::Serialize;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock, RwLock};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

static DATA_ROOT: OnceLock<RwLock<PathBuf>> = OnceLock::new();
static EMBEDDED_SERVER_PORT: Mutex<Option<u16>> = Mutex::new(None);
static ACTIVE_REQUESTS: AtomicUsize = AtomicUsize::new(0);
const MAX_HTTP_REQUEST_BYTES: usize = 4 * 1024 * 1024;
const MAX_CONCURRENT_REQUESTS: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClientPlatform {
    Web,
    Android,
    Ios,
}

impl ClientPlatform {
    pub fn is_app(self) -> bool {
        !matches!(self, Self::Web)
    }
}

pub fn detect_client_platform(user_agent: &str) -> ClientPlatform {
    if !user_agent.contains("MBTIApp/") {
        ClientPlatform::Web
    } else if user_agent.contains("(iOS)") {
        ClientPlatform::Ios
    } else {
        ClientPlatform::Android
    }
}

#[derive(Clone, Debug)]
pub struct ServerContext {
    pub data_root: PathBuf,
    pub commercial: CommercialConfig,
}

impl ServerContext {
    pub fn repository(&self) -> SqliteAccountRepository {
        SqliteAccountRepository::new(self.data_root.join("mbti-profiles.sqlite3"))
    }

    pub fn entitlement_provider(&self) -> LocalEntitlementProvider {
        LocalEntitlementProvider::with_config(self.repository(), self.commercial.clone())
    }

    pub fn report_dir(&self) -> PathBuf {
        self.data_root.join("reports")
    }
}

pub fn run_desktop_server() -> std::io::Result<()> {
    let data_dir = env::var("MBTI_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("data"));
    set_data_root(data_dir.clone());
    initialize_account_storage()?;
    let ctx = Arc::new(ServerContext {
        data_root: data_dir,
        commercial: CommercialConfig::from_env(),
    });

    let addr = env::var("MBTI_ADDR").unwrap_or_else(|_| {
        let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
        format!("127.0.0.1:{port}")
    });
    let listener = TcpListener::bind(&addr)?;
    println!("MBTI running at http://{addr}");

    serve_listener(listener, ctx)
}

pub fn start_embedded_server(data_root: PathBuf) -> std::io::Result<u16> {
    set_data_root(data_root.clone());
    initialize_account_storage()?;
    let mut state = EMBEDDED_SERVER_PORT
        .lock()
        .map_err(|_| std::io::Error::other("embedded server state poisoned"))?;
    if let Some(port) = *state {
        return Ok(port);
    }

    let ctx = Arc::new(ServerContext {
        data_root,
        commercial: CommercialConfig::from_env(),
    });
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    thread::Builder::new()
        .name("mbti-local-server".to_string())
        .spawn(move || {
            if let Err(error) = serve_listener(listener, ctx) {
                eprintln!("embedded MBTI server failed: {error}");
            }
        })?;
    *state = Some(port);
    Ok(port)
}

pub fn start_ephemeral_test_server(data_root: PathBuf) -> std::io::Result<u16> {
    start_ephemeral_test_server_with_config(
        data_root,
        CommercialConfig {
            default_tier: PlanTier::Pro,
            preview_switch_enabled: true,
            ..CommercialConfig::default()
        },
    )
}

pub fn start_ephemeral_test_server_with_config(
    data_root: PathBuf,
    commercial: CommercialConfig,
) -> std::io::Result<u16> {
    set_data_root(data_root.clone());
    initialize_account_storage_in(&data_root)?;
    let ctx = Arc::new(ServerContext {
        data_root,
        commercial,
    });
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    thread::Builder::new()
        .name("mbti-test-server".to_string())
        .spawn(move || {
            let _ = serve_listener(listener, ctx);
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

pub fn sync_native_store_entitlement(
    provider_name: &str,
    plan_code: &str,
    product_id: &str,
    receipt_ref: &str,
    purchased_at: i64,
    expires_at: Option<i64>,
    auto_renew: bool,
) -> rusqlite::Result<()> {
    let repo = account_repository();
    repo.initialize()?;
    let provider = LocalEntitlementProvider::new(repo);
    let snap = provider.snapshot_at(now_unix_secs());
    let norm_plan = normalize_plan_code(plan_code, expires_at);
    if snap.status == EntitlementStatus::Active
        && snap.provider == provider_name
        && snap.receipt_ref.as_deref() == Some(receipt_ref.trim())
        && snap.plan_code == norm_plan
        && snap.expires_at == expires_at
        && snap.auto_renew == auto_renew
    {
        return Ok(());
    }
    let _ = provider.activate_grant(&PurchaseGrant {
        provider: provider_name.to_string(),
        plan_code: norm_plan,
        product_id: product_id.to_string(),
        receipt_ref: receipt_ref.to_string(),
        purchased_at,
        expires_at,
        auto_renew,
        event_id: None,
        note: "应用商店已购项目同步".to_string(),
    })?;
    Ok(())
}

pub fn clear_native_store_entitlement(provider_name: &str, reason: &str) -> rusqlite::Result<()> {
    let repo = account_repository();
    repo.initialize()?;
    let provider = LocalEntitlementProvider::new(repo);
    provider.sync_store_entitlement(provider_name, None, reason)
}

pub fn initialize_account_storage() -> std::io::Result<()> {
    initialize_account_storage_in(&data_root())
}

fn initialize_account_storage_in(root: &Path) -> std::io::Result<()> {
    let repository = SqliteAccountRepository::new(root.join("mbti-profiles.sqlite3"));
    repository
        .initialize()
        .map_err(|error| std::io::Error::other(format!("initialize profile database: {error}")))?;
    migrate_legacy_reports(&repository, &root.join("reports"))
}

fn migrate_legacy_reports(
    repository: &SqliteAccountRepository,
    directory: &Path,
) -> std::io::Result<()> {
    let account_id = repository
        .active_account_id()
        .map_err(|error| std::io::Error::other(format!("load active account: {error}")))?;
    let Ok(entries) = fs::read_dir(directory) else {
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
        let Some(answers) = load_report_answers_from_dir(directory, report_id) else {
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

fn account_snapshot_in(ctx: &ServerContext) -> Option<AccountSnapshot> {
    let repo = ctx.repository();
    if let Ok(snap) = repo.snapshot() {
        return Some(snap);
    }
    let _ = initialize_account_storage_in(&ctx.data_root);
    repo.snapshot().ok()
}

fn save_report_answers_in(
    ctx: &ServerContext,
    report_id: &str,
    answers: &HashMap<String, i32>,
) -> std::io::Result<()> {
    let dir = ctx.report_dir();
    fs::create_dir_all(&dir)?;
    fs::write(
        dir.join(format!("{report_id}.answers")),
        serialize_report_answers(answers),
    )
}

fn load_report_answers_from_dir(dir: &Path, report_id: &str) -> Option<HashMap<String, i32>> {
    if !valid_report_id(report_id) {
        return None;
    }
    let content = fs::read_to_string(dir.join(format!("{report_id}.answers"))).ok()?;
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

fn load_report_answers_in(ctx: &ServerContext, report_id: &str) -> Option<HashMap<String, i32>> {
    if !valid_report_id(report_id) {
        return None;
    }
    if let Ok(Some(stored)) = ctx.repository().find_assessment_by_id(report_id) {
        if !stored.answers.is_empty() {
            return Some(stored.answers);
        }
    }
    load_report_answers_from_dir(&ctx.report_dir(), report_id)
}

struct RequestSlotGuard;

impl Drop for RequestSlotGuard {
    fn drop(&mut self) {
        ACTIVE_REQUESTS.fetch_sub(1, Ordering::AcqRel);
    }
}

fn serve_listener(listener: TcpListener, ctx: Arc<ServerContext>) -> std::io::Result<()> {
    for mut stream in listener.incoming().flatten() {
        if ACTIVE_REQUESTS.load(Ordering::Acquire) >= MAX_CONCURRENT_REQUESTS {
            let _ = respond(
                &mut stream,
                "503 Service Unavailable",
                "text/plain; charset=utf-8",
                b"Server busy, please retry",
                None,
            );
            continue;
        }
        ACTIVE_REQUESTS.fetch_add(1, Ordering::AcqRel);
        let ctx_cloned = Arc::clone(&ctx);
        if thread::Builder::new()
            .name("mbti-http-worker".to_string())
            .spawn(move || {
                let _guard = RequestSlotGuard;
                let _ = stream.set_nodelay(true);
                let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
                let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
                match catch_unwind(AssertUnwindSafe(|| handle(stream, &ctx_cloned))) {
                    Ok(Ok(())) => {}
                    Ok(Err(err)) => eprintln!("request failed: {err}"),
                    Err(_) => eprintln!("request panicked; server kept alive"),
                }
            })
            .is_err()
        {
            ACTIVE_REQUESTS.fetch_sub(1, Ordering::AcqRel);
        }
    }
    Ok(())
}

fn header_value<'a>(head: &'a str, target_name: &str) -> Option<&'a str> {
    for line in head.lines().skip(1) {
        if let Some((name, value)) = line.split_once(':') {
            if name.trim().eq_ignore_ascii_case(target_name) {
                return Some(value.trim());
            }
        }
    }
    None
}

fn content_length(head: &[u8]) -> std::io::Result<usize> {
    let head = String::from_utf8_lossy(head);
    if let Some(raw) = header_value(&head, "content-length") {
        return raw.parse::<usize>().map_err(|_| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "invalid HTTP Content-Length",
            )
        });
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

#[derive(Serialize)]
struct EntitlementTransactionDto {
    id: String,
    provider: String,
    plan_code: String,
    product_id: String,
    action: String,
    receipt_ref: String,
    purchased_at: i64,
    expires_at: Option<i64>,
    note: String,
    created_at: i64,
}

#[derive(Serialize)]
struct EntitlementApiResponse {
    tier: &'static str,
    status: &'static str,
    plan_code: String,
    product_id: Option<String>,
    provider: String,
    source: String,
    receipt_ref: Option<String>,
    purchased_at: Option<i64>,
    expires_at: Option<i64>,
    auto_renew: bool,
    preview_switch_enabled: bool,
    transactions: Vec<EntitlementTransactionDto>,
}

fn handle(mut stream: TcpStream, ctx: &ServerContext) -> std::io::Result<()> {
    let raw = read_http_request(&mut stream)?;
    let header_split = raw
        .windows(4)
        .position(|part| part == b"\r\n\r\n")
        .unwrap_or(raw.len());
    let head = String::from_utf8_lossy(&raw[..header_split]).into_owned();
    let body_bytes = if header_split + 4 <= raw.len() {
        &raw[header_split + 4..]
    } else {
        &[][..]
    };
    let body = String::from_utf8_lossy(body_bytes);

    let request_line = head.lines().next().unwrap_or_default();
    let route: Vec<&str> = request_line.split_whitespace().collect();
    let method = route.first().copied().unwrap_or("GET");
    let target = route.get(1).copied().unwrap_or("/");
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let query_params = parse_query_params(query);

    let user_agent = header_value(&head, "user-agent").unwrap_or_default();
    let platform = detect_client_platform(user_agent);
    let app_request = platform.is_app();

    let provider = ctx.entitlement_provider();
    let entitlement = provider.snapshot_at(now_unix_secs());
    let is_pro = entitlement.tier == PlanTier::Pro;

    match (method, path) {
        // ==================== Home ====================
        ("GET", "/") => {
            let snapshot = account_snapshot_in(ctx);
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
            let snapshot = account_snapshot_in(ctx);

            if continuous {
                if !is_pro {
                    let html = render_pro_gate_page(
                        app_request,
                        FeatureGate::DeepAssessment,
                        &entitlement,
                        "/test?continuous=1",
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
                        (ctx.repository().active_account_id(), target_count)
                    {
                        let _ = ctx.repository().clear_draft(&account_id, target_count);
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
                        &format!("/test?questions={question_count}"),
                    );
                    return respond_html(&mut stream, &html);
                }
                if restart {
                    if let Ok(account_id) = ctx.repository().active_account_id() {
                        let _ = ctx.repository().clear_draft(&account_id, question_count);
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
            let fields = parse_form_fields(&body);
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
            if !is_pro && (continuous || question_count > 40) {
                return respond(
                    &mut stream,
                    "402 Payment Required",
                    "text/plain; charset=utf-8",
                    b"Pro entitlement required for deep assessment drafts",
                    None,
                );
            }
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
            let repository = ctx.repository();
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
            let submitted_answers = parse_answers(&body);
            if !is_pro && (continuous || submitted_answers.len() > 40) {
                let html = render_pro_gate_page(
                    app_request,
                    FeatureGate::DeepAssessment,
                    &entitlement,
                    "/test?questions=80",
                );
                return respond(
                    &mut stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                );
            }
            let mut answers = if continuous {
                account_snapshot_in(ctx)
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
            if !is_pro && answers.len() > 40 {
                let html = render_pro_gate_page(
                    app_request,
                    FeatureGate::DeepAssessment,
                    &entitlement,
                    "/test?questions=80",
                );
                return respond(
                    &mut stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                );
            }
            let result = score(&answers);
            let report_id = create_report_id(&answers, &result.kind);
            let saved = save_report_answers_in(ctx, &report_id, &answers).and_then(|_| {
                let repository = ctx.repository();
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
                    path,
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
            if let Some(answers) = load_report_answers_in(ctx, report_id) {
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
                    path,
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
            if let Some(answers) = load_report_answers_in(ctx, report_id) {
                let result = score(&answers);
                if let Some(bytes) =
                    cached_export_in_dir(&ctx.report_dir(), report_id, &result, format)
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
            if let Some(answers) = load_report_answers_in(ctx, report_id) {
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
                    "/pro",
                );
                return respond(
                    &mut stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                );
            }
            let answers = parse_answers(&body);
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
                    "/pro",
                );
                return respond(
                    &mut stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                );
            }
            let answers = parse_answers(&body);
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
            let snapshot = account_snapshot_in(ctx);
            let html = if app_request {
                app_ui::render_history_page(snapshot.as_ref(), &entitlement)
            } else {
                web_ui::render_history_page(snapshot.as_ref(), &entitlement)
            };
            respond_html(&mut stream, &html)
        }

        ("GET", "/accounts") => {
            if let Some(snapshot) = account_snapshot_in(ctx) {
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
            if !is_pro {
                let count = account_snapshot_in(ctx)
                    .map(|s| s.accounts.len())
                    .unwrap_or(0);
                if count >= FREE_ACCOUNT_LIMIT {
                    return respond_redirect(&mut stream, "/accounts?notice=pro_limit");
                }
            }
            let fields = parse_form_fields(&body);
            let name = fields
                .get("display_name")
                .map(String::as_str)
                .unwrap_or_default();
            match ctx.repository().create_account(name) {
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
            let fields = parse_form_fields(&body);
            let id = fields
                .get("account_id")
                .map(String::as_str)
                .unwrap_or_default();
            match ctx.repository().switch_account(id) {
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
            let fields = parse_form_fields(&body);
            let id = fields
                .get("account_id")
                .map(String::as_str)
                .unwrap_or_default();
            let name = fields
                .get("display_name")
                .map(String::as_str)
                .unwrap_or_default();
            match ctx.repository().rename_account(id, name) {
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
            let fields = parse_form_fields(&body);
            let id = fields
                .get("account_id")
                .map(String::as_str)
                .unwrap_or_default();
            match ctx.repository().delete_account(id) {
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

        ("GET", "/accounts/backup.json") => match ctx.repository().export_backup_json() {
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
                let fields = parse_form_fields(&body);
                fields.get("backup_json").cloned().unwrap_or_default()
            };
            match ctx.repository().import_backup_json(&raw_json) {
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
                web_ui::render_types_page(&entitlement)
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
            let snapshot = account_snapshot_in(ctx);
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
                let snapshot = account_snapshot_in(ctx);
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
            let snapshot = account_snapshot_in(ctx);
            let html = if app_request {
                app_ui::render_compatibility_landing(snapshot.as_ref())
            } else {
                web_ui::render_compatibility_landing(snapshot.as_ref(), &entitlement)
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
                web_ui::render_compare_page(left.as_deref(), right.as_deref(), &entitlement)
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
                    web_ui::render_compare_page(Some(&left), Some(&right), &entitlement)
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
            let snapshot = account_snapshot_in(ctx);
            let notice = query_params.get("notice").map(String::as_str);
            let html = if app_request {
                app_ui::render_circle_page(snapshot.as_ref(), &entitlement, notice)
            } else {
                web_ui::render_circle_page(snapshot.as_ref(), &entitlement, notice)
            };
            respond_html(&mut stream, &html)
        }

        ("POST", "/circle/add") => {
            let fields = parse_form_fields(&body);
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
                let current_count = account_snapshot_in(ctx)
                    .map(|s| s.circle_contacts.len())
                    .unwrap_or(0);
                if current_count >= FREE_CIRCLE_LIMIT {
                    return respond_redirect(&mut stream, "/circle?notice=pro_limit");
                }
            }
            let repo = ctx.repository();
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
            let fields = parse_form_fields(&body);
            let contact_id = fields
                .get("contact_id")
                .map(String::as_str)
                .unwrap_or_default();
            let repo = ctx.repository();
            let _ = repo
                .active_account_id()
                .and_then(|acc| repo.delete_circle_contact(&acc, contact_id));
            respond_redirect(&mut stream, "/circle")
        }

        // ==================== Team Dynamics Analyzer ====================
        ("GET", "/team") => {
            let snapshot = account_snapshot_in(ctx);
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
            let snapshot = account_snapshot_in(ctx);
            let fields = parse_form_fields(&body);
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
                    "/team",
                );
                return respond(
                    &mut stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                );
            }
            let fields = parse_form_fields(&body);
            let name = fields
                .get("team_name")
                .map(String::as_str)
                .unwrap_or("未命名团队");
            let members = parse_team_members_from_fields(&fields);
            if members.len() < 2 {
                return respond_redirect(&mut stream, "/team?error=need_two");
            }
            let repo = ctx.repository();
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
            let fields = parse_form_fields(&body);
            let team_id = fields
                .get("team_id")
                .map(String::as_str)
                .unwrap_or_default();
            let repo = ctx.repository();
            let _ = repo
                .active_account_id()
                .and_then(|acc| repo.delete_team_workspace(&acc, team_id));
            respond_redirect(&mut stream, "/team")
        }

        // ==================== Growth Check-ins & Observation Journal ====================
        ("GET", "/journal") => {
            let snapshot = account_snapshot_in(ctx);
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
                let html = render_pro_gate_page(
                    app_request,
                    FeatureGate::GrowthJournal,
                    &entitlement,
                    "/journal",
                );
                return respond(
                    &mut stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                );
            }
            let fields = parse_form_fields(&body);
            let kind = fields
                .get("kind")
                .map(|s| s.trim().to_ascii_uppercase())
                .filter(|s| valid_kind(s))
                .unwrap_or_else(|| "INTP".to_string());
            let repo = ctx.repository();
            let _ = repo
                .active_account_id()
                .and_then(|acc| repo.start_growth_plan(&acc, &kind));
            respond_redirect(&mut stream, &format!("/journal?kind={kind}&notice=started"))
        }

        ("POST", "/journal/reset") => {
            if !is_pro {
                let html = render_pro_gate_page(
                    app_request,
                    FeatureGate::GrowthJournal,
                    &entitlement,
                    "/journal",
                );
                return respond(
                    &mut stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                );
            }
            let fields = parse_form_fields(&body);
            let kind = fields
                .get("kind")
                .map(|s| s.trim().to_ascii_uppercase())
                .filter(|s| valid_kind(s))
                .unwrap_or_else(|| "INTP".to_string());
            let repo = ctx.repository();
            let _ = repo
                .active_account_id()
                .and_then(|acc| repo.reset_growth_plan(&acc, &kind));
            respond_redirect(&mut stream, &format!("/journal?kind={kind}&notice=reset"))
        }

        ("POST", "/journal/checkin") => {
            if !is_pro {
                let html = render_pro_gate_page(
                    app_request,
                    FeatureGate::GrowthJournal,
                    &entitlement,
                    "/journal",
                );
                return respond(
                    &mut stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                );
            }
            let fields = parse_form_fields(&body);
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

            let repo = ctx.repository();
            if completed {
                let completed_ids: std::collections::HashSet<String> = account_snapshot_in(ctx)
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
                let html = render_pro_gate_page(
                    app_request,
                    FeatureGate::GrowthJournal,
                    &entitlement,
                    "/journal",
                );
                return respond(
                    &mut stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                );
            }
            let fields = parse_form_fields(&body);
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
            let repo = ctx.repository();
            let _ = repo.active_account_id().and_then(|acc| {
                repo.add_growth_note(&acc, category, energy_level, title, note_body)
            });
            respond_redirect(&mut stream, "/journal")
        }

        ("POST", "/journal/delete-note") => {
            if !is_pro {
                let html = render_pro_gate_page(
                    app_request,
                    FeatureGate::GrowthJournal,
                    &entitlement,
                    "/journal",
                );
                return respond(
                    &mut stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                );
            }
            let fields = parse_form_fields(&body);
            let note_id = fields
                .get("note_id")
                .map(String::as_str)
                .unwrap_or_default();
            let repo = ctx.repository();
            let _ = repo
                .active_account_id()
                .and_then(|acc| repo.delete_growth_note(&acc, note_id));
            respond_redirect(&mut stream, "/journal")
        }

        // ==================== Services, Theory, Pro, Privacy, Terms, Billing ====================
        ("GET", "/services") => {
            let snapshot = account_snapshot_in(ctx);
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
                let snapshot = account_snapshot_in(ctx);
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
                web_ui::render_theory_page(&entitlement)
            };
            respond_html(&mut stream, &html)
        }

        ("GET", "/pro") => {
            let notice = query_params.get("notice").map(String::as_str);
            let error = query_params.get("error").map(String::as_str);
            let next = query_params
                .get("next")
                .map(|s| safe_redirect_target(Some(s), "/pro"));
            let gate = query_params.get("gate").map(String::as_str);
            let txs = provider.recent_transactions(8);
            let html = if app_request {
                app_ui::render_pro_page(
                    platform,
                    &entitlement,
                    provider.config(),
                    &txs,
                    notice,
                    error,
                    next.as_deref(),
                    gate,
                )
            } else {
                web_ui::render_pro_page(
                    &entitlement,
                    provider.config(),
                    &txs,
                    notice,
                    error,
                    next.as_deref(),
                    gate,
                )
            };
            respond_html(&mut stream, &html)
        }

        ("POST", "/pro/mode") => {
            if !entitlement.preview_switch_enabled {
                return respond(
                    &mut stream,
                    "403 Forbidden",
                    "text/plain; charset=utf-8",
                    b"Preview switch is disabled in commercial mode",
                    None,
                );
            }
            let fields = parse_form_fields(&body);
            let tier_raw = fields.get("tier").map(String::as_str).unwrap_or("pro");
            let redirect_to = safe_redirect_target(fields.get("next").map(String::as_str), "/pro");
            if tier_raw == "reset" {
                let _ = provider.clear_preview_tier();
            } else if let Some(tier) = PlanTier::parse(tier_raw) {
                let _ = provider.set_preview_tier(tier);
            }
            respond_redirect(&mut stream, &redirect_to)
        }

        ("POST", "/pro/activate") => {
            if platform == ClientPlatform::Ios {
                return respond(
                    &mut stream,
                    "403 Forbidden",
                    "text/plain; charset=utf-8",
                    b"Offline license activation is disabled on iOS; use App Store in-app purchase",
                    None,
                );
            }
            let fields = parse_form_fields(&body);
            let license_key = fields
                .get("license_key")
                .map(String::as_str)
                .unwrap_or_default();
            let next_target = safe_redirect_target(fields.get("next").map(String::as_str), "/pro");
            let pubkey = provider
                .config()
                .license_pubkey_hex
                .as_deref()
                .unwrap_or_default();
            match verify_license(pubkey, license_key, now_unix_secs()) {
                Ok(payload) => {
                    let grant = payload.to_purchase_grant();
                    match provider.activate_grant(&grant) {
                        Ok(_) => {
                            let dest = if next_target == "/pro" {
                                "/pro?notice=activated".to_string()
                            } else {
                                next_target
                            };
                            respond_redirect(&mut stream, &dest)
                        }
                        Err(err) => respond(
                            &mut stream,
                            "500 Internal Server Error",
                            "text/plain; charset=utf-8",
                            format!("activate license: {err}").as_bytes(),
                            None,
                        ),
                    }
                }
                Err(err) => {
                    respond_redirect(&mut stream, &format!("/pro?error={}", err.query_code()))
                }
            }
        }

        ("POST", "/pro/restore") => {
            let now = now_unix_secs();
            let refreshed = provider.snapshot_at(now);
            if refreshed.status == EntitlementStatus::Expired {
                let stored_status = ctx
                    .repository()
                    .get_entitlement_value("active_status")
                    .ok()
                    .flatten();
                if stored_status.as_deref() == Some("active") {
                    let _ = provider.mark_expired(
                        &refreshed.provider,
                        refreshed.receipt_ref.as_deref().unwrap_or(""),
                        refreshed.expires_at,
                        "权益刷新检测到订阅已到期",
                        None,
                    );
                }
            }
            let notice = match refreshed.status {
                EntitlementStatus::Active | EntitlementStatus::Preview => "restored_active",
                EntitlementStatus::Expired => "restored_expired",
                EntitlementStatus::Revoked => "restored_revoked",
                EntitlementStatus::Free => "restored_free",
            };
            respond_redirect(&mut stream, &format!("/pro?notice={notice}"))
        }

        ("GET", "/api/entitlement") => {
            let txs = provider
                .recent_transactions(10)
                .into_iter()
                .map(|tx| EntitlementTransactionDto {
                    id: tx.id,
                    provider: tx.provider,
                    plan_code: tx.plan_code,
                    product_id: tx.product_id,
                    action: tx.action,
                    receipt_ref: mask_receipt_ref(&tx.receipt_ref),
                    purchased_at: tx.purchased_at,
                    expires_at: tx.expires_at,
                    note: tx.note,
                    created_at: tx.created_at,
                })
                .collect();
            let resp = EntitlementApiResponse {
                tier: entitlement.tier.as_str(),
                status: entitlement.status.as_str(),
                plan_code: entitlement.plan_code.clone(),
                product_id: entitlement.product_id.clone(),
                provider: entitlement.provider.clone(),
                source: entitlement.source.clone(),
                receipt_ref: entitlement.receipt_ref.as_deref().map(mask_receipt_ref),
                purchased_at: entitlement.purchased_at,
                expires_at: entitlement.expires_at,
                auto_renew: entitlement.auto_renew,
                preview_switch_enabled: entitlement.preview_switch_enabled,
                transactions: txs,
            };
            let json = serde_json::to_string_pretty(&resp).unwrap_or_else(|_| "{}".to_string());
            respond(
                &mut stream,
                "200 OK",
                "application/json; charset=utf-8",
                json.as_bytes(),
                None,
            )
        }

        ("POST", "/api/billing/webhook") => {
            let Some(secret) = provider.config().webhook_secret.as_deref() else {
                return respond(
                    &mut stream,
                    "503 Service Unavailable",
                    "application/json; charset=utf-8",
                    br#"{"ok":false,"error":"billing webhook secret not configured"}"#,
                    None,
                );
            };
            let sig = header_value(&head, "x-mbti-signature").unwrap_or_default();
            let now = now_unix_secs();
            if let Err(err) = verify_webhook_signature(secret, sig, body_bytes, now) {
                let payload = serde_json::json!({ "ok": false, "error": err });
                return respond(
                    &mut stream,
                    "401 Unauthorized",
                    "application/json; charset=utf-8",
                    payload.to_string().as_bytes(),
                    None,
                );
            }
            let event: BillingWebhookEvent = match serde_json::from_slice(body_bytes) {
                Ok(v) => v,
                Err(err) => {
                    let payload =
                        serde_json::json!({ "ok": false, "error": format!("invalid json: {err}") });
                    return respond(
                        &mut stream,
                        "400 Bad Request",
                        "application/json; charset=utf-8",
                        payload.to_string().as_bytes(),
                        None,
                    );
                }
            };
            match process_webhook_event(&provider, provider.config(), &event, now) {
                Ok(outcome) => {
                    let json = serde_json::to_string(&outcome).unwrap_or_else(|_| "{}".to_string());
                    respond(
                        &mut stream,
                        "200 OK",
                        "application/json; charset=utf-8",
                        json.as_bytes(),
                        None,
                    )
                }
                Err(err) => {
                    let payload = serde_json::json!({ "ok": false, "error": err });
                    respond(
                        &mut stream,
                        "400 Bad Request",
                        "application/json; charset=utf-8",
                        payload.to_string().as_bytes(),
                        None,
                    )
                }
            }
        }

        ("GET", "/privacy") => {
            let html = if app_request {
                app_ui::render_privacy_page(provider.config().support_email.as_deref())
            } else {
                web_ui::render_privacy_page(
                    &entitlement,
                    provider.config().support_email.as_deref(),
                )
            };
            respond_html(&mut stream, &html)
        }

        ("GET", "/terms") => {
            let html = if app_request {
                app_ui::render_terms_page(provider.config().support_email.as_deref())
            } else {
                web_ui::render_terms_page(&entitlement, provider.config().support_email.as_deref())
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
    next_path: &str,
) -> String {
    if app_request {
        app_ui::render_pro_gate_page(gate, entitlement, next_path)
    } else {
        web_ui::render_pro_gate_page(gate, entitlement, next_path)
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
        "HTTP/1.1 303 See Other\r\nLocation: {location}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: SAMEORIGIN\r\nReferrer-Policy: no-referrer\r\n\r\n",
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
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: SAMEORIGIN\r\nReferrer-Policy: no-referrer\r\n",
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

    #[test]
    fn detects_client_platforms_consistently() {
        assert_eq!(
            detect_client_platform("Mozilla/5.0 (Macintosh; Intel Mac OS X)"),
            ClientPlatform::Web
        );
        assert_eq!(
            detect_client_platform("Mozilla/5.0 MBTIApp/1.0 (iOS)"),
            ClientPlatform::Ios
        );
        assert_eq!(
            detect_client_platform("Mozilla/5.0 MBTIApp/1.0 (Android)"),
            ClientPlatform::Android
        );
        assert_eq!(
            detect_client_platform("Mozilla/5.0 MBTIApp/1.0"),
            ClientPlatform::Android
        );
    }
}
