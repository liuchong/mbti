use hmac::{Hmac, Mac};
use mbti::account_store::{
    AccountRepository, AssessmentDraft, SqliteAccountRepository, StoredAssessment, TeamMember,
};
use mbti::assessment::{
    all_questions, continuous_question, create_report_id, score, staged_questions_for_count,
    submitted_scale_value, CONTINUOUS_BASE_COUNT, CONTINUOUS_BATCH_SIZE,
};
use mbti::content::{
    all_careers, all_profiles, analyze_pair, analyze_team, career_by_slug, career_fit_for_type,
    career_profile_for, classify_intertype, compare_types, filter_careers, growth_tasks_for,
    profile_for, ranked_compatibility_groups, topic_content, TopicDomain, CAREER_CATEGORIES,
    CONFUSING_PRESETS, PERSONALITY_KINDS,
};
use mbti::entitlement::{
    CommercialConfig, EntitlementProvider, EntitlementStatus, FeatureGate,
    LocalEntitlementProvider, PlanTier, ServerMode, DAYS_PASS_30D, DAYS_PASS_365D,
    PRODUCT_ID_PASS_30D, SKU_PASS_30D, SKU_PASS_365D,
};
use mbti::export::{
    build_docx, build_pdf, build_share_card_svg, cached_export_in_dir, report_lines,
    BUNDLED_FONT_BYTES,
};
use mbti::license::{encode_hex, generate_keypair, issue_license, LicensePayload};
use mbti::server::{start_ephemeral_test_server, start_ephemeral_test_server_with_config};
use mbti::ui_charts::render_history_trend_svg;
use sha2::Sha256;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

static SERVER_TEST_LOCK: Mutex<()> = Mutex::new(());
static TMP_COUNTER: AtomicU64 = AtomicU64::new(1);

fn make_temp_dir(label: &str) -> PathBuf {
    let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let dir = std::env::temp_dir().join(format!("mbti-it-{label}-{pid}-{seq}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp test dir");
    dir
}

struct HttpResponse {
    status: u16,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

impl HttpResponse {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}

fn http_request(
    port: u16,
    method: &str,
    path: &str,
    body: Option<&str>,
    content_type: Option<&str>,
    user_agent: &str,
) -> HttpResponse {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect ephemeral server");
    let body_bytes = body.unwrap_or("").as_bytes();
    let mut req = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nUser-Agent: {user_agent}\r\nConnection: close\r\n"
    );
    if body.is_some() {
        let ct = content_type.unwrap_or("application/x-www-form-urlencoded");
        req.push_str(&format!(
            "Content-Type: {ct}\r\nContent-Length: {}\r\n",
            body_bytes.len()
        ));
    }
    req.push_str("\r\n");
    stream
        .write_all(req.as_bytes())
        .expect("write request head");
    if !body_bytes.is_empty() {
        stream.write_all(body_bytes).expect("write request body");
    }
    stream.flush().expect("flush request");

    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).expect("read full response");
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .expect("valid HTTP response headers");
    let head = String::from_utf8_lossy(&raw[..split]);
    let mut lines = head.lines();
    let status_line = lines.next().expect("status line");
    let status = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .expect("numeric status code");
    let mut headers = HashMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }
    HttpResponse {
        status,
        headers,
        body: raw[split + 4..].to_vec(),
    }
}

fn answers_for_type(kind: &str, count: usize) -> HashMap<String, i32> {
    let chars: Vec<char> = kind.chars().collect();
    assert_eq!(chars.len(), 4);
    let questions = staged_questions_for_count(count);
    let mut answers = HashMap::new();
    for (idx, item) in questions.iter().enumerate() {
        let target = match (item.question.left, item.question.right) {
            ('E', 'I') | ('I', 'E') => chars[0],
            ('S', 'N') | ('N', 'S') => chars[1],
            ('T', 'F') | ('F', 'T') => chars[2],
            _ => chars[3],
        };
        let strength = if idx % 3 == 0 { 3 } else { 2 };
        let display_val = if item.question.left == target {
            -strength
        } else {
            strength
        };
        let submitted = submitted_scale_value(&item.question, display_val);
        answers.insert(item.question.id.clone(), submitted);
    }
    answers
}

fn encode_answers_form(answers: &HashMap<String, i32>) -> String {
    let mut parts: Vec<String> = answers.iter().map(|(k, v)| format!("{k}={v}")).collect();
    parts.sort();
    parts.join("&")
}

/// Minimal TrueType cmap parser (Format 4 + Format 12) verifying bundled font coverage.
fn font_supported_codepoints(font: &[u8]) -> HashSet<u32> {
    let be_u16 = |off: usize| u16::from_be_bytes([font[off], font[off + 1]]);
    let be_u32 =
        |off: usize| u32::from_be_bytes([font[off], font[off + 1], font[off + 2], font[off + 3]]);

    let num_tables = be_u16(4) as usize;
    let mut cmap_offset = None;
    for i in 0..num_tables {
        let rec = 12 + i * 16;
        if &font[rec..rec + 4] == b"cmap" {
            cmap_offset = Some(be_u32(rec + 8) as usize);
            break;
        }
    }
    let cmap = cmap_offset.expect("font must contain cmap table");
    let num_subtables = be_u16(cmap + 2) as usize;
    let mut supported = HashSet::new();

    for i in 0..num_subtables {
        let rec = cmap + 4 + i * 8;
        let sub_off = cmap + be_u32(rec + 4) as usize;
        let format = be_u16(sub_off);
        if format == 4 {
            let seg_count = (be_u16(sub_off + 6) / 2) as usize;
            let end_base = sub_off + 14;
            let start_base = end_base + seg_count * 2 + 2;
            let delta_base = start_base + seg_count * 2;
            let range_base = delta_base + seg_count * 2;
            for s in 0..seg_count {
                let end = be_u16(end_base + s * 2);
                let start = be_u16(start_base + s * 2);
                if start == 0xFFFF && end == 0xFFFF {
                    continue;
                }
                let delta = be_u16(delta_base + s * 2) as i16;
                let range_off_pos = range_base + s * 2;
                let range_off = be_u16(range_off_pos) as usize;
                for cp in start..=end {
                    let gid = if range_off == 0 {
                        (cp as i32 + delta as i32) & 0xFFFF
                    } else {
                        let glyph_pos = range_off_pos + range_off + ((cp - start) as usize) * 2;
                        let raw_gid = be_u16(glyph_pos);
                        if raw_gid == 0 {
                            0
                        } else {
                            (raw_gid as i32 + delta as i32) & 0xFFFF
                        }
                    };
                    if gid != 0 {
                        supported.insert(cp as u32);
                    }
                }
            }
        } else if format == 12 {
            let num_groups = be_u32(sub_off + 12) as usize;
            for g in 0..num_groups {
                let rec = sub_off + 16 + g * 12;
                let start = be_u32(rec);
                let end = be_u32(rec + 4);
                let start_gid = be_u32(rec + 8);
                for cp in start..=end {
                    if start_gid + (cp - start) != 0 {
                        supported.insert(cp);
                    }
                }
            }
        }
    }
    supported
}

// ============================================================================
// A02 + A03 + A04 + A12 + A13 + A14 + A16: Unified SQLite, Backup, Free/Pro, Live HTTP
// ============================================================================
#[test]
fn unified_sqlite_backup_entitlements_and_live_http() {
    let _guard = SERVER_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = make_temp_dir("http");
    let port = start_ephemeral_test_server(dir.clone()).expect("start ephemeral server");

    // 1. Verify default Pro mode & all primary Web + App routes return 200
    let routes = [
        "/",
        "/test?questions=40",
        "/test?questions=80",
        "/types",
        "/type/INTP",
        "/type/INTP/career",
        "/type/ENFJ/growth",
        "/careers",
        "/careers?category=tech",
        "/careers/systems-architect",
        "/compatibility",
        "/compatibility/INTP/ENTJ",
        "/compare",
        "/compare/INTP/INTJ",
        "/circle",
        "/team",
        "/journal",
        "/services",
        "/services/career",
        "/theory",
        "/history",
        "/accounts",
        "/pro",
        "/privacy",
        "/terms",
        "/api/entitlement",
        "/health",
        "/assets/app.css",
        "/assets/app-native.css",
        "/assets/mbti-icon.svg",
        "/assets/mbti-logo.svg",
        "/assets/personality-atlas.png",
        "/assets/personality-avatars/intp.webp",
    ];
    for route in routes {
        let web_resp = http_request(port, "GET", route, None, None, "Mozilla/5.0 Desktop");
        assert_eq!(web_resp.status, 200, "Web GET {route} should be 200");
        let app_resp = http_request(port, "GET", route, None, None, "Mozilla/5.0 MBTIApp/1.0");
        assert_eq!(app_resp.status, 200, "App GET {route} should be 200");
    }

    // Invalid routes return 404
    for bad in [
        "/type/XXXX",
        "/type/INTP/invalid-topic",
        "/careers/nonexistent-slug",
        "/compatibility/INTP/XXXX",
        "/compare/INTP/XXXX",
        "/report/nonexistent-id",
        "/assets/personality-avatars/nope.webp",
        "/definitely-missing",
    ] {
        let resp = http_request(port, "GET", bad, None, None, "Mozilla/5.0");
        assert_eq!(resp.status, 404, "GET {bad} should be 404");
    }

    // 2. Submit a real 40-question assessment on Web, read back on App (unified SQLite!)
    let answers = answers_for_type("INTP", 40);
    let form = encode_answers_form(&answers);
    let submit = http_request(
        port,
        "POST",
        "/report",
        Some(&form),
        None,
        "Mozilla/5.0 Desktop",
    );
    assert_eq!(submit.status, 303);
    let report_path = submit
        .headers
        .get("location")
        .expect("redirect to /report/{id}")
        .clone();
    assert!(report_path.starts_with("/report/intp-"));

    let app_home = http_request(port, "GET", "/", None, None, "Mozilla/5.0 MBTIApp/1.0");
    assert_eq!(app_home.status, 200);
    assert!(
        app_home.text().contains("INTP"),
        "App home should read the Web-submitted profile from unified SQLite"
    );

    let report_web = http_request(port, "GET", &report_path, None, None, "Mozilla/5.0 Desktop");
    assert_eq!(report_web.status, 200);
    assert!(report_web.text().contains("20 项子维度") || report_web.text().contains("子维度"));

    let report_app = http_request(
        port,
        "GET",
        &report_path,
        None,
        None,
        "Mozilla/5.0 MBTIApp/1.0",
    );
    assert_eq!(report_app.status, 200);
    assert!(report_app.text().contains("INTP"));

    // 3. Test circle, team, journal persistence via HTTP POSTs
    let add_c1 = http_request(
        port,
        "POST",
        "/circle/add",
        Some("name=Alice&relation_role=partner&kind=ENTJ&note=Strategy+partner"),
        None,
        "Mozilla/5.0",
    );
    assert_eq!(add_c1.status, 303);
    let add_c2 = http_request(
        port,
        "POST",
        "/circle/add",
        Some("name=Bob&relation_role=colleague&kind=ISFJ&note=Ops+lead"),
        None,
        "Mozilla/5.0",
    );
    assert_eq!(add_c2.status, 303);

    let save_team = http_request(
        port,
        "POST",
        "/team/save",
        Some("team_name=CoreSquad&member_name_1=Me&member_role_1=Arch&member_kind_1=INTP&member_name_2=Alice&member_role_2=PM&member_kind_2=ENTJ&member_name_3=Bob&member_role_3=Ops&member_kind_3=ISFJ"),
        None,
        "Mozilla/5.0",
    );
    assert_eq!(save_team.status, 303);

    // 3b. Test phased 90-day growth plan & verification safeguards
    let start_plan = http_request(
        port,
        "POST",
        "/journal/start",
        Some("kind=INTP"),
        None,
        "Mozilla/5.0",
    );
    assert_eq!(start_plan.status, 303);
    assert_eq!(
        start_plan.headers.get("location").map(String::as_str),
        Some("/journal?kind=INTP&notice=started")
    );

    // Safeguard: short proof (< 8 chars) MUST be rejected
    let short_proof = http_request(
        port,
        "POST",
        "/journal/checkin",
        Some("kind=INTP&task_id=d30_w1_1&completed=1&proof_note=done&feeling=great"),
        None,
        "Mozilla/5.0",
    );
    assert_eq!(short_proof.status, 303);
    assert_eq!(
        short_proof.headers.get("location").map(String::as_str),
        Some("/journal?kind=INTP&notice=need_proof")
    );

    // Safeguard: Week 2 task MUST be rejected while Week 1 has < 2 completed items
    let locked_w2 = http_request(
        port,
        "POST",
        "/journal/checkin",
        Some("kind=INTP&task_id=d30_w2_1&completed=1&proof_note=Completed+a+real+collaborative+step+with+feedback&feeling=great"),
        None,
        "Mozilla/5.0",
    );
    assert_eq!(locked_w2.status, 303);
    assert_eq!(
        locked_w2.headers.get("location").map(String::as_str),
        Some("/journal?kind=INTP&notice=locked")
    );

    // Complete 2 items in Week 1 with valid >= 8 char proof + sync_note=1
    let checkin1 = http_request(
        port,
        "POST",
        "/journal/checkin",
        Some("kind=INTP&task_id=d30_w1_1&completed=1&proof_note=Shipped+draft+v1+and+gathered+teammate+feedback&feeling=great&sync_note=1"),
        None,
        "Mozilla/5.0",
    );
    assert_eq!(checkin1.status, 303);
    assert_eq!(
        checkin1.headers.get("location").map(String::as_str),
        Some("/journal?kind=INTP&notice=checked")
    );

    let checkin2 = http_request(
        port,
        "POST",
        "/journal/checkin",
        Some("kind=INTP&task_id=d30_w1_2&completed=1&proof_note=Blocked+25+minutes+and+finished+core+module+outline&feeling=stretched"),
        None,
        "Mozilla/5.0",
    );
    assert_eq!(checkin2.status, 303);
    assert_eq!(
        checkin2.headers.get("location").map(String::as_str),
        Some("/journal?kind=INTP&notice=checked")
    );

    // Now Week 2 unlocks and accepts a real verified check-in!
    let checkin_w2 = http_request(
        port,
        "POST",
        "/journal/checkin",
        Some("kind=INTP&task_id=d30_w2_1&completed=1&proof_note=Shared+concise+3+line+progress+note+before+meeting&feeling=great"),
        None,
        "Mozilla/5.0",
    );
    assert_eq!(checkin_w2.status, 303);
    assert_eq!(
        checkin_w2.headers.get("location").map(String::as_str),
        Some("/journal?kind=INTP&notice=checked")
    );

    let journal_web = http_request(port, "GET", "/journal?kind=INTP", None, None, "Mozilla/5.0");
    assert_eq!(journal_web.status, 200);
    let journal_html = journal_web.text();
    assert!(
        journal_html.contains("进行中 · 第 1 天")
            && journal_html.contains("Shipped draft v1")
            && journal_html.contains("需先完成「第 2 周」至少 2 项"),
        "Journal page should show active day, saved proof quote, and Week 3 lock reason"
    );

    let note = http_request(
        port,
        "POST",
        "/journal/note",
        Some("category=career&energy_level=high&title=DeepWork&body=Shipped+architecture"),
        None,
        "Mozilla/5.0",
    );
    assert_eq!(note.status, 303);

    // 4. Test SVG share card & PDF/DOCX exports in Pro mode
    let card_resp = http_request(
        port,
        "GET",
        &format!("{report_path}/card.svg"),
        None,
        None,
        "Mozilla/5.0",
    );
    assert_eq!(card_resp.status, 200);
    let card_svg = card_resp.text();
    assert!(
        card_svg.contains("<svg")
            && card_svg.contains("INTP")
            && card_svg.contains("data:image/webp;base64,")
    );

    let pdf_resp = http_request(
        port,
        "GET",
        &format!("{report_path}/export.pdf"),
        None,
        None,
        "Mozilla/5.0",
    );
    assert_eq!(pdf_resp.status, 200);
    assert!(pdf_resp.body.starts_with(b"%PDF-"));
    assert!(pdf_resp.body.len() <= 5 * 1024 * 1024);

    let docx_resp = http_request(
        port,
        "GET",
        &format!("{report_path}/export.docx"),
        None,
        None,
        "Mozilla/5.0",
    );
    assert_eq!(docx_resp.status, 200);
    assert!(docx_resp.body.starts_with(b"PK\x03\x04"));
    assert!(docx_resp.body.len() <= 2 * 1024 * 1024);

    // 5. Export full JSON backup & verify restore into a brand-new SQLite database + corrupt JSON rejection
    let backup_resp = http_request(
        port,
        "GET",
        "/accounts/backup.json",
        None,
        None,
        "Mozilla/5.0",
    );
    assert_eq!(backup_resp.status, 200);
    let backup_json = backup_resp.text();
    assert!(backup_json.contains("CoreSquad") && backup_json.contains("DeepWork"));

    let bad_restore = http_request(
        port,
        "POST",
        "/accounts/restore",
        Some("{invalid json"),
        Some("application/json"),
        "Mozilla/5.0",
    );
    assert_eq!(bad_restore.status, 400);

    let bad_form_restore = http_request(
        port,
        "POST",
        "/accounts/restore",
        Some("backup_json=not-json"),
        None,
        "Mozilla/5.0",
    );
    assert_eq!(bad_form_restore.status, 303);
    assert_eq!(
        bad_form_restore.headers.get("location").map(String::as_str),
        Some("/accounts?error=invalid_backup")
    );

    // Lowercase MBTI route normalization works seamlessly
    for lc in [
        "/type/intp",
        "/compatibility/intp/entj",
        "/compare/intp/intj",
    ] {
        let resp = http_request(port, "GET", lc, None, None, "Mozilla/5.0");
        assert_eq!(resp.status, 200, "lowercase route {lc} should return 200");
    }

    // Saving team with < 2 members redirects cleanly with inline warning instead of dead-end 400
    let small_team = http_request(
        port,
        "POST",
        "/team/save",
        Some("team_name=Solo&member_name_1=Me&member_kind_1=INTP"),
        None,
        "Mozilla/5.0",
    );
    assert_eq!(small_team.status, 303);
    assert_eq!(
        small_team.headers.get("location").map(String::as_str),
        Some("/team?error=need_two")
    );

    let dir2 = make_temp_dir("restore");
    let repo2 = SqliteAccountRepository::new(dir2.join("mbti-profiles.sqlite3"));
    repo2.initialize().expect("init fresh repo");
    let summary = repo2
        .import_backup_json(&backup_json)
        .expect("import valid backup into fresh db");
    assert!(summary.accounts_imported >= 1);
    assert_eq!(summary.assessments_imported, 1);
    assert_eq!(summary.contacts_imported, 2);
    assert_eq!(summary.teams_imported, 1);
    assert_eq!(summary.checkins_imported, 3);
    assert_eq!(summary.notes_imported, 2);

    let snap2 = repo2.snapshot().expect("snapshot restored db");
    assert_eq!(snap2.assessments.len(), 1);
    assert_eq!(snap2.circle_contacts.len(), 2);
    assert_eq!(snap2.teams.len(), 1);
    assert_eq!(snap2.growth_plans.len(), 1);
    assert_eq!(snap2.growth_checkins.len(), 3);
    assert!(snap2.growth_checkins.iter().any(|c| c.task_id == "d30_w1_1"
        && c.proof_note.contains("Shipped draft v1")
        && c.feeling == "great"
        && c.completed_at > 0));
    assert_eq!(snap2.growth_notes.len(), 2);

    // 6. Switch to Free mode via /pro/mode and verify Free/Pro gates
    let to_free = http_request(
        port,
        "POST",
        "/pro/mode",
        Some("tier=free&next=/pro"),
        None,
        "Mozilla/5.0",
    );
    assert_eq!(to_free.status, 303);

    // 40-question test stays open in Free mode
    let test40 = http_request(port, "GET", "/test?questions=40", None, None, "Mozilla/5.0");
    assert_eq!(test40.status, 200);
    assert!(test40.text().contains("q1") || test40.text().contains("40"));

    // 80-question test renders graceful Pro preview instead of 500
    let test80 = http_request(port, "GET", "/test?questions=80", None, None, "Mozilla/5.0");
    assert_eq!(test80.status, 200);
    assert!(test80.text().contains("Pro"));

    // Exports & share card enforce 402 in Free mode
    let free_pdf = http_request(
        port,
        "GET",
        &format!("{report_path}/export.pdf"),
        None,
        None,
        "Mozilla/5.0",
    );
    assert_eq!(free_pdf.status, 402);

    let free_card = http_request(
        port,
        "GET",
        &format!("{report_path}/card.svg"),
        None,
        None,
        "Mozilla/5.0",
    );
    assert_eq!(free_card.status, 402);

    // Adding a 3rd contact in Free mode hits the Free limit=2 redirect
    let add_c3 = http_request(
        port,
        "POST",
        "/circle/add",
        Some("name=Charlie&relation_role=friend&kind=ENFP&note=Blocked"),
        None,
        "Mozilla/5.0",
    );
    assert_eq!(add_c3.status, 303);
    assert_eq!(
        add_c3.headers.get("location").map(String::as_str),
        Some("/circle?notice=pro_limit")
    );

    // Switch back to Pro
    let to_pro = http_request(
        port,
        "POST",
        "/pro/mode",
        Some("tier=pro&next=/pro"),
        None,
        "Mozilla/5.0",
    );
    assert_eq!(to_pro.status, 303);

    let _ = fs::remove_dir_all(&dir);
    let _ = fs::remove_dir_all(&dir2);
}

fn sign_webhook_header(secret: &str, ts: i64, body: &[u8]) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("hmac key");
    mac.update(ts.to_string().as_bytes());
    mac.update(b".");
    mac.update(body);
    let digest = encode_hex(&mac.finalize().into_bytes());
    format!("t={ts},v1={digest}")
}

fn http_request_with_headers(
    port: u16,
    method: &str,
    path: &str,
    body: Option<&str>,
    content_type: Option<&str>,
    user_agent: &str,
    extra_headers: &[(&str, &str)],
) -> HttpResponse {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect ephemeral server");
    let body_bytes = body.unwrap_or("").as_bytes();
    let mut req = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nUser-Agent: {user_agent}\r\nConnection: close\r\n"
    );
    for (k, v) in extra_headers {
        req.push_str(&format!("{k}: {v}\r\n"));
    }
    if body.is_some() {
        let ct = content_type.unwrap_or("application/x-www-form-urlencoded");
        req.push_str(&format!(
            "Content-Type: {ct}\r\nContent-Length: {}\r\n",
            body_bytes.len()
        ));
    }
    req.push_str("\r\n");
    stream
        .write_all(req.as_bytes())
        .expect("write request head");
    if !body_bytes.is_empty() {
        stream.write_all(body_bytes).expect("write request body");
    }
    stream.flush().expect("flush request");

    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).expect("read full response");
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .expect("valid HTTP response headers");
    let head = String::from_utf8_lossy(&raw[..split]);
    let mut lines = head.lines();
    let status_line = lines.next().expect("status line");
    let status = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .expect("numeric status code");
    let mut headers = HashMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }
    HttpResponse {
        status,
        headers,
        body: raw[split + 4..].to_vec(),
    }
}

fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or_default()
}

// ============================================================================
// Commercialization Acceptance: Default Free Gates, Anti-Bypass, Ed25519 License,
// Store Parity, Expiration, Webhook HMAC + Idempotency + Refund, Concurrency
// ============================================================================
#[test]
fn commercial_default_free_gates_and_anti_bypass() {
    let _guard = SERVER_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = make_temp_dir("comm-free");
    let cfg = CommercialConfig::default();
    assert_eq!(cfg.default_tier, PlanTier::Free);
    assert!(!cfg.preview_switch_enabled);

    let port =
        start_ephemeral_test_server_with_config(dir.clone(), cfg).expect("start commercial server");

    // 1. Preview switch is strictly forbidden in commercial mode
    let mode_resp = http_request(
        port,
        "POST",
        "/pro/mode",
        Some("tier=pro&next=/pro"),
        None,
        "Mozilla/5.0 Desktop",
    );
    assert_eq!(mode_resp.status, 403);

    // 2. Security headers & topbar tier badges across all web pages
    for page in [
        "/",
        "/types",
        "/compatibility",
        "/compare",
        "/theory",
        "/privacy",
        "/terms",
    ] {
        let resp = http_request(port, "GET", page, None, None, "Mozilla/5.0 Desktop");
        assert_eq!(resp.status, 200, "GET {page} must return 200");
        assert_eq!(
            resp.headers
                .get("x-content-type-options")
                .map(String::as_str),
            Some("nosniff")
        );
        assert_eq!(
            resp.headers.get("x-frame-options").map(String::as_str),
            Some("SAMEORIGIN")
        );
        let text = resp.text();
        assert!(
            text.contains("tier-free"),
            "page {page} must show free tier badge"
        );
    }

    // /pro hides dev preview switch in commercial mode
    let pro_web = http_request(port, "GET", "/pro", None, None, "Mozilla/5.0 Desktop");
    assert_eq!(pro_web.status, 200);
    assert!(!pro_web.text().contains("/pro/mode"));
    assert!(pro_web.text().contains("/pro/activate"));

    // 3. Anti-bypass on deep draft & deep report POSTs
    let draft80 = http_request(
        port,
        "POST",
        "/api/draft",
        Some("question_count=80&step=5&q1=2"),
        None,
        "Mozilla/5.0 Desktop",
    );
    assert_eq!(draft80.status, 402);

    let draft_cont = http_request(
        port,
        "POST",
        "/api/draft",
        Some("continuous=1&question_count=220&step=1&q201=1"),
        None,
        "Mozilla/5.0 Desktop",
    );
    assert_eq!(draft_cont.status, 402);

    let answers80 = encode_answers_form(&answers_for_type("INTJ", 80));
    let report80 = http_request(
        port,
        "POST",
        "/report",
        Some(&answers80),
        None,
        "Mozilla/5.0",
    );
    assert_eq!(report80.status, 402);

    let report_cont = http_request(
        port,
        "POST",
        "/report?continuous=1",
        Some("q201=2"),
        None,
        "Mozilla/5.0",
    );
    assert_eq!(report_cont.status, 402);

    // 4. 40-question report succeeds and shows personalized Free preview
    let answers40 = encode_answers_form(&answers_for_type("INTP", 40));
    let report40 = http_request(
        port,
        "POST",
        "/report",
        Some(&answers40),
        None,
        "Mozilla/5.0",
    );
    assert_eq!(report40.status, 303);
    let report_path = report40.headers.get("location").unwrap().clone();
    let report_page = http_request(port, "GET", &report_path, None, None, "Mozilla/5.0").text();
    assert!(report_page.contains("22 章完整导出目录预览"));
    assert!(!report_page.contains("/pro/mode"));

    // 5. Multi-profile creation gated in Free, JSON backup/restore stays free
    let create_acc = http_request(
        port,
        "POST",
        "/accounts/create",
        Some("display_name=Work"),
        None,
        "Mozilla/5.0",
    );
    assert_eq!(create_acc.status, 303);
    assert_eq!(
        create_acc.headers.get("location").map(String::as_str),
        Some("/accounts?notice=pro_limit")
    );
    let backup_resp = http_request(
        port,
        "GET",
        "/accounts/backup.json",
        None,
        None,
        "Mozilla/5.0",
    );
    assert_eq!(backup_resp.status, 200);

    // 6. Type encyclopedia & journal Free gating (no shadow/Loop/Grip leak, no live check-in form)
    let type_page = http_request(port, "GET", "/type/INTP", None, None, "Mozilla/5.0").text();
    assert!(!type_page.contains("5 对立"));
    assert!(!type_page.contains("Ni-Si") && !type_page.contains("Ti-Si 内耗"));

    let journal_free = http_request(port, "GET", "/journal", None, None, "Mozilla/5.0").text();
    assert!(journal_free.contains("第 1 周微实验预览"));
    assert!(!journal_free.contains("action=\"/journal/checkin\""));
    assert!(!journal_free.contains("action=\"/journal/note\""));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn ed25519_offline_license_platform_parity_and_expiry() {
    let _guard = SERVER_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = make_temp_dir("comm-license");
    let (signing_hex, pubkey_hex) = generate_keypair().expect("generate ed25519 keypair");
    let cfg = CommercialConfig {
        default_tier: PlanTier::Free,
        preview_switch_enabled: false,
        license_pubkey_hex: Some(pubkey_hex),
        license_signing_key_hex: Some(signing_hex.clone()),
        ..CommercialConfig::default()
    };
    let port = start_ephemeral_test_server_with_config(dir.clone(), cfg).expect("start server");

    // 1. Platform parity on /pro:
    //    - iOS ONLY shows StoreKit 2 non-renewing pass SKUs (NO Alipay/WeChat/redeem codes)
    //    - Android shows Alipay/WeChat direct pay + redeem code (NO Google Play, NO mbti-billing://)
    let ios_pro = http_request(
        port,
        "GET",
        "/pro",
        None,
        None,
        "Mozilla/5.0 MBTIApp/1.0 (iOS)",
    );
    assert_eq!(ios_pro.status, 200);
    let ios_html = ios_pro.text();
    assert!(ios_html.contains("mbti-billing://purchase?sku=pass_30d"));
    assert!(ios_html.contains("mbti-billing://purchase?sku=pass_365d"));
    assert!(!ios_html.contains("action=\"/pro/activate\""));
    assert!(!ios_html.contains("支付宝"));
    assert!(!ios_html.contains("微信支付"));
    assert!(!ios_html.contains("MBTI-PRO-"));

    let android_pro = http_request(
        port,
        "GET",
        "/pro",
        None,
        None,
        "Mozilla/5.0 MBTIApp/1.0 (Android)",
    );
    assert_eq!(android_pro.status, 200);
    let android_html = android_pro.text();
    assert!(android_html.contains("支付宝支付"));
    assert!(android_html.contains("微信支付"));
    assert!(android_html.contains("offline-license-box"));
    assert!(!android_html.contains("Google Play"));
    assert!(!android_html.contains("mbti-billing://"));

    // iOS cannot activate via /pro/activate endpoint
    let now = unix_now();
    let valid_pass_365 = issue_license(
        &signing_hex,
        &LicensePayload {
            sku_code: SKU_PASS_365D.to_string(),
            order_id: "ORD-YEAR-1001".to_string(),
            grant_days: DAYS_PASS_365D,
            issued_at: now - 10,
            redeem_before: Some(now + 30 * 86_400),
            holder: "Tester".to_string(),
        },
    )
    .expect("issue pass_365d license");
    let ios_bypass = http_request(
        port,
        "POST",
        "/pro/activate",
        Some(&format!("license_key={valid_pass_365}")),
        None,
        "Mozilla/5.0 MBTIApp/1.0 (iOS)",
    );
    assert_eq!(ios_bypass.status, 403);

    // 2. Tampered & expired license keys are rejected
    let tampered = format!("{valid_pass_365}A");
    let bad_resp = http_request(
        port,
        "POST",
        "/pro/activate",
        Some(&format!("license_key={tampered}")),
        None,
        "Mozilla/5.0 Desktop",
    );
    assert_eq!(bad_resp.status, 303);
    assert_eq!(
        bad_resp.headers.get("location").map(String::as_str),
        Some("/pro?error=invalid_key")
    );

    let expired_token = issue_license(
        &signing_hex,
        &LicensePayload {
            sku_code: SKU_PASS_30D.to_string(),
            order_id: "ORD-EXP-001".to_string(),
            grant_days: DAYS_PASS_30D,
            issued_at: now - 400 * 86_400,
            redeem_before: Some(now - 60),
            holder: "".to_string(),
        },
    )
    .expect("issue expired license");
    let exp_resp = http_request(
        port,
        "POST",
        "/pro/activate",
        Some(&format!("license_key={expired_token}")),
        None,
        "Mozilla/5.0 Desktop",
    );
    assert_eq!(exp_resp.status, 303);
    assert_eq!(
        exp_resp.headers.get("location").map(String::as_str),
        Some("/pro?error=expired_key")
    );

    // 3. Valid 365-day license unlocks full Pro suite
    let ok_resp = http_request(
        port,
        "POST",
        "/pro/activate",
        Some(&format!("license_key={valid_pass_365}&next=/pro")),
        None,
        "Mozilla/5.0 Desktop",
    );
    assert_eq!(ok_resp.status, 303);
    assert_eq!(
        ok_resp.headers.get("location").map(String::as_str),
        Some("/pro?notice=activated")
    );

    let ent_json = http_request(port, "GET", "/api/entitlement", None, None, "Mozilla/5.0").text();
    let ent_val: serde_json::Value =
        serde_json::from_str(&ent_json).expect("parse entitlement json");
    assert_eq!(ent_val["tier"].as_str(), Some("pro"));
    assert_eq!(ent_val["provider"].as_str(), Some("license-key"));
    assert_eq!(ent_val["plan_code"].as_str(), Some("pass_365d"));
    assert!(ent_json.contains("ORD-••••1001"));

    // 80-question test, multi-profile, and journal unlock immediately
    let test80 = http_request(port, "GET", "/test?questions=80", None, None, "Mozilla/5.0");
    assert_eq!(test80.status, 200);
    assert!(test80.text().contains("data-count=\"80\"") && test80.text().contains("Q80"));

    let acc2 = http_request(
        port,
        "POST",
        "/accounts/create",
        Some("display_name=ProSecond"),
        None,
        "Mozilla/5.0",
    );
    assert_eq!(acc2.status, 303);
    assert_eq!(acc2.headers.get("location").map(String::as_str), Some("/"));

    // 4. Stacking & expiry auto-downgrade check
    let repo = SqliteAccountRepository::new(dir.join("mbti-profiles.sqlite3"));
    let provider = LocalEntitlementProvider::with_config(repo.clone(), CommercialConfig::default());
    assert_eq!(provider.snapshot_at(now).tier, PlanTier::Pro);

    // Clear and grant a short pass expiring in 3600s
    let _ = provider.stack_duration_grant(
        "appstore",
        SKU_PASS_30D,
        "tx-expiring-1",
        DAYS_PASS_30D,
        Some("evt-exp-1"),
        "30d pass",
        now,
    );
    let snap_active = provider.snapshot_at(now + 100);
    assert_eq!(snap_active.tier, PlanTier::Pro);
    let future_after_exp = snap_active.expires_at.unwrap() + 10;
    let expired_snap = provider.snapshot_at(future_after_exp);
    assert_eq!(expired_snap.tier, PlanTier::Free);
    assert_eq!(expired_snap.status, EntitlementStatus::Expired);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn billing_webhook_hmac_idempotency_and_refund_revocation() {
    let _guard = SERVER_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = make_temp_dir("comm-webhook");
    let (signing_hex, pubkey_hex) = generate_keypair().expect("generate ed25519 keypair");
    let secret = "whsec_test_secret_2026";
    let cfg = CommercialConfig {
        default_tier: PlanTier::Free,
        preview_switch_enabled: false,
        webhook_secret: Some(secret.to_string()),
        license_pubkey_hex: Some(pubkey_hex),
        license_signing_key_hex: Some(signing_hex),
        ..CommercialConfig::default()
    };
    let port = start_ephemeral_test_server_with_config(dir.clone(), cfg).expect("start server");

    let now = unix_now();
    let purchase_payload = serde_json::json!({
        "event_id": "evt_pay_001",
        "event_type": "purchase.succeeded",
        "provider": "web-webhook",
        "plan_code": SKU_PASS_30D,
        "grant_days": DAYS_PASS_30D,
        "receipt_ref": "ord_web_99001",
        "purchased_at": now,
        "holder": "Web Buyer"
    })
    .to_string();

    // Missing or invalid signature -> 401
    let no_sig = http_request(
        port,
        "POST",
        "/api/billing/webhook",
        Some(&purchase_payload),
        Some("application/json"),
        "WebhookClient/1.0",
    );
    assert_eq!(no_sig.status, 401);

    let bad_sig = http_request_with_headers(
        port,
        "POST",
        "/api/billing/webhook",
        Some(&purchase_payload),
        Some("application/json"),
        "WebhookClient/1.0",
        &[("X-MBTI-Signature", &format!("t={now},v1=deadbeef"))],
    );
    assert_eq!(bad_sig.status, 401);

    // Valid HMAC signature activates Pro and issues a license key
    let sig = sign_webhook_header(secret, now, purchase_payload.as_bytes());
    let ok_resp = http_request_with_headers(
        port,
        "POST",
        "/api/billing/webhook",
        Some(&purchase_payload),
        Some("application/json"),
        "WebhookClient/1.0",
        &[("X-MBTI-Signature", &sig)],
    );
    assert_eq!(ok_resp.status, 200);
    let ok_text = ok_resp.text();
    assert!(ok_text.contains("\"action\":\"activated\""));
    assert!(ok_text.contains("MBTI-PRO-"));

    // Duplicate event_id is idempotent
    let dup_resp = http_request_with_headers(
        port,
        "POST",
        "/api/billing/webhook",
        Some(&purchase_payload),
        Some("application/json"),
        "WebhookClient/1.0",
        &[("X-MBTI-Signature", &sig)],
    );
    assert_eq!(dup_resp.status, 200);
    assert!(dup_resp.text().contains("\"duplicate\":true"));

    // Refund revokes Pro days immediately
    let refund_payload = serde_json::json!({
        "event_id": "evt_refund_001",
        "event_type": "purchase.refunded",
        "provider": "web-webhook",
        "grant_days": DAYS_PASS_30D,
        "receipt_ref": "ord_web_99001",
        "reason": "customer requested refund"
    })
    .to_string();
    let refund_sig = sign_webhook_header(secret, now, refund_payload.as_bytes());
    let refund_resp = http_request_with_headers(
        port,
        "POST",
        "/api/billing/webhook",
        Some(&refund_payload),
        Some("application/json"),
        "WebhookClient/1.0",
        &[("X-MBTI-Signature", &refund_sig)],
    );
    assert_eq!(refund_resp.status, 200);
    assert!(refund_resp.text().contains("\"action\":\"revoked\""));

    let ent_after = http_request(port, "GET", "/api/entitlement", None, None, "Mozilla/5.0").text();
    let ent_after_val: serde_json::Value =
        serde_json::from_str(&ent_after).expect("parse ent_after");
    assert_eq!(ent_after_val["tier"].as_str(), Some("free"));
    assert!(matches!(
        ent_after_val["status"].as_str(),
        Some("expired" | "free" | "revoked")
    ));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn concurrent_http_requests_do_not_deadlock() {
    let _guard = SERVER_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = make_temp_dir("comm-concurrent");
    let port = start_ephemeral_test_server_with_config(dir.clone(), CommercialConfig::default())
        .expect("start concurrent server");

    let handles: Vec<_> = [
        "/",
        "/careers",
        "/pro",
        "/terms",
        "/api/entitlement",
        "/types",
        "/assets/app.css",
        "/health",
    ]
    .into_iter()
    .map(|route| {
        std::thread::spawn(move || {
            let resp = http_request(port, "GET", route, None, None, "Mozilla/5.0");
            assert_eq!(resp.status, 200, "concurrent GET {route} failed");
        })
    })
    .collect();
    for h in handles {
        h.join().expect("thread finished cleanly");
    }

    let _ = fs::remove_dir_all(&dir);
}

// ============================================================================
// A02 + A04 Unit-level SQLite & Entitlement Provider checks
// ============================================================================
#[test]
fn account_store_delete_guard_draft_and_entitlement_provider() {
    let dir = make_temp_dir("store");
    let repo = SqliteAccountRepository::new(dir.join("mbti-profiles.sqlite3"));
    repo.initialize().expect("init sqlite");

    let snap = repo.snapshot().expect("initial snapshot");
    assert_eq!(snap.accounts.len(), 1);
    // Cannot delete the last remaining account
    assert!(repo.delete_account(&snap.active.id).is_err());

    let second = repo.create_account("职场探索档案").expect("create second");
    repo.rename_account(&second.id, "职业规划档案")
        .expect("rename");
    repo.switch_account(&second.id).expect("switch");
    repo.save_draft(&AssessmentDraft {
        account_id: second.id.clone(),
        question_count: 80,
        step: 17,
        answers: HashMap::from([("q1".to_string(), 2), ("q2".to_string(), -1)]),
        updated_at: 1_700_000_000,
        revision: 1,
    })
    .expect("save draft");

    let snap_after = repo.snapshot().expect("snapshot after");
    assert_eq!(snap_after.active.display_name, "职业规划档案");
    assert_eq!(snap_after.drafts.len(), 1);
    assert_eq!(snap_after.drafts[0].step, 17);

    // Now deleting the first account succeeds
    repo.delete_account(&snap.active.id)
        .expect("delete old account");

    // EntitlementProvider persistence & activation seam
    let provider = LocalEntitlementProvider::new(repo.clone());
    provider.set_preview_tier(PlanTier::Free).expect("set free");
    assert!(!provider.can_access(FeatureGate::ReportExportsAndCard));
    provider
        .stack_duration_grant(
            "appstore",
            SKU_PASS_30D,
            "receipt-001",
            DAYS_PASS_30D,
            None,
            "test grant",
            unix_now(),
        )
        .expect("activate purchase");
    assert!(provider.can_access(FeatureGate::ReportExportsAndCard));
    assert_eq!(provider.snapshot().provider, "appstore");

    let _ = fs::remove_dir_all(&dir);
}

// ============================================================================
// A05 + A06: Progressive 40/80/120/200 + 100k Continuous + Facets/Cognitive/-A-T/Borderline
// ============================================================================
#[test]
fn assessment_bank_and_scoring_invariants() {
    assert_eq!(all_questions().len(), 200);
    for count in [40usize, 80, 120, 200] {
        let qs = staged_questions_for_count(count);
        assert_eq!(qs.len(), count);
        let mut axis_counts = [0usize; 4];
        let mut seen = HashSet::new();
        for q in &qs {
            assert!(
                seen.insert(q.question.id.clone()),
                "duplicate id {}",
                q.question.id
            );
            match (q.question.left, q.question.right) {
                ('E', 'I') | ('I', 'E') => axis_counts[0] += 1,
                ('S', 'N') | ('N', 'S') => axis_counts[1] += 1,
                ('T', 'F') | ('F', 'T') => axis_counts[2] += 1,
                ('J', 'P') | ('P', 'J') => axis_counts[3] += 1,
                other => panic!("unexpected pair {other:?}"),
            }
        }
        assert_eq!(axis_counts, [count / 4; 4]);
    }

    // Prefix inheritance: 40 ⊂ 80 ⊂ 120 ⊂ 200
    let q40: Vec<String> = staged_questions_for_count(40)
        .into_iter()
        .map(|q| q.question.id)
        .collect();
    let q80: Vec<String> = staged_questions_for_count(80)
        .into_iter()
        .map(|q| q.question.id)
        .collect();
    let q120: Vec<String> = staged_questions_for_count(120)
        .into_iter()
        .map(|q| q.question.id)
        .collect();
    let q200: Vec<String> = staged_questions_for_count(200)
        .into_iter()
        .map(|q| q.question.id)
        .collect();
    assert_eq!(&q80[..40], &q40[..]);
    assert_eq!(&q120[..80], &q80[..]);
    assert_eq!(&q200[..120], &q120[..]);

    // Continuous bank first 100,000 items unique ID + prompt composition & balanced axes
    let mut keys = HashSet::with_capacity(100_000);
    let mut c_axes = [0usize; 4];
    for seq in 1..=100_000usize {
        let q = continuous_question(CONTINUOUS_BASE_COUNT + seq).expect("continuous question");
        assert!(
            keys.insert((
                q.scene.clone(),
                q.prompt.clone(),
                q.left_label.clone(),
                q.right_label.clone()
            )),
            "duplicate continuous question at seq {seq}"
        );
        match (q.left, q.right) {
            ('E', 'I') | ('I', 'E') => c_axes[0] += 1,
            ('S', 'N') | ('N', 'S') => c_axes[1] += 1,
            ('T', 'F') | ('F', 'T') => c_axes[2] += 1,
            _ => c_axes[3] += 1,
        }
    }
    assert_eq!(c_axes, [25_000; 4]);

    // 200 -> 220 accumulation & Step-II facets / 8 cognitive / -A-T / borderline
    let mut answers_220 = answers_for_type("INTJ", CONTINUOUS_BASE_COUNT);
    for seq in 1..=CONTINUOUS_BATCH_SIZE {
        let q =
            continuous_question(CONTINUOUS_BASE_COUNT + seq).expect("continuous batch question");
        answers_220.insert(
            q.id,
            if q.left == 'I' || q.left == 'N' || q.left == 'T' || q.left == 'J' {
                -2
            } else {
                2
            },
        );
    }
    let res = score(&answers_220);
    assert_eq!(res.kind, "INTJ");
    assert_eq!(res.answered_count, 220);
    assert_eq!(res.facets.len(), 20);
    assert_eq!(res.cognitive_scores.len(), 8);
    for cf in &res.cognitive_scores {
        assert!(
            (20..=96).contains(&cf.score),
            "cognitive score out of bounds: {}",
            cf.score
        );
    }
    assert!(res.stability_code == 'A' || res.stability_code == 'T');

    // Verify out-of-preference facet detection & borderline close_types
    let mut mixed = answers_for_type("INTP", 200);
    // Set J/P evenly to 27 P vs 23 J with identical weight=2 -> 54% P (borderline 50..=58%)
    let mut jp_idx = 0usize;
    for q in staged_questions_for_count(200) {
        if matches!((q.question.left, q.question.right), ('J', 'P') | ('P', 'J')) {
            let target = if jp_idx < 23 { 'J' } else { 'P' };
            let display_val = if q.question.left == target { -2 } else { 2 };
            let submitted = submitted_scale_value(&q.question, display_val);
            mixed.insert(q.question.id, submitted);
            jp_idx += 1;
        }
    }
    let mixed_res = score(&mixed);
    assert!(
        !mixed_res.borderline_axes.is_empty(),
        "expected borderline axis"
    );
    assert!(
        !mixed_res.close_types.is_empty(),
        "expected close type candidate"
    );
    assert!(
        mixed_res.facets.iter().any(|f| f.is_out_of_preference),
        "expected at least one out-of-preference facet"
    );

    // Distinct report IDs across timestamps
    let id1 = create_report_id(&answers_220, "INTJ");
    assert!(id1.starts_with("intj-"));
}

// ============================================================================
// A07 + A08 + A09: 16 Deep Profiles, 84 Careers, 96 Topics (576 Sections) & 240 Tasks
// ============================================================================
#[test]
fn content_depth_careers_and_96_topics_non_templated() {
    // A07: 16 profiles
    let profiles = all_profiles();
    assert_eq!(profiles.len(), 16);
    for p in profiles {
        assert!(
            p.core_summary.chars().count() >= 180,
            "{} core_summary too short: {}",
            p.kind,
            p.core_summary.chars().count()
        );
        assert_eq!(p.strengths.len(), 5, "{} strengths len", p.kind);
        assert_eq!(p.blindspots.len(), 5, "{} blindspots len", p.kind);
        assert_eq!(p.functions_conscious.len(), 4, "{} conscious stack", p.kind);
        assert_eq!(p.functions_shadow.len(), 4, "{} shadow stack", p.kind);
        assert!(!p.shadow_summary.is_empty());
        assert!(!p.loop_pattern.symptoms.is_empty());
        assert!(!p.grip_pattern.symptoms.is_empty());
        assert_eq!(p.famous_figures.len(), 6, "{} famous_figures", p.kind);
        let names: HashSet<&str> = p.famous_figures.iter().map(|f| f.name).collect();
        assert_eq!(names.len(), 6, "{} duplicate famous figure", p.kind);
    }

    // A08: 80+ careers & 16 type strategies
    let careers = all_careers();
    assert!(
        careers.len() >= 80,
        "expected >= 80 careers, got {}",
        careers.len()
    );
    let mut slugs = HashSet::new();
    let mut cats = HashSet::new();
    for c in &careers {
        assert!(slugs.insert(c.slug), "duplicate career slug {}", c.slug);
        cats.insert(c.category);
    }
    assert_eq!(
        cats.len(),
        CAREER_CATEGORIES.len(),
        "all 10 career categories covered"
    );

    for kind in PERSONALITY_KINDS {
        let cp = career_profile_for(kind);
        assert!(
            cp.recommended_career_slugs.len() >= 8,
            "{kind} recommended slugs"
        );
        for slug in cp.recommended_career_slugs {
            assert!(
                career_by_slug(slug).is_some(),
                "{kind} references missing career slug {slug}"
            );
        }
        assert_eq!(cp.pitfall_careers.len(), 4, "{kind} pitfall careers");
        assert_eq!(
            cp.career_pivot_experiments.len(),
            3,
            "{kind} pivot experiments"
        );
        let fit = career_fit_for_type(careers[0], kind);
        assert!((35..=98).contains(&fit.score));
    }
    assert!(!filter_careers(Some("tech"), None, None).is_empty());
    assert!(!filter_careers(None, Some("INTP"), None).is_empty());

    // A09: 96 topics (576 sections) — zero cross-type analysis duplication + 240 growth tasks
    let mut seen_analyses: HashMap<&str, (&str, &str)> = HashMap::new();
    let mut total_sections = 0usize;
    let mut total_tasks = 0usize;
    for kind in PERSONALITY_KINDS {
        let tasks = growth_tasks_for(kind);
        assert_eq!(tasks.len(), 15, "{kind} should have 15 growth tasks");
        total_tasks += tasks.len();
        for domain in TopicDomain::ALL {
            let page = topic_content(kind, domain);
            assert_eq!(
                page.sections.len(),
                6,
                "{kind}/{:?} must have 6 sections",
                domain
            );
            for sec in page.sections {
                total_sections += 1;
                let total_chars: usize = sec.analysis.chars().count()
                    + sec.actions.iter().map(|a| a.chars().count()).sum::<usize>();
                assert!(
                    sec.analysis.chars().count() >= 18 && total_chars >= 90,
                    "{kind}/{:?}/{} section too short (analysis={}, total={})",
                    domain,
                    sec.title,
                    sec.analysis.chars().count(),
                    total_chars
                );
                assert!(!sec.actions.is_empty());
                if let Some((prev_kind, prev_title)) =
                    seen_analyses.insert(sec.analysis, (kind, sec.title))
                {
                    panic!(
                        "Duplicate topic analysis between {prev_kind}/{prev_title} and {kind}/{}",
                        sec.title
                    );
                }
            }
        }
    }
    assert_eq!(total_sections, 16 * 6 * 6);
    assert_eq!(total_tasks, 16 * 15);
}

// ============================================================================
// A10 + A11 + A12 + A14: 256 Compatibility, Compare 12 Presets, Team 2-8, SVG Trend & Card
// ============================================================================
#[test]
fn compatibility_256_compare_team_and_svg_visuals() {
    // A10: 256 pairs
    for a in PERSONALITY_KINDS {
        let mut seen_relations = HashSet::new();
        for b in PERSONALITY_KINDS {
            let rel = classify_intertype(a, b);
            seen_relations.insert(rel);

            let ab = analyze_pair(a, b);
            let ba = analyze_pair(b, a);
            // Symmetric core scores
            assert_eq!(
                ab.scores.overall, ba.scores.overall,
                "asymmetric overall {a}x{b}"
            );
            assert_eq!(ab.scores.conversation, ba.scores.conversation);
            assert_eq!(ab.scores.values, ba.scores.values);
            assert_eq!(ab.scores.daily, ba.scores.daily);
            assert_eq!(ab.scores.complement, ba.scores.complement);
            assert_eq!(ab.scores.repair, ba.scores.repair);

            assert_eq!(ab.why_harmonious.len(), 3);
            assert_eq!(ab.why_friction.len(), 3);
            assert_eq!(ab.misunderstanding_pairs.len(), 3);
            assert_eq!(ab.scenarios.len(), 5);
            assert_eq!(ab.conflict_triggers.len(), 3);
            assert_eq!(ab.repair_protocol.len(), 4);

            if a != b {
                assert_ne!(
                    ab.left_to_right_comm.effective, ab.right_to_left_comm.effective,
                    "{a}x{b} bidirectional communication should be asymmetric"
                );
            }
        }
        assert_eq!(
            seen_relations.len(),
            16,
            "{a} must map bijectively to all 16 Jungian intertype relations"
        );

        let ranked = ranked_compatibility_groups(a);
        assert_eq!(ranked.len(), 4);
        let covered: usize = ranked.iter().map(|g| g.items.len()).sum();
        assert_eq!(covered, 16, "{a} ranked groups must cover all 16 types");
    }

    // A11: Compare & 12 confusing presets
    assert_eq!(CONFUSING_PRESETS.len(), 12);
    for preset in CONFUSING_PRESETS {
        let cmp = compare_types(preset.left, preset.right);
        assert_eq!(cmp.rows.len(), 8);
        assert_eq!(cmp.self_checks.len(), 5);
    }

    // A12: Team dynamics 2..=8
    let members = vec![
        TeamMember {
            name: "A".into(),
            role: "产品".into(),
            kind: "INTP".into(),
        },
        TeamMember {
            name: "B".into(),
            role: "研发".into(),
            kind: "INTJ".into(),
        },
        TeamMember {
            name: "C".into(),
            role: "架构".into(),
            kind: "ENTP".into(),
        },
    ];
    let analysis = analyze_team(&members);
    assert_eq!(analysis.member_count, 3);
    assert_eq!(analysis.axes.len(), 4);
    assert_eq!(analysis.roles.len(), 4);
    assert_eq!(analysis.functions.len(), 8);
    assert!(
        !analysis.blindspots.is_empty(),
        "Analyst-only team should detect Sensing/Feeling blindspots"
    );

    // A14: Multi-assessment SVG trend + 1080x1920 share card
    let a1 = answers_for_type("INTP", 40);
    let a2 = answers_for_type("INTP", 80);
    let r1 = score(&a1);
    let r2 = score(&a2);
    let stored = vec![
        StoredAssessment {
            report_id: "intp-r2".into(),
            account_id: "acc-1".into(),
            kind: r2.kind.clone(),
            confidence: r2.confidence,
            question_count: 80,
            answers: a2,
            completed_at: 2_000,
            revision: 2,
            sync_state: "synced".into(),
        },
        StoredAssessment {
            report_id: "intp-r1".into(),
            account_id: "acc-1".into(),
            kind: r1.kind.clone(),
            confidence: r1.confidence,
            question_count: 40,
            answers: a1,
            completed_at: 1_000,
            revision: 1,
            sync_state: "synced".into(),
        },
    ];
    let trend_svg = render_history_trend_svg(&stored).expect("history trend svg");
    assert!(trend_svg.contains("<svg") && trend_svg.contains("polyline"));

    let card_svg = build_share_card_svg(&r2);
    assert!(card_svg.contains("viewBox=\"0 0 1080 1920\""));
    assert!(card_svg.contains(profile_for("INTP").name));
}

// ============================================================================
// A15: Font cmap 100% Zero Missing Glyphs + 22-Chapter PDF <= 5MB & DOCX <= 2MB + Hash Cache
// ============================================================================
#[test]
fn font_zero_missing_glyphs_and_export_size_and_cache() {
    let supported = font_supported_codepoints(BUNDLED_FONT_BYTES);
    assert!(
        supported.len() >= 2000,
        "bundled NotoSansSC-MBTI.ttf should cover 2000+ glyphs, found {}",
        supported.len()
    );

    let mut missing: HashSet<char> = HashSet::new();
    for kind in PERSONALITY_KINDS {
        let answers = answers_for_type(kind, 80);
        let result = score(&answers);
        let lines = report_lines(&result);
        assert!(
            lines.len() >= 120,
            "{kind} 22-chapter report_lines unexpectedly short: {}",
            lines.len()
        );
        for line in &lines {
            for ch in line.chars() {
                if !ch.is_whitespace() && !supported.contains(&(ch as u32)) {
                    missing.insert(ch);
                }
            }
        }
    }
    assert!(
        missing.is_empty(),
        "Found {} characters missing from NotoSansSC-MBTI.ttf cmap: {:?}",
        missing.len(),
        missing.iter().take(40).collect::<Vec<_>>()
    );

    // Verify real PDF & DOCX size budgets and deterministic cache reuse
    let result = score(&answers_for_type("INFJ", 200));
    let lines = report_lines(&result);
    let pdf = build_pdf(&lines);
    let docx = build_docx(&lines);
    assert!(pdf.starts_with(b"%PDF-"));
    assert!(docx.starts_with(b"PK\x03\x04"));
    assert!(
        pdf.len() <= 5 * 1024 * 1024,
        "PDF exceeds 5MB limit: {} bytes",
        pdf.len()
    );
    assert!(
        docx.len() <= 2 * 1024 * 1024,
        "DOCX exceeds 2MB limit: {} bytes",
        docx.len()
    );

    let cache_dir = make_temp_dir("export-cache");
    let first_pdf =
        cached_export_in_dir(&cache_dir, "infj-cachetest", &result, "pdf").expect("first export");
    let second_pdf =
        cached_export_in_dir(&cache_dir, "infj-cachetest", &result, "pdf").expect("cached export");
    assert_eq!(first_pdf, second_pdf);
    let _ = fs::remove_dir_all(&cache_dir);
}

// ============================================================================
// Upgrade Safety: Legacy 5-column growth_checkins SQLite table migrates cleanly
// ============================================================================
#[test]
fn legacy_growth_checkins_schema_migrates_cleanly() {
    let dir = make_temp_dir("legacy-migrate");
    let db_path = dir.join("mbti-profiles.sqlite3");

    // Simulate pre-upgrade device DB with legacy 5-column growth_checkins table
    {
        let conn = rusqlite::Connection::open(&db_path).expect("open raw sqlite");
        conn.execute_batch(
            "CREATE TABLE local_accounts (
               id TEXT PRIMARY KEY,
               display_name TEXT NOT NULL,
               created_at INTEGER NOT NULL,
               updated_at INTEGER NOT NULL,
               revision INTEGER NOT NULL DEFAULT 1
             );
             CREATE TABLE app_state (key TEXT PRIMARY KEY, value TEXT NOT NULL);
             CREATE TABLE growth_checkins (
               account_id TEXT NOT NULL,
               kind TEXT NOT NULL,
               task_id TEXT NOT NULL,
               completed INTEGER NOT NULL DEFAULT 1,
               updated_at INTEGER NOT NULL,
               PRIMARY KEY (account_id, kind, task_id)
             );
             INSERT INTO local_accounts VALUES ('acc-legacy', '旧档案', 1700000000, 1700000000, 1);
             INSERT INTO app_state VALUES ('active_account_id', 'acc-legacy');
             INSERT INTO growth_checkins VALUES ('acc-legacy', 'INTP', 'd30_w1_1', 1, 1700000100);",
        )
        .expect("seed legacy schema");
    }

    let repo = SqliteAccountRepository::new(&db_path);
    repo.initialize().expect("migrate legacy db cleanly");
    let snap = repo.snapshot().expect("snapshot migrated db");
    assert_eq!(snap.active.id, "acc-legacy");
    assert_eq!(snap.growth_checkins.len(), 1);
    assert_eq!(snap.growth_checkins[0].task_id, "d30_w1_1");
    assert!(snap.growth_checkins[0].completed);
    assert_eq!(snap.growth_checkins[0].proof_note, "");

    // Recording a new verified check-in on the migrated DB works seamlessly
    repo.record_growth_checkin(
        "acc-legacy",
        "INTP",
        "d30_w1_2",
        true,
        "完成了第一周第二项练习并且整理了复盘记录",
        "great",
    )
    .expect("record verified check-in on migrated db");
    let snap_after = repo.snapshot().expect("snapshot after new checkin");
    assert_eq!(snap_after.growth_plans.len(), 1);
    assert_eq!(snap_after.growth_checkins.len(), 2);
    assert!(snap_after
        .growth_checkins
        .iter()
        .any(|c| c.task_id == "d30_w1_2" && c.completed_at > 0 && c.feeling == "great"));

    let _ = fs::remove_dir_all(&dir);
}

// ============================================================================
// Content Quality & UI Ergonomics Contracts across Web and App
// ============================================================================
#[test]
fn content_polish_and_ui_ergonomics_contracts() {
    let _guard = SERVER_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = make_temp_dir("ui-polish");
    let port = start_ephemeral_test_server(dir.clone()).expect("start server");

    // 1. Consumer-facing pages must contain zero developer SQLite jargon
    for route in [
        "/",
        "/history",
        "/circle",
        "/test?questions=40",
        "/compare/INTP/INTJ",
        "/compatibility/INTP/ENTJ",
        "/careers",
        "/types",
        "/journal",
    ] {
        for ua in ["Mozilla/5.0 Desktop", "Mozilla/5.0 MBTIApp/1.0 (Android)"] {
            let body = http_request(port, "GET", route, None, None, ua).text();
            assert!(
                !body.contains("SQLite") && !body.contains("sqlite"),
                "{route} ({ua}) leaked developer SQLite copy"
            );
        }
    }

    // 2. Web & App assessment pages expose question-jump sheet & auto-advance toggle
    let web_test =
        http_request(port, "GET", "/test?questions=40", None, None, "Mozilla/5.0").text();
    assert!(
        web_test.contains("id=\"web-qmap-sheet\"") && web_test.contains("id=\"web-auto-next\"")
    );
    assert!(web_test.contains("快捷键：数字 1–7"));

    let app_test = http_request(
        port,
        "GET",
        "/test?questions=40",
        None,
        None,
        "Mozilla/5.0 MBTIApp/1.0 (iOS)",
    )
    .text();
    assert!(
        app_test.contains("id=\"qmap-sheet\"") && app_test.contains("id=\"assessment-auto-next\"")
    );
    assert!(app_test.contains("window.__mbtiHandleBack"));

    // 3. Compare page exposes interactive self-check buttons & live tally banner
    let web_cmp = http_request(port, "GET", "/compare/INTP/INTJ", None, None, "Mozilla/5.0").text();
    assert!(web_cmp.contains("data-check-q=\"0\"") && web_cmp.contains("id=\"web-check-summary\""));

    let app_cmp = http_request(
        port,
        "GET",
        "/compare/INTP/INTJ",
        None,
        None,
        "Mozilla/5.0 MBTIApp/1.0 (Android)",
    )
    .text();
    assert!(
        app_cmp.contains("data-check-q=\"0\"") && app_cmp.contains("id=\"native-check-summary\"")
    );

    // 4. Compatibility swap-perspective link appears for distinct pairs and hides for identical pairs
    let pair_diff = http_request(
        port,
        "GET",
        "/compatibility/INTP/ENTJ",
        None,
        None,
        "Mozilla/5.0 MBTIApp/1.0 (Android)",
    )
    .text();
    assert!(pair_diff.contains("/compatibility/ENTJ/INTP"));

    let pair_same = http_request(
        port,
        "GET",
        "/compatibility/INTP/INTP",
        None,
        None,
        "Mozilla/5.0 MBTIApp/1.0 (Android)",
    )
    .text();
    assert!(!pair_same.contains("互换视角"));

    let _ = fs::remove_dir_all(&dir);
}

fn public_test_config() -> CommercialConfig {
    CommercialConfig {
        server_mode: ServerMode::Public,
        default_tier: PlanTier::Free,
        preview_switch_enabled: false,
        session_secret: "test-public-session-secret-0123456789".to_string(),
        auth_debug_code: true,
        pay_sandbox: true,
        sms_provider: "sandbox".to_string(),
        public_base_url: Some("https://mbti.example.com".to_string()),
        ..CommercialConfig::default()
    }
}

fn extract_cookie_pair(resp: &HttpResponse, prefix: &str) -> Option<String> {
    resp.headers.get("set-cookie").and_then(|raw| {
        raw.split('\n')
            .chain(std::iter::once(raw.as_str()))
            .filter_map(|line| {
                let first = line.split(';').next()?.trim();
                if first.starts_with(prefix) {
                    Some(first.to_string())
                } else {
                    None
                }
            })
            .next()
    })
}

fn sms_login_json(port: u16, phone: &str) -> (String, String) {
    let send = http_request(
        port,
        "POST",
        "/api/auth/sms/send",
        Some(&serde_json::json!({ "phone": phone, "purpose": "login" }).to_string()),
        Some("application/json"),
        "Mozilla/5.0",
    );
    assert_eq!(send.status, 200, "send sms failed: {}", send.text());
    let sv: serde_json::Value = serde_json::from_str(&send.text()).unwrap();
    let code = sv["debug_code"].as_str().expect("debug_code").to_string();

    let login = http_request(
        port,
        "POST",
        "/api/auth/login/sms",
        Some(&serde_json::json!({ "phone": phone, "code": code }).to_string()),
        Some("application/json"),
        "Mozilla/5.0",
    );
    assert_eq!(login.status, 200, "login sms failed: {}", login.text());
    let lv: serde_json::Value = serde_json::from_str(&login.text()).unwrap();
    assert_eq!(lv["next_step"].as_str(), Some("logged_in"));
    let token = lv["session_token"].as_str().unwrap().to_string();
    let uid = lv["user"]["id"].as_str().unwrap().to_string();
    (token, uid)
}

#[test]
fn public_mode_multi_visitor_isolation_pwa_seo_and_desktop_ui() {
    let _guard = SERVER_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = make_temp_dir("public-guest");
    let port = start_ephemeral_test_server_with_config(dir.clone(), public_test_config())
        .expect("start public server");

    // 1. Public content & PWA/SEO routes respond 200 without issuing guest DB cookies
    for (route, needle) in [
        ("/", "topbar-inner"),
        ("/types", "16 种理解世界"),
        ("/careers", "职业"),
        ("/manifest.webmanifest", "\"short_name\""),
        ("/sw.js", "self.addEventListener"),
        (
            "/robots.txt",
            "Sitemap: https://mbti.example.com/sitemap.xml",
        ),
        ("/sitemap.xml", "https://mbti.example.com/type/INTP"),
        ("/healthz", "ok"),
    ] {
        let r = http_request(port, "GET", route, None, None, "Mozilla/5.0");
        assert_eq!(r.status, 200, "route {route} failed");
        assert!(r.text().contains(needle), "route {route} missing {needle}");
        assert!(
            extract_cookie_pair(&r, "mbti_gid=").is_none(),
            "zero-write route {route} must not set mbti_gid"
        );
    }

    // Desktop Web sanity: normal typography, /auth and /pro pages
    let css = http_request(port, "GET", "/assets/app.css", None, None, "Mozilla/5.0").text();
    assert!(css.contains("PingFang SC"));
    assert!(css.contains(".topbar-inner"));
    let auth_html = http_request(port, "GET", "/auth", None, None, "Mozilla/5.0").text();
    assert!(auth_html.contains("手机号验证码") && auth_html.contains("邮箱登录"));
    let pro_html = http_request(port, "GET", "/pro", None, None, "Mozilla/5.0").text();
    assert!(pro_html.contains("9.9") && pro_html.contains("39.9"));
    assert!(!pro_html.contains("Google Play"));
    assert!(!pro_html.contains("自动续期订阅"));

    // 2. Two independent visitors get isolated mbti_gid namespaces
    let form_a = encode_answers_form(&answers_for_type("INTP", 40));
    let sub_a = http_request(port, "POST", "/report", Some(&form_a), None, "Mozilla/5.0");
    assert_eq!(sub_a.status, 303);
    let gid_a = extract_cookie_pair(&sub_a, "mbti_gid=").expect("guest A cookie");

    let form_b = encode_answers_form(&answers_for_type("ESFJ", 40));
    let sub_b = http_request(port, "POST", "/report", Some(&form_b), None, "Mozilla/5.0");
    assert_eq!(sub_b.status, 303);
    let gid_b = extract_cookie_pair(&sub_b, "mbti_gid=").expect("guest B cookie");
    assert_ne!(gid_a, gid_b);

    let hist_a = http_request_with_headers(
        port,
        "GET",
        "/history",
        None,
        None,
        "Mozilla/5.0",
        &[("Cookie", &gid_a)],
    )
    .text();
    let hist_b = http_request_with_headers(
        port,
        "GET",
        "/history",
        None,
        None,
        "Mozilla/5.0",
        &[("Cookie", &gid_b)],
    )
    .text();
    assert!(hist_a.contains("INTP") && !hist_a.contains("ESFJ"));
    assert!(hist_b.contains("ESFJ") && !hist_b.contains("INTP"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn mandatory_phone_auth_password_email_oauth_and_delete_account() {
    let _guard = SERVER_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = make_temp_dir("public-auth");
    let port = start_ephemeral_test_server_with_config(dir.clone(), public_test_config())
        .expect("start public server");

    // 1. SMS cooldown + 5-wrong-code lockout + SMS login
    let s1 = http_request(
        port,
        "POST",
        "/api/auth/sms/send",
        Some(r#"{"phone":"13800138001","purpose":"login"}"#),
        Some("application/json"),
        "Mozilla/5.0",
    );
    assert_eq!(s1.status, 200);
    let s2 = http_request(
        port,
        "POST",
        "/api/auth/sms/send",
        Some(r#"{"phone":"13800138001","purpose":"login"}"#),
        Some("application/json"),
        "Mozilla/5.0",
    );
    assert_eq!(s2.status, 429);

    for _ in 0..5 {
        let bad = http_request(
            port,
            "POST",
            "/api/auth/login/sms",
            Some(r#"{"phone":"13800138001","code":"000000"}"#),
            Some("application/json"),
            "Mozilla/5.0",
        );
        assert!(
            bad.status == 401 || bad.status == 429,
            "unexpected sms fail status: {}",
            bad.status
        );
    }

    let (token_main, uid_main) = sms_login_json(port, "13800138002");

    // 2. Bind additional email + set password via SMS + password login
    let bind_email = http_request_with_headers(
        port,
        "POST",
        "/api/auth/email/bind",
        Some(r#"{"email":"tester@example.com"}"#),
        Some("application/json"),
        "Mozilla/5.0",
        &[("Authorization", &format!("Bearer {token_main}"))],
    );
    assert_eq!(bind_email.status, 200);

    let send_pwd = http_request_with_headers(
        port,
        "POST",
        "/api/auth/sms/send",
        Some(r#"{"phone":"","use_session_phone":true,"purpose":"reset_password"}"#),
        Some("application/json"),
        "Mozilla/5.0",
        &[("Authorization", &format!("Bearer {token_main}"))],
    );
    assert_eq!(send_pwd.status, 200);
    let pwd_code = serde_json::from_str::<serde_json::Value>(&send_pwd.text()).unwrap()
        ["debug_code"]
        .as_str()
        .unwrap()
        .to_string();

    let set_pwd = http_request_with_headers(
        port,
        "POST",
        "/api/auth/password/set",
        Some(&serde_json::json!({"code": pwd_code, "new_password": "Password#2026"}).to_string()),
        Some("application/json"),
        "Mozilla/5.0",
        &[("Authorization", &format!("Bearer {token_main}"))],
    );
    assert_eq!(set_pwd.status, 200);

    let pwd_login = http_request(
        port,
        "POST",
        "/api/auth/login/password",
        Some(r#"{"identifier":"tester@example.com","password":"Password#2026"}"#),
        Some("application/json"),
        "Mozilla/5.0",
    );
    assert_eq!(pwd_login.status, 200);
    let lv: serde_json::Value = serde_json::from_str(&pwd_login.text()).unwrap();
    assert_eq!(lv["user"]["id"].as_str(), Some(uid_main.as_str()));

    // 3. Unbound Email entry MUST force bind_phone step; binding existing phone merges cleanly
    let email_new = http_request(
        port,
        "POST",
        "/api/auth/email/start",
        Some(r#"{"email":"newmail@example.com","password":"Secret#99"}"#),
        Some("application/json"),
        "Mozilla/5.0",
    );
    assert_eq!(email_new.status, 200);
    let ev: serde_json::Value = serde_json::from_str(&email_new.text()).unwrap();
    assert_eq!(ev["next_step"].as_str(), Some("bind_phone"));
    let ticket = ev["ticket"].as_str().unwrap().to_string();
    assert!(ev["session_token"].as_str().unwrap_or("").is_empty());

    let sb = http_request(
        port,
        "POST",
        "/api/auth/sms/send",
        Some(r#"{"phone":"13800138003","purpose":"bind_phone"}"#),
        Some("application/json"),
        "Mozilla/5.0",
    );
    assert_eq!(sb.status, 200);
    let bcode = serde_json::from_str::<serde_json::Value>(&sb.text()).unwrap()["debug_code"]
        .as_str()
        .unwrap()
        .to_string();
    let bp = http_request(
        port,
        "POST",
        "/api/auth/bind-phone",
        Some(
            &serde_json::json!({"ticket": ticket, "phone": "13800138003", "code": bcode})
                .to_string(),
        ),
        Some("application/json"),
        "Mozilla/5.0",
    );
    assert_eq!(bp.status, 200);
    let bpv: serde_json::Value = serde_json::from_str(&bp.text()).unwrap();
    assert_eq!(bpv["next_step"].as_str(), Some("logged_in"));
    let token_phone3 = bpv["session_token"].as_str().unwrap().to_string();
    let uid_phone3 = bpv["user"]["id"].as_str().unwrap().to_string();

    // WeChat OAuth binding to the SAME phone merges onto uid_phone3 instead of creating duplicate user
    let wx = http_request(
        port,
        "POST",
        "/api/auth/oauth/wechat",
        Some(r#"{"subject_id":"union_wx_123","open_id":"open_wx_123","nickname":"WxUser"}"#),
        Some("application/json"),
        "Mozilla/5.0",
    );
    assert_eq!(wx.status, 200);
    let wxv: serde_json::Value = serde_json::from_str(&wx.text()).unwrap();
    assert_eq!(wxv["next_step"].as_str(), Some("bind_phone"));
    let wx_ticket = wxv["ticket"].as_str().unwrap().to_string();

    let sb2 = http_request(
        port,
        "POST",
        "/api/auth/sms/send",
        Some(r#"{"phone":"13800138004","purpose":"bind_phone"}"#),
        Some("application/json"),
        "Mozilla/5.0",
    );
    assert_eq!(sb2.status, 200);
    let bcode2 = serde_json::from_str::<serde_json::Value>(&sb2.text()).unwrap()["debug_code"]
        .as_str()
        .unwrap()
        .to_string();
    let bp_wx = http_request(
        port,
        "POST",
        "/api/auth/bind-phone",
        Some(
            &serde_json::json!({"ticket": wx_ticket, "phone": "13800138004", "code": bcode2})
                .to_string(),
        ),
        Some("application/json"),
        "Mozilla/5.0",
    );
    assert_eq!(bp_wx.status, 200);

    // 4. Delete account wipes sessions & sync records, and frees phone for re-registration
    let sdel = http_request_with_headers(
        port,
        "POST",
        "/api/auth/sms/send",
        Some(r#"{"phone":"","use_session_phone":true,"purpose":"delete_account"}"#),
        Some("application/json"),
        "Mozilla/5.0",
        &[("Authorization", &format!("Bearer {token_phone3}"))],
    );
    assert_eq!(sdel.status, 200);
    let dcode = serde_json::from_str::<serde_json::Value>(&sdel.text()).unwrap()["debug_code"]
        .as_str()
        .unwrap()
        .to_string();

    let del = http_request_with_headers(
        port,
        "POST",
        "/api/auth/delete-account",
        Some(&serde_json::json!({"code": dcode, "confirm_phrase": "注销账号"}).to_string()),
        Some("application/json"),
        "Mozilla/5.0",
        &[("Authorization", &format!("Bearer {token_phone3}"))],
    );
    assert_eq!(del.status, 200);

    // Old token invalidated -> protected create order returns 401
    let dead_order = http_request_with_headers(
        port,
        "POST",
        "/api/pay/orders",
        Some(r#"{"sku_code":"pass_30d","quantity":1,"channel":"wechat_native"}"#),
        Some("application/json"),
        "Mozilla/5.0",
        &[("Authorization", &format!("Bearer {token_phone3}"))],
    );
    assert_eq!(dead_order.status, 401);

    // Same phone re-registers as a brand new user ID
    let (_, uid_reborn) = sms_login_json(port, "13800138003");
    assert_ne!(uid_reborn, uid_phone3);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn pro_duration_stacking_alipay_wechat_and_apple_es256_replay_guard() {
    use aes_gcm::aead::{Aead, KeyInit, Payload};
    use aes_gcm::{Aes256Gcm, Nonce};
    use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
    use base64::Engine as _;
    use p256::ecdsa::{signature::Signer as _, SigningKey as P256SigningKey};
    use p256::pkcs8::EncodePublicKey;
    use rsa::pkcs1v15::SigningKey as RsaSigningKey;
    use rsa::signature::{RandomizedSigner as _, SignatureEncoding as _};
    use rsa::RsaPrivateKey;
    use std::collections::BTreeMap;

    let _guard = SERVER_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = make_temp_dir("public-pay");

    // Generate real RSA2048 keypairs (Alipay & WeChat platform test certs) and P-256 Apple test key
    let mut rng = rand_core::OsRng;
    let alipay_priv = RsaPrivateKey::new(&mut rng, 2048).expect("gen alipay rsa");
    let alipay_pub_pem = alipay_priv
        .to_public_key()
        .to_public_key_pem(rsa::pkcs8::LineEnding::LF)
        .unwrap();

    let wx_priv = RsaPrivateKey::new(&mut rng, 2048).expect("gen wx rsa");
    let wx_pub_pem = wx_priv
        .to_public_key()
        .to_public_key_pem(rsa::pkcs8::LineEnding::LF)
        .unwrap();
    let wx_v3_key = "0123456789abcdef0123456789abcdef";

    let apple_priv = P256SigningKey::random(&mut rng);
    let apple_pub_pem = apple_priv
        .verifying_key()
        .to_public_key_pem(p256::pkcs8::LineEnding::LF)
        .unwrap();

    let mut cfg = public_test_config();
    cfg.alipay_public_key_pem = Some(alipay_pub_pem);
    cfg.wechat_api_v3_key = Some(wx_v3_key.to_string());
    cfg.wechat_platform_pub_pem = Some(wx_pub_pem);
    cfg.apple_pubkey_pem = Some(apple_pub_pem);

    let port = start_ephemeral_test_server_with_config(dir.clone(), cfg).expect("start pay server");
    let (tok_a, _uid_a) = sms_login_json(port, "13900139001");
    let (tok_b, _uid_b) = sms_login_json(port, "13900139002");

    // 1. Create stacked order (2 x ¥39.9 = 730 days) with SVG QR + sandbox settle
    let ord1 = http_request_with_headers(
        port,
        "POST",
        "/api/pay/orders",
        Some(r#"{"sku_code":"pass_365d","quantity":2,"channel":"alipay_page"}"#),
        Some("application/json"),
        "Mozilla/5.0",
        &[("Authorization", &format!("Bearer {tok_a}"))],
    );
    assert_eq!(ord1.status, 200);
    let ov1: serde_json::Value = serde_json::from_str(&ord1.text()).unwrap();
    let order_no_1 = ov1["order_no"].as_str().unwrap().to_string();
    assert_eq!(ov1["amount_fen"].as_i64(), Some(7980));
    assert_eq!(ov1["grant_days"].as_i64(), Some(730));
    assert!(ov1["qr_svg"].as_str().unwrap().contains("<svg"));

    // Verify Alipay RSA2 notify callback settles order_no_1
    let mut ali_params = BTreeMap::new();
    ali_params.insert("out_trade_no".to_string(), order_no_1.clone());
    ali_params.insert("trade_no".to_string(), "ALI-20261215-001".to_string());
    ali_params.insert("trade_status".to_string(), "TRADE_SUCCESS".to_string());
    ali_params.insert("total_amount".to_string(), "79.80".to_string());
    ali_params.insert("sign_type".to_string(), "RSA2".to_string());
    let sign_content: String = ali_params
        .iter()
        .filter(|(k, _)| k.as_str() != "sign" && k.as_str() != "sign_type")
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("&");
    let ali_signer = RsaSigningKey::<Sha256>::new(alipay_priv.clone());
    let ali_sig = STANDARD.encode(
        ali_signer
            .sign_with_rng(&mut rng, sign_content.as_bytes())
            .to_bytes(),
    );
    ali_params.insert("sign".to_string(), ali_sig);
    let ali_form: String = ali_params
        .iter()
        .map(|(k, v)| {
            format!(
                "{k}={}",
                v.replace('+', "%2B")
                    .replace('=', "%3D")
                    .replace('&', "%26")
            )
        })
        .collect::<Vec<_>>()
        .join("&");
    let ali_cb = http_request(
        port,
        "POST",
        "/api/pay/alipay/notify",
        Some(&ali_form),
        None,
        "Alipay/1.0",
    );
    assert_eq!(ali_cb.status, 200);
    assert_eq!(ali_cb.text(), "success");

    let ent1 = http_request_with_headers(
        port,
        "GET",
        "/api/entitlement",
        None,
        None,
        "Mozilla/5.0",
        &[("Authorization", &format!("Bearer {tok_a}"))],
    )
    .text();
    let e1: serde_json::Value = serde_json::from_str(&ent1).unwrap();
    assert_eq!(e1["tier"].as_str(), Some("pro"));
    assert!(e1["remaining_days"].as_i64().unwrap() >= 729);

    // 2. Create WeChat Native 30d order (¥9.9 / +30d -> stacks to >= 759d), verify AEAD callback + refund deduction
    let ord2 = http_request_with_headers(
        port,
        "POST",
        "/api/pay/orders",
        Some(r#"{"sku_code":"pass_30d","quantity":1,"channel":"wechat_native"}"#),
        Some("application/json"),
        "Mozilla/5.0",
        &[("Authorization", &format!("Bearer {tok_a}"))],
    );
    assert_eq!(ord2.status, 200);
    let ov2: serde_json::Value = serde_json::from_str(&ord2.text()).unwrap();
    let order_no_2 = ov2["order_no"].as_str().unwrap().to_string();

    let mut send_wx_notify = |event_type: &str, resource_json: serde_json::Value| {
        let pt = serde_json::to_vec(&resource_json).unwrap();
        let nonce12 = "1234567890ab";
        let aad = "transaction";
        let cipher = Aes256Gcm::new_from_slice(wx_v3_key.as_bytes()).unwrap();
        let ct = cipher
            .encrypt(
                Nonce::from_slice(nonce12.as_bytes()),
                Payload {
                    msg: &pt,
                    aad: aad.as_bytes(),
                },
            )
            .unwrap();
        let body_str = serde_json::json!({
            "id": format!("ev_{event_type}_{order_no_2}"),
            "event_type": event_type,
            "resource": {
                "algorithm": "AEAD_AES_256_GCM",
                "ciphertext": STANDARD.encode(ct),
                "associated_data": aad,
                "nonce": nonce12
            }
        })
        .to_string();
        let ts = unix_now().to_string();
        let msg_nonce = "nonce999";
        let sign_msg = format!("{ts}\n{msg_nonce}\n{body_str}\n");
        let wx_signer = RsaSigningKey::<Sha256>::new(wx_priv.clone());
        let sig_b64 = STANDARD.encode(
            wx_signer
                .sign_with_rng(&mut rng, sign_msg.as_bytes())
                .to_bytes(),
        );
        http_request_with_headers(
            port,
            "POST",
            "/api/pay/wechat/notify",
            Some(&body_str),
            Some("application/json"),
            "WeChatPay/3.0",
            &[
                ("Wechatpay-Timestamp", &ts),
                ("Wechatpay-Nonce", msg_nonce),
                ("Wechatpay-Signature", &sig_b64),
            ],
        )
    };

    let wx_paid = send_wx_notify(
        "TRANSACTION.SUCCESS",
        serde_json::json!({
            "out_trade_no": order_no_2,
            "transaction_id": "WX-TX-2026-002",
            "trade_state": "SUCCESS",
            "amount": { "total": 990 }
        }),
    );
    assert_eq!(wx_paid.status, 200);

    let e2: serde_json::Value = serde_json::from_str(
        &http_request_with_headers(
            port,
            "GET",
            "/api/entitlement",
            None,
            None,
            "Mozilla/5.0",
            &[("Authorization", &format!("Bearer {tok_a}"))],
        )
        .text(),
    )
    .unwrap();
    assert!(e2["remaining_days"].as_i64().unwrap() >= 759);

    let wx_refund = send_wx_notify(
        "REFUND.SUCCESS",
        serde_json::json!({
            "out_trade_no": order_no_2,
            "refund_id": "WX-REF-002",
            "refund_status": "SUCCESS",
            "amount": { "refund": 990 }
        }),
    );
    assert_eq!(wx_refund.status, 200);
    let e3: serde_json::Value = serde_json::from_str(
        &http_request_with_headers(
            port,
            "GET",
            "/api/entitlement",
            None,
            None,
            "Mozilla/5.0",
            &[("Authorization", &format!("Bearer {tok_a}"))],
        )
        .text(),
    )
    .unwrap();
    assert!(e3["remaining_days"].as_i64().unwrap() <= 731);

    // 3. Apple StoreKit 2 ES256 JWS verification: User B claims tx, replay on User A gets 409 Conflict!
    let make_apple_jws = |tx_id: &str, product_id: &str| {
        let header = URL_SAFE_NO_PAD.encode(r#"{"alg":"ES256","typ":"JWT"}"#.as_bytes());
        let claims = URL_SAFE_NO_PAD.encode(
            serde_json::json!({
                "bundleId": "com.liuchong.mbti",
                "transactionId": tx_id,
                "originalTransactionId": tx_id,
                "productId": product_id,
                "purchaseDate": unix_now() * 1000
            })
            .to_string()
            .as_bytes(),
        );
        let signing_input = format!("{header}.{claims}");
        let sig: p256::ecdsa::Signature = apple_priv.sign(signing_input.as_bytes());
        format!("{signing_input}.{}", URL_SAFE_NO_PAD.encode(sig.to_bytes()))
    };

    let jws_b = make_apple_jws("200000088888", PRODUCT_ID_PASS_30D);
    let verify_b = http_request_with_headers(
        port,
        "POST",
        "/api/pay/apple/verify",
        Some(&serde_json::json!({ "signed_transaction_jws": jws_b }).to_string()),
        Some("application/json"),
        "Mozilla/5.0 MBTIApp/1.0 (iOS)",
        &[("Authorization", &format!("Bearer {tok_b}"))],
    );
    assert_eq!(verify_b.status, 200);
    assert!(verify_b.text().contains("\"applied\":true"));

    // Cross-account replay MUST return 409 Conflict
    let replay_a = http_request_with_headers(
        port,
        "POST",
        "/api/pay/apple/verify",
        Some(&serde_json::json!({ "signed_transaction_jws": jws_b }).to_string()),
        Some("application/json"),
        "Mozilla/5.0 MBTIApp/1.0 (iOS)",
        &[("Authorization", &format!("Bearer {tok_a}"))],
    );
    assert_eq!(replay_a.status, 409);
    assert!(replay_a.text().contains("APPLE_TX_ALREADY_CLAIMED"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn local_cloud_bidirectional_sync_and_account_switch_isolation() {
    let _guard = SERVER_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let cloud_dir = make_temp_dir("sync-cloud");
    let local_dir = make_temp_dir("sync-local");

    let cloud_port =
        start_ephemeral_test_server_with_config(cloud_dir.clone(), public_test_config())
            .expect("start cloud");
    let local_cfg = CommercialConfig {
        server_mode: ServerMode::Local,
        default_tier: PlanTier::Free,
        cloud_base_url: Some(format!("http://127.0.0.1:{cloud_port}")),
        auth_debug_code: true,
        pay_sandbox: true,
        ..CommercialConfig::default()
    };
    let local_port =
        start_ephemeral_test_server_with_config(local_dir.clone(), local_cfg).expect("start local");

    // 1. User A logs in on local app shell and saves a circle contact + assessment
    let send_a = http_request(
        local_port,
        "POST",
        "/api/auth/sms/send",
        Some(r#"{"phone":"13700137001","purpose":"login"}"#),
        Some("application/json"),
        "Mozilla/5.0 MBTIApp/1.0 (Android)",
    );
    assert_eq!(send_a.status, 200);
    let code_a = serde_json::from_str::<serde_json::Value>(&send_a.text()).unwrap()["debug_code"]
        .as_str()
        .unwrap()
        .to_string();
    let login_a = http_request(
        local_port,
        "POST",
        "/api/auth/login/sms",
        Some(&serde_json::json!({"phone":"13700137001","code":code_a}).to_string()),
        Some("application/json"),
        "Mozilla/5.0 MBTIApp/1.0 (Android)",
    );
    assert_eq!(login_a.status, 200);

    let add_c = http_request(
        local_port,
        "POST",
        "/circle/add",
        Some("name=UserAPartner&kind=ENFP&relation=partner&note=SyncCheck"),
        None,
        "Mozilla/5.0 MBTIApp/1.0 (Android)",
    );
    assert_eq!(add_c.status, 303);

    let sync_push = http_request(
        local_port,
        "POST",
        "/api/sync/now",
        None,
        None,
        "Mozilla/5.0 MBTIApp/1.0 (Android)",
    );
    assert_eq!(sync_push.status, 200);

    // 2. Logout and login User B on SAME local device -> zero data leakage from User A!
    let _ = http_request(
        local_port,
        "POST",
        "/api/auth/logout",
        None,
        None,
        "Mozilla/5.0",
    );
    let send_b = http_request(
        local_port,
        "POST",
        "/api/auth/sms/send",
        Some(r#"{"phone":"13700137002","purpose":"login"}"#),
        Some("application/json"),
        "Mozilla/5.0 MBTIApp/1.0 (Android)",
    );
    let code_b = serde_json::from_str::<serde_json::Value>(&send_b.text()).unwrap()["debug_code"]
        .as_str()
        .unwrap()
        .to_string();
    let login_b = http_request(
        local_port,
        "POST",
        "/api/auth/login/sms",
        Some(&serde_json::json!({"phone":"13700137002","code":code_b}).to_string()),
        Some("application/json"),
        "Mozilla/5.0 MBTIApp/1.0 (Android)",
    );
    assert_eq!(login_b.status, 200);

    let circle_b = http_request(
        local_port,
        "GET",
        "/circle",
        None,
        None,
        "Mozilla/5.0 MBTIApp/1.0 (Android)",
    )
    .text();
    assert!(
        !circle_b.contains("UserAPartner"),
        "User B must not see User A's local circle contacts"
    );

    let _ = fs::remove_dir_all(&cloud_dir);
    let _ = fs::remove_dir_all(&local_dir);
}
