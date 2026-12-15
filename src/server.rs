use crate::account_store::{
    AccountRepository, AccountSnapshot, AssessmentDraft, SqliteAccountRepository, StoredAssessment,
    TeamMember,
};
#[cfg(feature = "cloud-server")]
use crate::account_store::{
    CircleContact, GrowthCheckin, GrowthNote, GrowthPlan, LocalAccount, TeamWorkspace,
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
    mask_receipt_ref, CommercialConfig, EntitlementSnapshot, EntitlementStatus, FeatureGate,
    LocalEntitlementProvider, PlanTier, ServerMode, FREE_ACCOUNT_LIMIT, FREE_CIRCLE_LIMIT,
    SKU_PASS_30D,
};
#[cfg(feature = "cloud-server")]
use crate::entitlement::{normalize_pass_sku, plan_label, remaining_days_ceil};
use crate::export::{
    build_docx, build_pdf, build_share_card_svg, cached_export_in_dir, report_lines,
};
use crate::license::verify_license;
use crate::{app_ui, pwa, web_ui};
use serde::Serialize;
#[cfg(feature = "cloud-server")]
use std::collections::BTreeMap;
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

#[cfg(feature = "cloud-server")]
use crate::auth::{
    bind_additional_email, complete_bind_phone, delete_account_confirmed, handle_oauth_identity,
    login_with_password, login_with_sms, random_token, send_sms_verification_code, sha256_hex,
    sign_guest_cookie, start_email_auth, update_user_password, verify_guest_cookie, AuthOutcome,
    RateLimiter, SmsPurpose,
};
#[cfg(feature = "cloud-server")]
use crate::cloud_store::{new_cloud_id, CloudUser, SqliteCloudRepository, WebOwner};
#[cfg(feature = "cloud-server")]
use crate::payment::{
    create_order_for_user, process_sandbox_payment, verify_alipay_notify_and_settle,
    verify_apple_jws_and_grant, verify_wechat_v3_notify_and_settle,
};

#[cfg(feature = "client-sync")]
use crate::cloud_sync::{
    apply_cloud_auth_response, get_json as cloud_get_json, post_json as cloud_post_json,
    submit_apple_jws_to_cloud, sync_local_with_cloud, CloudAuthResponse,
};

static DATA_ROOT: OnceLock<RwLock<PathBuf>> = OnceLock::new();
static CLOUD_BASE_URL: OnceLock<RwLock<Option<String>>> = OnceLock::new();
static EMBEDDED_SERVER_PORT: Mutex<Option<u16>> = Mutex::new(None);
static ACTIVE_REQUESTS: AtomicUsize = AtomicUsize::new(0);
const MAX_HTTP_REQUEST_BYTES: usize = 4 * 1024 * 1024;
const MAX_CONCURRENT_REQUESTS: usize = 64;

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

    pub fn name_str(self) -> &'static str {
        match self {
            Self::Web => "web",
            Self::Android => "android",
            Self::Ios => "ios",
        }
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
    #[cfg(feature = "cloud-server")]
    pub cloud_store: Option<SqliteCloudRepository>,
    #[cfg(feature = "cloud-server")]
    pub rate_limiter: RateLimiter,
}

impl ServerContext {
    pub fn new(data_root: PathBuf, commercial: CommercialConfig) -> std::io::Result<Self> {
        #[cfg(feature = "cloud-server")]
        let cloud_store = if commercial.server_mode.is_public() {
            let cs = SqliteCloudRepository::new(data_root.join("cloud.sqlite3"));
            cs.initialize()
                .map_err(|e| std::io::Error::other(format!("init cloud db: {e}")))?;
            Some(cs)
        } else {
            None
        };

        Ok(Self {
            data_root,
            commercial,
            #[cfg(feature = "cloud-server")]
            cloud_store,
            #[cfg(feature = "cloud-server")]
            rate_limiter: RateLimiter::default(),
        })
    }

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
    run_server_with_options(None, None, None)
}

pub fn run_server_with_options(
    mode_override: Option<ServerMode>,
    addr_override: Option<String>,
    data_dir_override: Option<PathBuf>,
) -> std::io::Result<()> {
    let data_dir = data_dir_override.unwrap_or_else(|| {
        env::var("MBTI_DATA_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("data"))
    });
    let mut commercial = CommercialConfig::from_env();
    if let Some(m) = mode_override {
        commercial.server_mode = m;
    }
    set_data_root(data_dir.clone());
    set_cloud_base_url(commercial.cloud_base_url.clone());
    if !commercial.server_mode.is_public() {
        initialize_account_storage()?;
    } else {
        fs::create_dir_all(data_dir.join("reports"))?;
    }
    let ctx = Arc::new(ServerContext::new(data_dir, commercial.clone())?);

    let default_host = if commercial.server_mode.is_public() {
        "0.0.0.0"
    } else {
        "127.0.0.1"
    };
    let addr = addr_override
        .or_else(|| env::var("MBTI_ADDR").ok())
        .unwrap_or_else(|| {
            let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
            format!("{default_host}:{port}")
        });
    let listener = TcpListener::bind(&addr)?;
    let mode_label = if commercial.server_mode.is_public() {
        "public"
    } else {
        "local"
    };
    println!("MBTI ({mode_label}) running at http://{addr}");

    serve_listener(listener, ctx)
}

pub fn start_embedded_server(data_root: PathBuf) -> std::io::Result<u16> {
    start_embedded_server_with_cloud(data_root, None)
}

pub fn start_embedded_server_with_cloud(
    data_root: PathBuf,
    cloud_base_url: Option<String>,
) -> std::io::Result<u16> {
    set_data_root(data_root.clone());
    initialize_account_storage()?;
    let mut state = EMBEDDED_SERVER_PORT
        .lock()
        .map_err(|_| std::io::Error::other("embedded server state poisoned"))?;
    if let Some(port) = *state {
        return Ok(port);
    }

    let mut commercial = CommercialConfig::from_env();
    commercial.server_mode = ServerMode::Local;
    if let Some(url) = cloud_base_url
        .map(|s| s.trim_end_matches('/').to_string())
        .filter(|u| u.starts_with("http://") || u.starts_with("https://"))
    {
        commercial.cloud_base_url = Some(url);
    }
    set_cloud_base_url(commercial.cloud_base_url.clone());

    let ctx = Arc::new(ServerContext::new(data_root, commercial)?);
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
    set_cloud_base_url(commercial.cloud_base_url.clone());
    if !commercial.server_mode.is_public() {
        initialize_account_storage_in(&data_root)?;
    } else {
        fs::create_dir_all(data_root.join("reports"))?;
    }
    let ctx = Arc::new(ServerContext::new(data_root, commercial)?);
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

pub fn set_cloud_base_url(url: Option<String>) {
    let slot = CLOUD_BASE_URL.get_or_init(|| RwLock::new(None));
    if let Ok(mut current) = slot.write() {
        *current = url;
    }
}

pub fn current_cloud_base_url() -> Option<String> {
    CLOUD_BASE_URL
        .get_or_init(|| RwLock::new(None))
        .read()
        .ok()
        .and_then(|g| g.clone())
        .or_else(|| CommercialConfig::from_env().cloud_base_url)
}

pub fn account_repository() -> SqliteAccountRepository {
    SqliteAccountRepository::new(data_root().join("mbti-profiles.sqlite3"))
}

pub fn has_cloud_session_local() -> bool {
    account_repository()
        .load_auth_session()
        .ok()
        .flatten()
        .is_some()
}

pub fn clear_cloud_session_local() -> rusqlite::Result<()> {
    account_repository().clear_auth_session()
}

pub fn sync_cloud_local() -> Result<(), i32> {
    #[cfg(feature = "client-sync")]
    {
        let Some(base) = current_cloud_base_url() else {
            return Err(-1);
        };
        let repo = account_repository();
        sync_local_with_cloud(&repo, &base)
            .map(|_| ())
            .map_err(|_| -2)
    }
    #[cfg(not(feature = "client-sync"))]
    {
        Err(-1)
    }
}

pub fn submit_apple_tx_local(jws: &str) -> Result<(), i32> {
    #[cfg(feature = "client-sync")]
    {
        let Some(base) = current_cloud_base_url() else {
            return Err(-1);
        };
        let repo = account_repository();
        match submit_apple_jws_to_cloud(&repo, &base, jws) {
            Ok(_) => Ok(()),
            Err(e) if e.status == 401 => Err(-4),
            Err(e) if e.status == 409 || e.status == 403 || e.status == 400 => Err(-5),
            Err(_) => Err(-2),
        }
    }
    #[cfg(not(feature = "client-sync"))]
    {
        let _ = jws;
        Err(-1)
    }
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
                b"Server busy, please retry shortly",
                None,
                &[],
            );
            continue;
        }
        ACTIVE_REQUESTS.fetch_add(1, Ordering::AcqRel);
        let ctx = Arc::clone(&ctx);
        if thread::Builder::new()
            .name("mbti-http-worker".to_string())
            .spawn(move || {
                let _guard = RequestSlotGuard;
                let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
                let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
                let outcome = catch_unwind(AssertUnwindSafe(|| handle(&mut stream, &ctx)));
                if let Ok(Err(err)) = outcome {
                    if err.kind() != std::io::ErrorKind::WouldBlock
                        && err.kind() != std::io::ErrorKind::TimedOut
                    {
                        let _ = err;
                    }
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
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        if name.trim().eq_ignore_ascii_case(target_name) {
            return Some(value.trim());
        }
    }
    None
}

fn parse_cookies(head: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in head.lines().skip(1) {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        if !name.trim().eq_ignore_ascii_case("cookie") {
            continue;
        }
        for pair in value.split(';') {
            if let Some((k, v)) = pair.split_once('=') {
                map.insert(k.trim().to_string(), v.trim().to_string());
            }
        }
    }
    map
}

fn client_ip_from_head(head: &str) -> String {
    if let Some(xff) = header_value(head, "x-forwarded-for") {
        if let Some(first) = xff
            .split(',')
            .next()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return first.to_string();
        }
    }
    if let Some(real) = header_value(head, "x-real-ip") {
        if !real.is_empty() {
            return real.to_string();
        }
    }
    "127.0.0.1".to_string()
}

fn content_length(head: &[u8]) -> std::io::Result<usize> {
    let text = String::from_utf8_lossy(head);
    let len = header_value(&text, "content-length")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(0);
    if len > MAX_HTTP_REQUEST_BYTES {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "http request body exceeds size limit",
        ));
    }
    Ok(len)
}

pub fn read_http_request(reader: &mut impl Read) -> std::io::Result<Vec<u8>> {
    let mut buffer = Vec::with_capacity(4096);
    let mut chunk = [0u8; 4096];
    let header_end = loop {
        if let Some(pos) = buffer.windows(4).position(|part| part == b"\r\n\r\n") {
            break pos;
        }
        let read = reader.read(&mut chunk)?;
        if read == 0 {
            if buffer.is_empty() {
                return Ok(buffer);
            }
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "truncated http request headers",
            ));
        }
        if buffer.len() + read > MAX_HTTP_REQUEST_BYTES {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "http headers exceed size limit",
            ));
        }
        buffer.extend_from_slice(&chunk[..read]);
    };

    let expected_len = content_length(&buffer[..header_end])?;
    let total_needed = header_end + 4 + expected_len;
    while buffer.len() < total_needed {
        let read = reader.read(&mut chunk)?;
        if read == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "truncated http request body",
            ));
        }
        buffer.extend_from_slice(&chunk[..read]);
    }
    if buffer.len() > total_needed {
        buffer.truncate(total_needed);
    }
    Ok(buffer)
}

pub fn parse_form_fields(input: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for pair in input.split('&') {
        if pair.is_empty() {
            continue;
        }
        let mut parts = pair.splitn(2, '=');
        let key = percent_decode(parts.next().unwrap_or_default());
        let val = percent_decode(parts.next().unwrap_or_default());
        if !key.is_empty() {
            map.insert(key, val);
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
    let mut idx = 0usize;
    while idx < bytes.len() {
        match bytes[idx] {
            b'+' => {
                out.push(b' ');
                idx += 1;
            }
            b'%' if idx + 2 < bytes.len() => {
                if let (Some(hi), Some(lo)) = (hex_val(bytes[idx + 1]), hex_val(bytes[idx + 2])) {
                    out.push((hi << 4) | lo);
                    idx += 3;
                } else {
                    out.push(b'%');
                    idx += 1;
                }
            }
            byte => {
                out.push(byte);
                idx += 1;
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
    let candidate = raw.unwrap_or(fallback).trim();
    if candidate.is_empty()
        || !candidate.starts_with('/')
        || candidate.starts_with("//")
        || candidate.chars().any(|c| c.is_control())
    {
        fallback.to_string()
    } else {
        candidate.to_string()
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
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "团队成员".to_string());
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
    remaining_days: i64,
    preview_switch_enabled: bool,
    user_id: String,
    phone_masked: String,
    email: String,
    nickname: String,
    has_password: bool,
    cloud_linked: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    signed_token: Option<String>,
    transactions: Vec<EntitlementTransactionDto>,
}

struct RequestScope<'a> {
    ctx: &'a ServerContext,
    #[cfg(feature = "cloud-server")]
    public_user: Option<CloudUser>,
    #[cfg(feature = "cloud-server")]
    guest_id: Option<String>,
    pending_cookies: Vec<String>,
}

impl<'a> RequestScope<'a> {
    fn is_public_mode(&self) -> bool {
        self.ctx.commercial.server_mode.is_public()
    }

    #[cfg(feature = "cloud-server")]
    fn cloud_store(&self) -> Option<&SqliteCloudRepository> {
        self.ctx.cloud_store.as_ref()
    }

    #[cfg(feature = "cloud-server")]
    fn ensure_public_guest_id(&mut self) -> String {
        if let Some(ref gid) = self.guest_id {
            return gid.clone();
        }
        let gid = random_token("gst");
        let signed = sign_guest_cookie(&self.ctx.commercial.session_secret, &gid);
        self.pending_cookies.push(format!(
            "mbti_gid={signed}; Path=/; HttpOnly; SameSite=Lax; Max-Age=2592000"
        ));
        self.guest_id = Some(gid.clone());
        gid
    }

    fn snapshot(&self) -> Option<AccountSnapshot> {
        #[cfg(feature = "cloud-server")]
        if let Some(store) = self.cloud_store() {
            if let Some(ref u) = self.public_user {
                return store.user_snapshot(&u.id).ok();
            }
            return store.guest_snapshot(self.guest_id.as_deref()).ok();
        }
        let repo = self.ctx.repository();
        if let Ok(snap) = repo.snapshot() {
            return Some(snap);
        }
        let _ = initialize_account_storage_in(&self.ctx.data_root);
        repo.snapshot().ok()
    }

    fn entitlement(&self, now_unix: i64) -> EntitlementSnapshot {
        #[cfg(feature = "cloud-server")]
        if let Some(store) = self.cloud_store() {
            if let Some(ref u) = self.public_user {
                let st = store.get_entitlement(&u.id).unwrap_or(
                    crate::cloud_store::CloudEntitlementState {
                        user_id: u.id.clone(),
                        plan_code: "free".to_string(),
                        access_expires_at: None,
                        updated_at: 0,
                        version: 1,
                    },
                );
                let active_exp = st.access_expires_at.filter(|&exp| exp > now_unix);
                let remaining_days = active_exp
                    .map(|e| remaining_days_ceil(e, now_unix))
                    .unwrap_or(0);
                let (tier, status, plan_code, source) = if let Some(exp) = active_exp {
                    let plan = normalize_pass_sku(&st.plan_code);
                    (
                        PlanTier::Pro,
                        EntitlementStatus::Active,
                        plan.clone(),
                        format!(
                            "{}有效至 {}（剩余 {remaining_days} 天）",
                            plan_label(&plan),
                            crate::entitlement::format_unix_date(exp)
                        ),
                    )
                } else if st.access_expires_at.is_some() {
                    (
                        PlanTier::Free,
                        EntitlementStatus::Expired,
                        "free".to_string(),
                        "Pro 使用期已到期，历史记录完整保留，购买后可随时叠加延长".to_string(),
                    )
                } else if self.ctx.commercial.default_tier == PlanTier::Pro {
                    (
                        PlanTier::Pro,
                        EntitlementStatus::Active,
                        SKU_PASS_30D.to_string(),
                        "已默认开启完整 Pro 使用权".to_string(),
                    )
                } else {
                    (
                        PlanTier::Free,
                        EntitlementStatus::Free,
                        "free".to_string(),
                        "当前为免费体验版，开通 Pro 使用权后全端解锁".to_string(),
                    )
                };
                return EntitlementSnapshot {
                    tier,
                    status,
                    plan_code,
                    product_id: None,
                    source,
                    provider: if active_exp.is_some() {
                        "cloud-account"
                    } else {
                        "none"
                    }
                    .to_string(),
                    receipt_ref: Some(u.id.clone()),
                    purchased_at: if st.updated_at > 0 {
                        Some(st.updated_at)
                    } else {
                        None
                    },
                    expires_at: st.access_expires_at,
                    remaining_days,
                    is_preview_override: false,
                    preview_switch_enabled: false,
                    user_id: u.id.clone(),
                    phone_masked: u.phone_masked(),
                    email: u.email.clone().unwrap_or_default(),
                    nickname: u.nickname.clone(),
                    cloud_linked: true,
                    has_password: u.has_password(),
                };
            }
            let default_pro = self.ctx.commercial.default_tier == PlanTier::Pro;
            return EntitlementSnapshot {
                tier: if default_pro {
                    PlanTier::Pro
                } else {
                    PlanTier::Free
                },
                status: if default_pro {
                    EntitlementStatus::Active
                } else {
                    EntitlementStatus::Free
                },
                plan_code: if default_pro {
                    SKU_PASS_30D.to_string()
                } else {
                    "free".to_string()
                },
                product_id: None,
                source: if default_pro {
                    "已默认开启完整 Pro 使用权".to_string()
                } else {
                    "请先登录手机号账号以开通或同步 Pro 使用权".to_string()
                },
                provider: "none".to_string(),
                receipt_ref: None,
                purchased_at: None,
                expires_at: None,
                remaining_days: if default_pro { 30 } else { 0 },
                is_preview_override: false,
                preview_switch_enabled: false,
                user_id: String::new(),
                phone_masked: String::new(),
                email: String::new(),
                nickname: String::new(),
                cloud_linked: false,
                has_password: false,
            };
        }
        self.ctx.entitlement_provider().snapshot_at(now_unix)
    }

    fn recent_transactions(
        &self,
        limit: usize,
    ) -> Vec<crate::account_store::EntitlementTransaction> {
        #[cfg(feature = "cloud-server")]
        if let Some(store) = self.cloud_store() {
            if let Some(ref u) = self.public_user {
                return store
                    .list_ledger(&u.id, limit)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|l| crate::account_store::EntitlementTransaction {
                        id: l.id,
                        event_id: Some(l.event_id),
                        provider: "cloud".to_string(),
                        plan_code: SKU_PASS_30D.to_string(),
                        product_id: String::new(),
                        action: l.action,
                        receipt_ref: l.order_no.unwrap_or_default(),
                        purchased_at: l.created_at,
                        expires_at: l.expires_after,
                        note: l.note,
                        created_at: l.created_at,
                    })
                    .collect();
            }
            return Vec::new();
        }
        self.ctx.entitlement_provider().recent_transactions(limit)
    }

    fn load_report_answers(&self, report_id: &str) -> Option<HashMap<String, i32>> {
        if !valid_report_id(report_id) {
            return None;
        }
        #[cfg(feature = "cloud-server")]
        if let Some(store) = self.cloud_store() {
            if let Some(ref u) = self.public_user {
                if let Ok(Some(a)) =
                    store.find_assessment_for_owner(&WebOwner::User(&u.id), report_id)
                {
                    return Some(a.answers);
                }
            }
            if let Some(ref gid) = self.guest_id {
                if let Ok(Some(a)) =
                    store.find_assessment_for_owner(&WebOwner::Guest(gid), report_id)
                {
                    return Some(a.answers);
                }
            }
            if let Ok(Some(a)) = store.find_any_assessment_by_id(report_id) {
                return Some(a.answers);
            }
            return load_report_answers_from_dir(&self.ctx.report_dir(), report_id);
        }
        if let Ok(Some(stored)) = self.ctx.repository().find_assessment_by_id(report_id) {
            if !stored.answers.is_empty() {
                return Some(stored.answers);
            }
        }
        load_report_answers_from_dir(&self.ctx.report_dir(), report_id)
    }
}

fn check_csrf(method: &str, path: &str, head: &str) -> bool {
    if method != "POST" {
        return true;
    }
    if matches!(
        path,
        "/api/pay/alipay/notify"
            | "/api/pay/wechat/notify"
            | "/api/pay/sandbox/notify"
            | "/api/billing/webhook"
    ) {
        return true;
    }
    // Native Bearer clients don't rely on ambient cookies
    if header_value(head, "authorization")
        .map(|v| v.to_ascii_lowercase().starts_with("bearer "))
        .unwrap_or(false)
    {
        return true;
    }
    let host = header_value(head, "host")
        .unwrap_or_default()
        .to_ascii_lowercase();
    let origin_host = header_value(head, "origin").and_then(extract_url_host);
    let referer_host = header_value(head, "referer").and_then(extract_url_host);

    if let Some(ref oh) = origin_host {
        return !host.is_empty() && oh == &host;
    }
    if let Some(ref rh) = referer_host {
        return !host.is_empty() && rh == &host;
    }
    // Cookie-authenticated /api POST requires explicit same-origin Origin/Referer header
    let has_cookie = header_value(head, "cookie")
        .map(|c| !c.is_empty())
        .unwrap_or(false);
    !(has_cookie && path.starts_with("/api/"))
}

fn extract_url_host(url: &str) -> Option<String> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let host = rest.split('/').next()?.trim().to_ascii_lowercase();
    if host.is_empty() {
        None
    } else {
        Some(host)
    }
}

#[cfg(feature = "cloud-server")]
fn resolve_bearer_or_cookie_token(head: &str, cookies: &HashMap<String, String>) -> Option<String> {
    if let Some(auth) = header_value(head, "authorization") {
        if let Some(tok) = auth
            .strip_prefix("Bearer ")
            .or_else(|| auth.strip_prefix("bearer "))
        {
            let trimmed = tok.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    cookies
        .get("mbti_sid")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn handle(stream: &mut TcpStream, ctx: &ServerContext) -> std::io::Result<()> {
    let raw = read_http_request(stream)?;
    if raw.is_empty() {
        return Ok(());
    }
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

    if !check_csrf(method, path, &head) {
        return respond(
            stream,
            "403 Forbidden",
            "application/json; charset=utf-8",
            r#"{"ok":false,"code":"CSRF_CHECK_FAILED","error":"跨站来源请求被拒绝"}"#.as_bytes(),
            None,
            &[],
        );
    }

    let user_agent = header_value(&head, "user-agent").unwrap_or_default();
    let platform = detect_client_platform(user_agent);
    let app_request = platform.is_app();
    let cookies = parse_cookies(&head);
    let client_ip = client_ip_from_head(&head);
    let _ = (&cookies, &client_ip);
    let now = now_unix_secs();

    #[cfg(feature = "cloud-server")]
    let (public_user, guest_id) = if let Some(ref store) = ctx.cloud_store {
        let user = resolve_bearer_or_cookie_token(&head, &cookies).and_then(|tok| {
            store
                .lookup_session_user(&sha256_hex(tok.as_bytes()), now)
                .ok()
                .flatten()
        });
        let gid = cookies
            .get("mbti_gid")
            .and_then(|raw_c| verify_guest_cookie(&ctx.commercial.session_secret, raw_c));
        (user, gid)
    } else {
        (None, None)
    };

    let mut scope = RequestScope {
        ctx,
        #[cfg(feature = "cloud-server")]
        public_user,
        #[cfg(feature = "cloud-server")]
        guest_id,
        pending_cookies: Vec::new(),
    };

    let entitlement = scope.entitlement(now);
    let is_pro = entitlement.tier == PlanTier::Pro;

    match (method, path) {
        // ==================== Home & Auth Pages ====================
        ("GET", "/") => {
            let snapshot = scope.snapshot();
            let html = if app_request {
                app_ui::render_home_page(snapshot.as_ref(), &entitlement)
            } else {
                web_ui::render_home_page(snapshot.as_ref(), &entitlement)
            };
            respond_html(stream, &html, &scope.pending_cookies)
        }

        ("GET", "/auth") => {
            let next = query_params
                .get("next")
                .map(|s| safe_redirect_target(Some(s), "/accounts"))
                .unwrap_or_else(|| "/accounts".to_string());
            let ticket = query_params.get("ticket").map(String::as_str);
            let notice = query_params.get("notice").map(String::as_str);
            let error = query_params.get("error").map(String::as_str);
            let html = if app_request {
                app_ui::render_auth_page(
                    platform,
                    &entitlement,
                    ctx.commercial.auth_debug_code,
                    &next,
                    ticket,
                    notice,
                    error,
                )
            } else {
                web_ui::render_auth_page(
                    &entitlement,
                    ctx.commercial.auth_debug_code,
                    &next,
                    ticket,
                    notice,
                    error,
                )
            };
            respond_html(stream, &html, &scope.pending_cookies)
        }

        // ==================== Auth & Account API ====================
        ("POST", "/api/auth/sms/send") => {
            if scope.is_public_mode() {
                #[cfg(feature = "cloud-server")]
                {
                    let Some(store) = scope.cloud_store() else {
                        return respond_json_error(
                            stream,
                            "500 Internal Server Error",
                            "NO_STORE",
                            "云端数据库未初始化",
                        );
                    };
                    let fields = parse_json_or_form(&head, &body);
                    let use_session =
                        fields.get("use_session_phone").map(String::as_str) == Some("1");
                    let raw_phone = fields.get("phone").map(String::as_str).unwrap_or_default();
                    let phone = if raw_phone.trim().is_empty() && use_session {
                        let Some(ref u) = scope.public_user else {
                            return respond_json_error(
                                stream,
                                "401 Unauthorized",
                                "LOGIN_REQUIRED",
                                "请先登录账号",
                            );
                        };
                        u.phone_e164.as_str()
                    } else {
                        raw_phone
                    };
                    let purpose = fields
                        .get("purpose")
                        .and_then(|p| SmsPurpose::parse(p))
                        .unwrap_or(SmsPurpose::Login);
                    match send_sms_verification_code(
                        store,
                        &ctx.commercial,
                        &ctx.rate_limiter,
                        phone,
                        purpose,
                        &client_ip,
                        now,
                    ) {
                        Ok((_, debug_code)) => {
                            let payload = serde_json::json!({
                                "ok": true,
                                "retry_after_sec": 60,
                                "debug_code": debug_code,
                            });
                            return respond_json(stream, "200 OK", &payload, &[]);
                        }
                        Err(e) => return respond_json_error(stream, e.status, e.code, &e.message),
                    }
                }
            }
            #[cfg(feature = "client-sync")]
            if let Some(cloud_base) = ctx.commercial.cloud_base_url.as_deref() {
                let fields = parse_json_or_form(&head, &body);
                let bearer = ctx
                    .repository()
                    .load_auth_session()
                    .ok()
                    .flatten()
                    .map(|s| s.token);
                match cloud_post_json::<_, serde_json::Value>(
                    cloud_base,
                    "/api/auth/sms/send",
                    bearer.as_deref(),
                    &fields,
                ) {
                    Ok(v) => return respond_json(stream, "200 OK", &v, &[]),
                    Err(e) => {
                        return respond_json_error(
                            stream,
                            http_status_str(e.status),
                            &e.code,
                            &e.message,
                        )
                    }
                }
            }
            respond_json_error(
                stream,
                "400 Bad Request",
                "CLOUD_NOT_CONFIGURED",
                "当前为纯离线单机模式，未配置云端账号服务地址。",
            )
        }

        ("POST", "/api/auth/login/sms") | ("POST", "/api/auth/sms/login") => {
            let fields = parse_json_or_form(&head, &body);
            let phone = fields.get("phone").cloned().unwrap_or_default();
            let code = fields.get("code").cloned().unwrap_or_default();
            let _ = (&phone, &code);
            let merge_guest = fields.get("merge_guest").map(String::as_str) != Some("0");
            if scope.is_public_mode() {
                #[cfg(feature = "cloud-server")]
                {
                    let Some(store) = scope.cloud_store() else {
                        return respond_json_error(
                            stream,
                            "500 Internal Server Error",
                            "NO_STORE",
                            "云端数据库未初始化",
                        );
                    };
                    let guest_ref = if merge_guest {
                        scope.guest_id.as_deref()
                    } else {
                        None
                    };
                    match login_with_sms(
                        store,
                        &ctx.commercial,
                        &phone,
                        &code,
                        platform.name_str(),
                        fields.get("device_id").map(String::as_str).unwrap_or(""),
                        fields
                            .get("device_name")
                            .map(String::as_str)
                            .unwrap_or(platform.name_str()),
                        guest_ref,
                        now,
                    ) {
                        Ok(res) => {
                            let cookie = format!(
                                "mbti_sid={}; Path=/; HttpOnly; SameSite=Lax; Max-Age={}",
                                res.session_token,
                                30 * 86_400
                            );
                            return respond_json(stream, "200 OK", &res, &[cookie]);
                        }
                        Err(e) => return respond_json_error(stream, e.status, e.code, &e.message),
                    }
                }
            }
            #[cfg(feature = "client-sync")]
            if let Some(cloud_base) = ctx.commercial.cloud_base_url.as_deref() {
                let mut payload = fields.clone();
                payload.insert("platform".to_string(), platform.name_str().to_string());
                match cloud_post_json::<_, CloudAuthResponse>(
                    cloud_base,
                    "/api/auth/login/sms",
                    None,
                    &payload,
                ) {
                    Ok(res) => {
                        let repo = ctx.repository();
                        let _ = apply_cloud_auth_response(&repo, &res, merge_guest);
                        let _ = sync_local_with_cloud(&repo, cloud_base);
                        return respond_json(stream, "200 OK", &res, &[]);
                    }
                    Err(e) => {
                        return respond_json_error(
                            stream,
                            http_status_str(e.status),
                            &e.code,
                            &e.message,
                        )
                    }
                }
            }
            respond_json_error(
                stream,
                "400 Bad Request",
                "CLOUD_NOT_CONFIGURED",
                "当前未配置云端账号服务。",
            )
        }

        ("POST", "/api/auth/login/password") | ("POST", "/api/auth/password/login") => {
            let fields = parse_json_or_form(&head, &body);
            let identifier = fields.get("identifier").cloned().unwrap_or_default();
            let password = fields.get("password").cloned().unwrap_or_default();
            let _ = (&identifier, &password);
            let merge_guest = fields.get("merge_guest").map(String::as_str) != Some("0");
            if scope.is_public_mode() {
                #[cfg(feature = "cloud-server")]
                {
                    let Some(store) = scope.cloud_store() else {
                        return respond_json_error(
                            stream,
                            "500 Internal Server Error",
                            "NO_STORE",
                            "云端数据库未初始化",
                        );
                    };
                    let guest_ref = if merge_guest {
                        scope.guest_id.as_deref()
                    } else {
                        None
                    };
                    match login_with_password(
                        store,
                        &ctx.commercial,
                        &ctx.rate_limiter,
                        &identifier,
                        &password,
                        platform.name_str(),
                        fields.get("device_id").map(String::as_str).unwrap_or(""),
                        fields
                            .get("device_name")
                            .map(String::as_str)
                            .unwrap_or(platform.name_str()),
                        guest_ref,
                        now,
                    ) {
                        Ok(res) => {
                            let cookie = format!(
                                "mbti_sid={}; Path=/; HttpOnly; SameSite=Lax; Max-Age={}",
                                res.session_token,
                                30 * 86_400
                            );
                            return respond_json(stream, "200 OK", &res, &[cookie]);
                        }
                        Err(e) => return respond_json_error(stream, e.status, e.code, &e.message),
                    }
                }
            }
            #[cfg(feature = "client-sync")]
            if let Some(cloud_base) = ctx.commercial.cloud_base_url.as_deref() {
                let mut payload = fields.clone();
                payload.insert("platform".to_string(), platform.name_str().to_string());
                match cloud_post_json::<_, CloudAuthResponse>(
                    cloud_base,
                    "/api/auth/login/password",
                    None,
                    &payload,
                ) {
                    Ok(res) => {
                        let repo = ctx.repository();
                        let _ = apply_cloud_auth_response(&repo, &res, merge_guest);
                        let _ = sync_local_with_cloud(&repo, cloud_base);
                        return respond_json(stream, "200 OK", &res, &[]);
                    }
                    Err(e) => {
                        return respond_json_error(
                            stream,
                            http_status_str(e.status),
                            &e.code,
                            &e.message,
                        )
                    }
                }
            }
            respond_json_error(
                stream,
                "400 Bad Request",
                "CLOUD_NOT_CONFIGURED",
                "当前未配置云端账号服务。",
            )
        }

        ("POST", "/api/auth/email/start") => {
            let fields = parse_json_or_form(&head, &body);
            let email = fields.get("email").cloned().unwrap_or_default();
            let password = fields.get("password").cloned().unwrap_or_default();
            let _ = (&email, &password);
            let merge_guest = fields.get("merge_guest").map(String::as_str) != Some("0");
            if scope.is_public_mode() {
                #[cfg(feature = "cloud-server")]
                {
                    let Some(store) = scope.cloud_store() else {
                        return respond_json_error(
                            stream,
                            "500 Internal Server Error",
                            "NO_STORE",
                            "云端数据库未初始化",
                        );
                    };
                    let guest_ref = if merge_guest {
                        scope.guest_id.as_deref()
                    } else {
                        None
                    };
                    match start_email_auth(
                        store,
                        &ctx.commercial,
                        &email,
                        &password,
                        platform.name_str(),
                        fields.get("device_id").map(String::as_str).unwrap_or(""),
                        fields
                            .get("device_name")
                            .map(String::as_str)
                            .unwrap_or(platform.name_str()),
                        guest_ref,
                        now,
                    ) {
                        Ok(AuthOutcome::LoggedIn(res)) => {
                            let cookie = format!(
                                "mbti_sid={}; Path=/; HttpOnly; SameSite=Lax; Max-Age={}",
                                res.session_token,
                                30 * 86_400
                            );
                            return respond_json(stream, "200 OK", &res, &[cookie]);
                        }
                        Ok(AuthOutcome::NeedsPhoneBind(prompt)) => {
                            return respond_json(stream, "200 OK", &prompt, &[]);
                        }
                        Err(e) => return respond_json_error(stream, e.status, e.code, &e.message),
                    }
                }
            }
            #[cfg(feature = "client-sync")]
            if let Some(cloud_base) = ctx.commercial.cloud_base_url.as_deref() {
                let mut payload = fields.clone();
                payload.insert("platform".to_string(), platform.name_str().to_string());
                match cloud_post_json::<_, CloudAuthResponse>(
                    cloud_base,
                    "/api/auth/email/start",
                    None,
                    &payload,
                ) {
                    Ok(res) => {
                        let repo = ctx.repository();
                        let _ = apply_cloud_auth_response(&repo, &res, merge_guest);
                        if res.next_step == "logged_in" {
                            let _ = sync_local_with_cloud(&repo, cloud_base);
                        }
                        return respond_json(stream, "200 OK", &res, &[]);
                    }
                    Err(e) => {
                        return respond_json_error(
                            stream,
                            http_status_str(e.status),
                            &e.code,
                            &e.message,
                        )
                    }
                }
            }
            respond_json_error(
                stream,
                "400 Bad Request",
                "CLOUD_NOT_CONFIGURED",
                "当前未配置云端账号服务。",
            )
        }

        ("POST", "/api/auth/oauth/wechat") | ("POST", "/api/auth/oauth/apple") => {
            let provider_name = if path.ends_with("/apple") {
                "apple"
            } else {
                "wechat"
            };
            let fields = parse_json_or_form(&head, &body);
            let subject_id = fields.get("subject_id").cloned().unwrap_or_default();
            let open_id = fields.get("open_id").cloned().unwrap_or_default();
            let email = fields
                .get("email")
                .cloned()
                .filter(|s| !s.trim().is_empty());
            let nickname = fields.get("nickname").cloned().unwrap_or_default();
            let _ = (&provider_name, &subject_id, &open_id, &email, &nickname);
            let merge_guest = fields.get("merge_guest").map(String::as_str) != Some("0");
            if scope.is_public_mode() {
                #[cfg(feature = "cloud-server")]
                {
                    let Some(store) = scope.cloud_store() else {
                        return respond_json_error(
                            stream,
                            "500 Internal Server Error",
                            "NO_STORE",
                            "云端数据库未初始化",
                        );
                    };
                    let guest_ref = if merge_guest {
                        scope.guest_id.as_deref()
                    } else {
                        None
                    };
                    match handle_oauth_identity(
                        store,
                        &ctx.commercial,
                        provider_name,
                        &subject_id,
                        &open_id,
                        email,
                        &nickname,
                        platform.name_str(),
                        fields.get("device_id").map(String::as_str).unwrap_or(""),
                        fields
                            .get("device_name")
                            .map(String::as_str)
                            .unwrap_or(platform.name_str()),
                        guest_ref,
                        now,
                    ) {
                        Ok(AuthOutcome::LoggedIn(res)) => {
                            let cookie = format!(
                                "mbti_sid={}; Path=/; HttpOnly; SameSite=Lax; Max-Age={}",
                                res.session_token,
                                30 * 86_400
                            );
                            return respond_json(stream, "200 OK", &res, &[cookie]);
                        }
                        Ok(AuthOutcome::NeedsPhoneBind(prompt)) => {
                            return respond_json(stream, "200 OK", &prompt, &[]);
                        }
                        Err(e) => return respond_json_error(stream, e.status, e.code, &e.message),
                    }
                }
            }
            #[cfg(feature = "client-sync")]
            if let Some(cloud_base) = ctx.commercial.cloud_base_url.as_deref() {
                match cloud_post_json::<_, CloudAuthResponse>(cloud_base, path, None, &fields) {
                    Ok(res) => {
                        let repo = ctx.repository();
                        let _ = apply_cloud_auth_response(&repo, &res, merge_guest);
                        if res.next_step == "logged_in" {
                            let _ = sync_local_with_cloud(&repo, cloud_base);
                        }
                        return respond_json(stream, "200 OK", &res, &[]);
                    }
                    Err(e) => {
                        return respond_json_error(
                            stream,
                            http_status_str(e.status),
                            &e.code,
                            &e.message,
                        )
                    }
                }
            }
            respond_json_error(
                stream,
                "400 Bad Request",
                "CLOUD_NOT_CONFIGURED",
                "当前未配置云端账号服务。",
            )
        }

        ("POST", "/api/auth/bind-phone") => {
            let fields = parse_json_or_form(&head, &body);
            let ticket = fields.get("ticket").cloned().unwrap_or_default();
            let phone = fields.get("phone").cloned().unwrap_or_default();
            let code = fields.get("code").cloned().unwrap_or_default();
            let _ = (&ticket, &phone, &code);
            let merge_guest = fields.get("merge_guest").map(String::as_str) != Some("0");
            if scope.is_public_mode() {
                #[cfg(feature = "cloud-server")]
                {
                    let Some(store) = scope.cloud_store() else {
                        return respond_json_error(
                            stream,
                            "500 Internal Server Error",
                            "NO_STORE",
                            "云端数据库未初始化",
                        );
                    };
                    let guest_ref = if merge_guest {
                        scope.guest_id.as_deref()
                    } else {
                        None
                    };
                    match complete_bind_phone(
                        store,
                        &ctx.commercial,
                        &ticket,
                        &phone,
                        &code,
                        platform.name_str(),
                        fields.get("device_id").map(String::as_str).unwrap_or(""),
                        fields
                            .get("device_name")
                            .map(String::as_str)
                            .unwrap_or(platform.name_str()),
                        guest_ref,
                        now,
                    ) {
                        Ok(res) => {
                            let cookie = format!(
                                "mbti_sid={}; Path=/; HttpOnly; SameSite=Lax; Max-Age={}",
                                res.session_token,
                                30 * 86_400
                            );
                            return respond_json(stream, "200 OK", &res, &[cookie]);
                        }
                        Err(e) => return respond_json_error(stream, e.status, e.code, &e.message),
                    }
                }
            }
            #[cfg(feature = "client-sync")]
            if let Some(cloud_base) = ctx.commercial.cloud_base_url.as_deref() {
                match cloud_post_json::<_, CloudAuthResponse>(
                    cloud_base,
                    "/api/auth/bind-phone",
                    None,
                    &fields,
                ) {
                    Ok(res) => {
                        let repo = ctx.repository();
                        let _ = apply_cloud_auth_response(&repo, &res, merge_guest);
                        let _ = sync_local_with_cloud(&repo, cloud_base);
                        return respond_json(stream, "200 OK", &res, &[]);
                    }
                    Err(e) => {
                        return respond_json_error(
                            stream,
                            http_status_str(e.status),
                            &e.code,
                            &e.message,
                        )
                    }
                }
            }
            respond_json_error(
                stream,
                "400 Bad Request",
                "CLOUD_NOT_CONFIGURED",
                "当前未配置云端账号服务。",
            )
        }

        ("POST", "/api/auth/email/bind") | ("POST", "/api/auth/bind-email") => {
            let fields = parse_json_or_form(&head, &body);
            let email = fields.get("email").cloned().unwrap_or_default();
            let _ = &email;
            if scope.is_public_mode() {
                #[cfg(feature = "cloud-server")]
                {
                    let (Some(store), Some(user)) =
                        (scope.cloud_store(), scope.public_user.as_ref())
                    else {
                        return respond_json_error(
                            stream,
                            "401 Unauthorized",
                            "LOGIN_REQUIRED",
                            "请先登录后绑定附加邮箱。",
                        );
                    };
                    match bind_additional_email(store, user, &email, now) {
                        Ok(()) => {
                            return respond_json(
                                stream,
                                "200 OK",
                                &serde_json::json!({"ok": true}),
                                &[],
                            )
                        }
                        Err(e) => return respond_json_error(stream, e.status, e.code, &e.message),
                    }
                }
            }
            #[cfg(feature = "client-sync")]
            if let Some(cloud_base) = ctx.commercial.cloud_base_url.as_deref() {
                if let Some(sess) = ctx.repository().load_auth_session().ok().flatten() {
                    match cloud_post_json::<_, serde_json::Value>(
                        cloud_base,
                        "/api/auth/email/bind",
                        Some(&sess.token),
                        &fields,
                    ) {
                        Ok(v) => {
                            let _ = sync_local_with_cloud(&ctx.repository(), cloud_base);
                            return respond_json(stream, "200 OK", &v, &[]);
                        }
                        Err(e) => {
                            return respond_json_error(
                                stream,
                                http_status_str(e.status),
                                &e.code,
                                &e.message,
                            )
                        }
                    }
                }
            }
            respond_json_error(
                stream,
                "401 Unauthorized",
                "LOGIN_REQUIRED",
                "请先登录云端账号。",
            )
        }

        ("POST", "/api/auth/password/set") => {
            let fields = parse_json_or_form(&head, &body);
            let sms_code = fields.get("code").cloned().unwrap_or_default();
            let new_password = fields
                .get("password")
                .or_else(|| fields.get("new_password"))
                .cloned()
                .unwrap_or_default();
            let _ = (&sms_code, &new_password);
            if scope.is_public_mode() {
                #[cfg(feature = "cloud-server")]
                {
                    let (Some(store), Some(user)) =
                        (scope.cloud_store(), scope.public_user.as_ref())
                    else {
                        return respond_json_error(
                            stream,
                            "401 Unauthorized",
                            "LOGIN_REQUIRED",
                            "请先登录后设置密码。",
                        );
                    };
                    match update_user_password(
                        store,
                        &ctx.commercial,
                        user,
                        &sms_code,
                        &new_password,
                        now,
                    ) {
                        Ok(()) => {
                            return respond_json(
                                stream,
                                "200 OK",
                                &serde_json::json!({"ok": true}),
                                &[],
                            )
                        }
                        Err(e) => return respond_json_error(stream, e.status, e.code, &e.message),
                    }
                }
            }
            #[cfg(feature = "client-sync")]
            if let Some(cloud_base) = ctx.commercial.cloud_base_url.as_deref() {
                if let Some(sess) = ctx.repository().load_auth_session().ok().flatten() {
                    let mut payload = fields.clone();
                    if !payload.contains_key("password") {
                        if let Some(np) = fields.get("new_password") {
                            payload.insert("password".to_string(), np.clone());
                        }
                    }
                    match cloud_post_json::<_, serde_json::Value>(
                        cloud_base,
                        "/api/auth/password/set",
                        Some(&sess.token),
                        &payload,
                    ) {
                        Ok(v) => return respond_json(stream, "200 OK", &v, &[]),
                        Err(e) => {
                            return respond_json_error(
                                stream,
                                http_status_str(e.status),
                                &e.code,
                                &e.message,
                            )
                        }
                    }
                }
            }
            respond_json_error(
                stream,
                "401 Unauthorized",
                "LOGIN_REQUIRED",
                "请先登录云端账号。",
            )
        }

        ("POST", "/api/auth/logout") | ("POST", "/auth/logout") => {
            let want_redirect = path == "/auth/logout";
            let clear_cookie = "mbti_sid=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0".to_string();
            if scope.is_public_mode() {
                #[cfg(feature = "cloud-server")]
                if let (Some(store), Some(tok)) = (
                    scope.cloud_store(),
                    resolve_bearer_or_cookie_token(&head, &cookies),
                ) {
                    let _ = store.revoke_session_by_hash(&sha256_hex(tok.as_bytes()), now);
                }
            } else {
                #[cfg(feature = "client-sync")]
                if let (Some(cloud_base), Some(sess)) = (
                    ctx.commercial.cloud_base_url.as_deref(),
                    ctx.repository().load_auth_session().ok().flatten(),
                ) {
                    let _ = cloud_post_json::<_, serde_json::Value>(
                        cloud_base,
                        "/api/auth/logout",
                        Some(&sess.token),
                        &serde_json::json!({}),
                    );
                }
                let _ = ctx.repository().clear_auth_session();
            }
            if want_redirect {
                respond_redirect_with_cookies(
                    stream,
                    "/accounts?notice=logged_out",
                    &[clear_cookie],
                )
            } else {
                respond_json(
                    stream,
                    "200 OK",
                    &serde_json::json!({"ok": true}),
                    &[clear_cookie],
                )
            }
        }

        ("POST", "/api/auth/delete-account") => {
            let fields = parse_json_or_form(&head, &body);
            let sms_code = fields.get("code").cloned().unwrap_or_default();
            let confirm = fields.get("confirm_phrase").cloned().unwrap_or_default();
            let _ = (&sms_code, &confirm);
            let clear_cookie = "mbti_sid=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0".to_string();
            if scope.is_public_mode() {
                #[cfg(feature = "cloud-server")]
                {
                    let (Some(store), Some(user)) =
                        (scope.cloud_store(), scope.public_user.as_ref())
                    else {
                        return respond_json_error(
                            stream,
                            "401 Unauthorized",
                            "LOGIN_REQUIRED",
                            "请先登录后操作注销。",
                        );
                    };
                    match delete_account_confirmed(
                        store,
                        &ctx.commercial,
                        user,
                        &sms_code,
                        &confirm,
                        now,
                    ) {
                        Ok(()) => {
                            return respond_json(
                                stream,
                                "200 OK",
                                &serde_json::json!({"ok": true}),
                                &[clear_cookie],
                            );
                        }
                        Err(e) => return respond_json_error(stream, e.status, e.code, &e.message),
                    }
                }
            }
            #[cfg(feature = "client-sync")]
            if let Some(cloud_base) = ctx.commercial.cloud_base_url.as_deref() {
                if let Some(sess) = ctx.repository().load_auth_session().ok().flatten() {
                    match cloud_post_json::<_, serde_json::Value>(
                        cloud_base,
                        "/api/auth/delete-account",
                        Some(&sess.token),
                        &fields,
                    ) {
                        Ok(v) => {
                            let _ = ctx.repository().wipe_owner_namespace(&sess.user_id);
                            return respond_json(stream, "200 OK", &v, &[clear_cookie]);
                        }
                        Err(e) => {
                            return respond_json_error(
                                stream,
                                http_status_str(e.status),
                                &e.code,
                                &e.message,
                            )
                        }
                    }
                }
            }
            respond_json_error(
                stream,
                "401 Unauthorized",
                "LOGIN_REQUIRED",
                "请先登录云端账号。",
            )
        }

        // ==================== Cloud Sync Endpoints ====================
        ("POST", "/api/sync/push") => {
            #[cfg(feature = "cloud-server")]
            if let (Some(store), Some(user)) = (scope.cloud_store(), scope.public_user.as_ref()) {
                #[derive(serde::Deserialize)]
                struct PushReq {
                    items: Vec<crate::account_store::CloudSyncItem>,
                }
                let Ok(req) = serde_json::from_slice::<PushReq>(body_bytes) else {
                    return respond_json_error(
                        stream,
                        "400 Bad Request",
                        "INVALID_JSON",
                        "同步载荷无效",
                    );
                };
                match store.push_sync_batch(&user.id, &req.items, now) {
                    Ok(seq) => {
                        return respond_json(
                            stream,
                            "200 OK",
                            &serde_json::json!({"ok": true, "server_seq": seq}),
                            &[],
                        );
                    }
                    Err(e) => {
                        return respond_json_error(
                            stream,
                            "500 Internal Server Error",
                            "SYNC_FAIL",
                            &e.to_string(),
                        )
                    }
                }
            }
            respond_json_error(
                stream,
                "401 Unauthorized",
                "LOGIN_REQUIRED",
                "需要登录云端账号",
            )
        }

        ("GET", "/api/sync/pull") => {
            #[cfg(feature = "cloud-server")]
            if let (Some(store), Some(user)) = (scope.cloud_store(), scope.public_user.as_ref()) {
                let since_seq = query_params
                    .get("since_seq")
                    .and_then(|s| s.parse::<i64>().ok())
                    .unwrap_or(0);
                match store.pull_sync_since(&user.id, since_seq) {
                    Ok((items, seq)) => {
                        return respond_json(
                            stream,
                            "200 OK",
                            &serde_json::json!({"ok": true, "items": items, "server_seq": seq}),
                            &[],
                        );
                    }
                    Err(e) => {
                        return respond_json_error(
                            stream,
                            "500 Internal Server Error",
                            "SYNC_FAIL",
                            &e.to_string(),
                        )
                    }
                }
            }
            respond_json_error(
                stream,
                "401 Unauthorized",
                "LOGIN_REQUIRED",
                "需要登录云端账号",
            )
        }

        ("POST", "/api/sync/now") => {
            #[cfg(feature = "client-sync")]
            if let Some(cloud_base) = ctx.commercial.cloud_base_url.as_deref() {
                match sync_local_with_cloud(&ctx.repository(), cloud_base) {
                    Ok(summary) => return respond_json(stream, "200 OK", &summary, &[]),
                    Err(e) => {
                        return respond_json_error(
                            stream,
                            http_status_str(e.status),
                            &e.code,
                            &e.message,
                        )
                    }
                }
            }
            respond_json_error(
                stream,
                "400 Bad Request",
                "CLOUD_NOT_CONFIGURED",
                "当前为本地离线模式",
            )
        }

        // ==================== Assessment ====================
        ("GET", "/test") => {
            let continuous = query_params.get("continuous").map(String::as_str) == Some("1");
            let restart = query_params.get("restart").map(String::as_str) == Some("1");
            let snapshot = scope.snapshot();

            if continuous {
                if !is_pro {
                    let html = render_pro_gate_page(
                        app_request,
                        FeatureGate::DeepAssessment,
                        &entitlement,
                        "/test?continuous=1",
                    );
                    return respond_html(stream, &html, &scope.pending_cookies);
                }
                let target_count = snapshot
                    .as_ref()
                    .and_then(|value| value.best.as_ref())
                    .filter(|best| best.question_count >= CONTINUOUS_BASE_COUNT)
                    .map(|best| best.question_count + CONTINUOUS_BATCH_SIZE);
                if restart {
                    if let (Some(snap), Some(tc)) = (snapshot.as_ref(), target_count) {
                        clear_draft_in_scope(&mut scope, &snap.active.id, tc, now);
                    }
                }
                let page = if app_request {
                    app_ui::render_continuous_test_page(snapshot.as_ref())
                } else {
                    web_ui::render_continuous_test_page(snapshot.as_ref())
                };
                if let Some(html) = page {
                    respond_html(stream, &html, &scope.pending_cookies)
                } else {
                    respond_redirect_with_cookies(stream, "/", &scope.pending_cookies)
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
                    return respond_html(stream, &html, &scope.pending_cookies);
                }
                if restart {
                    if let Some(snap) = snapshot.as_ref() {
                        clear_draft_in_scope(&mut scope, &snap.active.id, question_count, now);
                    }
                }
                let html = if app_request {
                    app_ui::render_test_page(question_count, snapshot.as_ref())
                } else {
                    web_ui::render_test_page(question_count, snapshot.as_ref())
                };
                respond_html(stream, &html, &scope.pending_cookies)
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
                    stream,
                    "402 Payment Required",
                    "text/plain; charset=utf-8",
                    b"Pro entitlement required for deep assessment drafts",
                    None,
                    &[],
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
            let active_id = ensure_active_profile_in_scope(&mut scope, now);
            let saved = save_draft_in_scope(
                &mut scope,
                &AssessmentDraft {
                    account_id: active_id,
                    question_count,
                    step,
                    answers,
                    updated_at: now,
                    revision: 1,
                },
                now,
            );
            match saved {
                Ok(()) => respond(
                    stream,
                    "204 No Content",
                    "text/plain; charset=utf-8",
                    b"",
                    None,
                    &scope.pending_cookies,
                ),
                Err(error) => respond(
                    stream,
                    "500 Internal Server Error",
                    "text/plain; charset=utf-8",
                    format!("save draft: {error}").as_bytes(),
                    None,
                    &scope.pending_cookies,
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
                    stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                    &[],
                );
            }
            let mut answers = if continuous {
                scope
                    .snapshot()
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
                    stream,
                    "400 Bad Request",
                    "text/plain; charset=utf-8",
                    b"No assessment answers submitted",
                    None,
                    &[],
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
                    stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                    &[],
                );
            }
            let result = score(&answers);
            let report_id = create_report_id(&answers, &result.kind);
            let account_id = ensure_active_profile_in_scope(&mut scope, now);
            let saved = save_report_answers_in(ctx, &report_id, &answers).and_then(|_| {
                record_assessment_in_scope(
                    &mut scope,
                    &StoredAssessment {
                        report_id: report_id.clone(),
                        account_id: account_id.clone(),
                        kind: result.kind.clone(),
                        confidence: result.confidence,
                        question_count: answers.len(),
                        answers: answers.clone(),
                        completed_at: now,
                        revision: 1,
                        sync_state: "pending".to_string(),
                    },
                    now,
                )
                .map_err(|error| std::io::Error::other(format!("save profile result: {error}")))
            });
            match saved {
                Ok(()) => respond_redirect_with_cookies(
                    stream,
                    &format!("/report/{report_id}"),
                    &scope.pending_cookies,
                ),
                Err(err) => respond(
                    stream,
                    "500 Internal Server Error",
                    "text/plain; charset=utf-8",
                    format!("failed to save report: {err}").as_bytes(),
                    None,
                    &scope.pending_cookies,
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
                    stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                    &[],
                );
            }
            let report_id = path
                .trim_start_matches("/report/")
                .strip_suffix("/card.svg")
                .unwrap_or_default();
            if let Some(answers) = scope.load_report_answers(report_id) {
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
                    stream,
                    "200 OK",
                    "image/svg+xml; charset=utf-8",
                    svg.as_bytes(),
                    disposition.as_deref(),
                    &[],
                )
            } else {
                respond(
                    stream,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    b"Report not found",
                    None,
                    &[],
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
                    stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                    &[],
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
            if let Some(answers) = scope.load_report_answers(report_id) {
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
                        stream,
                        "200 OK",
                        content_type,
                        &bytes,
                        Some(&format!(
                            "attachment; filename=\"mbti-{}-{report_id}.{extension}\"",
                            result.kind
                        )),
                        &[],
                    );
                }
            }
            respond(
                stream,
                "404 Not Found",
                "text/plain; charset=utf-8",
                b"Report export not found",
                None,
                &[],
            )
        }

        ("GET", path) if path.starts_with("/report/") => {
            let report_id = path.trim_start_matches("/report/").trim_end_matches('/');
            if let Some(answers) = scope.load_report_answers(report_id) {
                let result = score(&answers);
                let html = if app_request {
                    app_ui::render_report_page(&answers, &result, Some(report_id), &entitlement)
                } else {
                    web_ui::render_report_page(&answers, &result, Some(report_id), &entitlement)
                };
                respond_html(stream, &html, &[])
            } else {
                respond(
                    stream,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    b"Report not found",
                    None,
                    &[],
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
                    stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                    &[],
                );
            }
            let answers = parse_answers(&body);
            let result = score(&answers);
            let bytes = build_docx(&report_lines(&result));
            respond(
                stream,
                "200 OK",
                "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
                &bytes,
                Some(&format!(
                    "attachment; filename=\"mbti-{}.docx\"",
                    result.kind
                )),
                &[],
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
                    stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                    &[],
                );
            }
            let answers = parse_answers(&body);
            let result = score(&answers);
            let bytes = build_pdf(&report_lines(&result));
            respond(
                stream,
                "200 OK",
                "application/pdf",
                &bytes,
                Some(&format!(
                    "attachment; filename=\"mbti-{}.pdf\"",
                    result.kind
                )),
                &[],
            )
        }

        // ==================== History & Accounts & Backup ====================
        ("GET", "/history") => {
            let snapshot = scope.snapshot();
            let html = if app_request {
                app_ui::render_history_page(snapshot.as_ref(), &entitlement)
            } else {
                web_ui::render_history_page(snapshot.as_ref(), &entitlement)
            };
            respond_html(stream, &html, &[])
        }

        ("GET", "/accounts") => {
            if let Some(snapshot) = scope.snapshot() {
                let notice = query_params.get("notice").map(String::as_str);
                let error = query_params.get("error").map(String::as_str);
                let html = if app_request {
                    app_ui::render_accounts_page(&snapshot, &entitlement, notice, error)
                } else {
                    web_ui::render_accounts_page(&snapshot, &entitlement, notice, error)
                };
                respond_html(stream, &html, &[])
            } else {
                respond(
                    stream,
                    "500 Internal Server Error",
                    "text/plain; charset=utf-8",
                    b"Profile database unavailable",
                    None,
                    &[],
                )
            }
        }

        ("POST", "/accounts/create") => {
            if !is_pro {
                let count = scope.snapshot().map(|s| s.accounts.len()).unwrap_or(0);
                if count >= FREE_ACCOUNT_LIMIT {
                    return respond_redirect_with_cookies(
                        stream,
                        "/accounts?notice=pro_limit",
                        &scope.pending_cookies,
                    );
                }
            }
            let fields = parse_form_fields(&body);
            let name = fields
                .get("display_name")
                .map(String::as_str)
                .unwrap_or_default();
            match create_profile_in_scope(&mut scope, name, now) {
                Ok(()) => respond_redirect_with_cookies(stream, "/", &scope.pending_cookies),
                Err(err) => respond(
                    stream,
                    "500 Internal Server Error",
                    "text/plain; charset=utf-8",
                    format!("create account: {err}").as_bytes(),
                    None,
                    &[],
                ),
            }
        }

        ("POST", "/accounts/switch") => {
            let fields = parse_form_fields(&body);
            let id = fields
                .get("account_id")
                .map(String::as_str)
                .unwrap_or_default();
            match switch_profile_in_scope(&mut scope, id, now) {
                Ok(()) => respond_redirect_with_cookies(stream, "/", &scope.pending_cookies),
                Err(_) => respond(
                    stream,
                    "400 Bad Request",
                    "text/plain; charset=utf-8",
                    b"Unknown account",
                    None,
                    &[],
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
            match rename_profile_in_scope(&mut scope, id, name, now) {
                Ok(()) => respond_redirect_with_cookies(
                    stream,
                    "/accounts?notice=renamed",
                    &scope.pending_cookies,
                ),
                Err(_) => respond(
                    stream,
                    "400 Bad Request",
                    "text/plain; charset=utf-8",
                    b"Unable to rename account",
                    None,
                    &[],
                ),
            }
        }

        ("POST", "/accounts/delete") => {
            let fields = parse_form_fields(&body);
            let id = fields
                .get("account_id")
                .map(String::as_str)
                .unwrap_or_default();
            match delete_profile_in_scope(&mut scope, id, now) {
                Ok(()) => respond_redirect_with_cookies(
                    stream,
                    "/accounts?notice=deleted",
                    &scope.pending_cookies,
                ),
                Err(_) => respond(
                    stream,
                    "400 Bad Request",
                    "text/plain; charset=utf-8",
                    b"Cannot delete the last remaining account or unknown account",
                    None,
                    &[],
                ),
            }
        }

        ("GET", "/accounts/backup.json") => match export_backup_in_scope(&scope) {
            Ok(json) => respond(
                stream,
                "200 OK",
                "application/json; charset=utf-8",
                json.as_bytes(),
                Some("attachment; filename=\"mbti-local-backup.json\""),
                &[],
            ),
            Err(error) => respond(
                stream,
                "500 Internal Server Error",
                "text/plain; charset=utf-8",
                format!("backup failed: {error}").as_bytes(),
                None,
                &[],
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
            match import_backup_in_scope(&mut scope, &raw_json, now) {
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
                            stream,
                            "200 OK",
                            "application/json; charset=utf-8",
                            resp.as_bytes(),
                            None,
                            &scope.pending_cookies,
                        )
                    } else {
                        respond_redirect_with_cookies(
                            stream,
                            "/accounts?notice=restored",
                            &scope.pending_cookies,
                        )
                    }
                }
                Err(error) => {
                    if trimmed.starts_with('{') {
                        respond(
                            stream,
                            "400 Bad Request",
                            "text/plain; charset=utf-8",
                            error.as_bytes(),
                            None,
                            &[],
                        )
                    } else {
                        respond_redirect_with_cookies(
                            stream,
                            "/accounts?error=invalid_backup",
                            &scope.pending_cookies,
                        )
                    }
                }
            }
        }

        // ==================== Public Content Routes ====================
        ("GET", "/types") => {
            let html = if app_request {
                app_ui::render_types_page()
            } else {
                web_ui::render_types_page(&entitlement)
            };
            respond_html(stream, &html, &[])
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
                respond_html(stream, &html, &[])
            } else {
                respond(
                    stream,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    b"Personality page not found",
                    None,
                    &[],
                )
            }
        }

        ("GET", "/careers") => {
            let snapshot = scope.snapshot();
            let cat = query_params.get("category").map(String::as_str);
            let kind = query_params.get("kind").map(String::as_str);
            let q = query_params.get("q").map(String::as_str);
            let html = if app_request {
                app_ui::render_careers_page(cat, kind, q, snapshot.as_ref(), &entitlement)
            } else {
                web_ui::render_careers_page(cat, kind, q, snapshot.as_ref(), &entitlement)
            };
            respond_html(stream, &html, &[])
        }

        ("GET", path) if path.starts_with("/careers/") => {
            let slug = path.trim_start_matches("/careers/").trim_end_matches('/');
            if let Some(entry) = career_by_slug(slug) {
                let snapshot = scope.snapshot();
                let html = if app_request {
                    app_ui::render_career_detail_page(entry, snapshot.as_ref(), &entitlement)
                } else {
                    web_ui::render_career_detail_page(entry, snapshot.as_ref(), &entitlement)
                };
                respond_html(stream, &html, &[])
            } else {
                respond(
                    stream,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    b"Career not found",
                    None,
                    &[],
                )
            }
        }

        ("GET", "/compatibility") => {
            let snapshot = scope.snapshot();
            let html = if app_request {
                app_ui::render_compatibility_landing(snapshot.as_ref())
            } else {
                web_ui::render_compatibility_landing(snapshot.as_ref(), &entitlement)
            };
            respond_html(stream, &html, &[])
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
                respond_html(stream, &html, &[])
            } else {
                respond(
                    stream,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    b"Personality pairing not found",
                    None,
                    &[],
                )
            }
        }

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
            respond_html(stream, &html, &[])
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
                respond_html(stream, &html, &[])
            } else {
                respond(
                    stream,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    b"Compare types not found",
                    None,
                    &[],
                )
            }
        }

        // ==================== Relationship Circle & Team & Journal ====================
        ("GET", "/circle") => {
            let snapshot = scope.snapshot();
            let notice = query_params.get("notice").map(String::as_str);
            let html = if app_request {
                app_ui::render_circle_page(snapshot.as_ref(), &entitlement, notice)
            } else {
                web_ui::render_circle_page(snapshot.as_ref(), &entitlement, notice)
            };
            respond_html(stream, &html, &[])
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
                    stream,
                    "400 Bad Request",
                    "text/plain; charset=utf-8",
                    b"Invalid MBTI type",
                    None,
                    &[],
                );
            }
            if !is_pro {
                let current_count = scope
                    .snapshot()
                    .map(|s| s.circle_contacts.len())
                    .unwrap_or(0);
                if current_count >= FREE_CIRCLE_LIMIT {
                    return respond_redirect_with_cookies(
                        stream,
                        "/circle?notice=pro_limit",
                        &scope.pending_cookies,
                    );
                }
            }
            let active_id = ensure_active_profile_in_scope(&mut scope, now);
            match add_circle_in_scope(
                &mut scope,
                &active_id,
                name,
                relation_role,
                &kind,
                note,
                now,
            ) {
                Ok(()) => respond_redirect_with_cookies(
                    stream,
                    "/circle?notice=added",
                    &scope.pending_cookies,
                ),
                Err(_) => respond(
                    stream,
                    "400 Bad Request",
                    "text/plain; charset=utf-8",
                    b"Unable to add contact",
                    None,
                    &[],
                ),
            }
        }

        ("POST", "/circle/delete") => {
            let fields = parse_form_fields(&body);
            let contact_id = fields
                .get("contact_id")
                .map(String::as_str)
                .unwrap_or_default();
            delete_circle_in_scope(&mut scope, contact_id, now);
            respond_redirect_with_cookies(stream, "/circle", &scope.pending_cookies)
        }

        ("GET", "/team") => {
            let snapshot = scope.snapshot();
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
            respond_html(stream, &html, &[])
        }

        ("POST", "/team/analyze") => {
            let snapshot = scope.snapshot();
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
            respond_html(stream, &html, &[])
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
                    stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                    &[],
                );
            }
            let fields = parse_form_fields(&body);
            let name = fields
                .get("team_name")
                .map(String::as_str)
                .unwrap_or("未命名团队");
            let members = parse_team_members_from_fields(&fields);
            if members.len() < 2 {
                return respond_redirect_with_cookies(
                    stream,
                    "/team?error=need_two",
                    &scope.pending_cookies,
                );
            }
            let active_id = ensure_active_profile_in_scope(&mut scope, now);
            match save_team_in_scope(&mut scope, &active_id, name, &members, now) {
                Ok(team_id) => respond_redirect_with_cookies(
                    stream,
                    &format!("/team?id={team_id}"),
                    &scope.pending_cookies,
                ),
                Err(_) => respond(
                    stream,
                    "400 Bad Request",
                    "text/plain; charset=utf-8",
                    b"Failed to save team",
                    None,
                    &[],
                ),
            }
        }

        ("POST", "/team/delete") => {
            let fields = parse_form_fields(&body);
            let team_id = fields
                .get("team_id")
                .map(String::as_str)
                .unwrap_or_default();
            delete_team_in_scope(&mut scope, team_id, now);
            respond_redirect_with_cookies(stream, "/team", &scope.pending_cookies)
        }

        ("GET", "/journal") => {
            let snapshot = scope.snapshot();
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
            respond_html(stream, &html, &[])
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
                    stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                    &[],
                );
            }
            let fields = parse_form_fields(&body);
            let kind = fields
                .get("kind")
                .map(|s| s.trim().to_ascii_uppercase())
                .filter(|s| valid_kind(s))
                .unwrap_or_else(|| "INTP".to_string());
            let active_id = ensure_active_profile_in_scope(&mut scope, now);
            start_growth_in_scope(&mut scope, &active_id, &kind, now);
            respond_redirect_with_cookies(
                stream,
                &format!("/journal?kind={kind}&notice=started"),
                &scope.pending_cookies,
            )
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
                    stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                    &[],
                );
            }
            let fields = parse_form_fields(&body);
            let kind = fields
                .get("kind")
                .map(|s| s.trim().to_ascii_uppercase())
                .filter(|s| valid_kind(s))
                .unwrap_or_else(|| "INTP".to_string());
            let active_id = ensure_active_profile_in_scope(&mut scope, now);
            reset_growth_in_scope(&mut scope, &active_id, &kind, now);
            respond_redirect_with_cookies(
                stream,
                &format!("/journal?kind={kind}&notice=reset"),
                &scope.pending_cookies,
            )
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
                    stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                    &[],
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
                return respond_redirect_with_cookies(
                    stream,
                    &format!("/journal?kind={kind}"),
                    &scope.pending_cookies,
                );
            };
            let active_id = ensure_active_profile_in_scope(&mut scope, now);
            if completed {
                let completed_ids: std::collections::HashSet<String> = scope
                    .snapshot()
                    .map(|snap| {
                        snap.growth_checkins
                            .iter()
                            .filter(|c| c.kind == kind && c.completed)
                            .map(|c| c.task_id.clone())
                            .collect()
                    })
                    .unwrap_or_default();
                if growth_task_lock_reason(&kind, task_id, &completed_ids).is_some() {
                    return respond_redirect_with_cookies(
                        stream,
                        &format!("/journal?kind={kind}&notice=locked"),
                        &scope.pending_cookies,
                    );
                }
                if proof_note.chars().count() < MIN_CHECKIN_PROOF_CHARS {
                    return respond_redirect_with_cookies(
                        stream,
                        &format!("/journal?kind={kind}&notice=need_proof"),
                        &scope.pending_cookies,
                    );
                }
                checkin_growth_in_scope(
                    &mut scope, &active_id, &kind, task_id, true, proof_note, feeling, now,
                );
                if sync_note {
                    let energy = match feeling {
                        "great" => "high",
                        "retry" => "drained",
                        _ => "steady",
                    };
                    add_note_in_scope(
                        &mut scope,
                        &active_id,
                        "growth",
                        energy,
                        &format!("成长打卡：{}", task.title),
                        proof_note,
                        now,
                    );
                }
                respond_redirect_with_cookies(
                    stream,
                    &format!("/journal?kind={kind}&notice=checked"),
                    &scope.pending_cookies,
                )
            } else {
                checkin_growth_in_scope(&mut scope, &active_id, &kind, task_id, false, "", "", now);
                respond_redirect_with_cookies(
                    stream,
                    &format!("/journal?kind={kind}&notice=unchecked"),
                    &scope.pending_cookies,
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
                    stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                    &[],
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
            let active_id = ensure_active_profile_in_scope(&mut scope, now);
            add_note_in_scope(
                &mut scope,
                &active_id,
                category,
                energy_level,
                title,
                note_body,
                now,
            );
            respond_redirect_with_cookies(stream, "/journal", &scope.pending_cookies)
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
                    stream,
                    "402 Payment Required",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                    &[],
                );
            }
            let fields = parse_form_fields(&body);
            let note_id = fields
                .get("note_id")
                .map(String::as_str)
                .unwrap_or_default();
            delete_note_in_scope(&mut scope, note_id, now);
            respond_redirect_with_cookies(stream, "/journal", &scope.pending_cookies)
        }

        // ==================== Services, Theory, Pro, Privacy, Terms ====================
        ("GET", "/services") => {
            let snapshot = scope.snapshot();
            let html = if app_request {
                app_ui::render_services_page(None, snapshot.as_ref(), &entitlement)
            } else {
                web_ui::render_services_page(None, snapshot.as_ref(), &entitlement)
            };
            respond_html(stream, &html, &[])
        }

        ("GET", path) if path.starts_with("/services/") => {
            let topic = path.trim_start_matches("/services/").trim_end_matches('/');
            if valid_service_topic(topic) {
                let snapshot = scope.snapshot();
                let html = if app_request {
                    app_ui::render_services_page(Some(topic), snapshot.as_ref(), &entitlement)
                } else {
                    web_ui::render_services_page(Some(topic), snapshot.as_ref(), &entitlement)
                };
                respond_html(stream, &html, &[])
            } else {
                respond(
                    stream,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    b"Consulting service not found",
                    None,
                    &[],
                )
            }
        }

        ("GET", "/theory") => {
            let html = if app_request {
                app_ui::render_theory_page()
            } else {
                web_ui::render_theory_page(&entitlement)
            };
            respond_html(stream, &html, &[])
        }

        ("GET", "/pro") | ("GET", "/pass") => {
            let notice = query_params.get("notice").map(String::as_str);
            let error = query_params.get("error").map(String::as_str);
            let next = query_params
                .get("next")
                .map(|s| safe_redirect_target(Some(s), "/pro"));
            let gate = query_params.get("gate").map(String::as_str);
            let txs = scope.recent_transactions(8);
            let html = if app_request {
                app_ui::render_pro_page(
                    platform,
                    &entitlement,
                    &ctx.commercial,
                    &txs,
                    notice,
                    error,
                    next.as_deref(),
                    gate,
                )
            } else {
                web_ui::render_pro_page(
                    &entitlement,
                    &ctx.commercial,
                    &txs,
                    notice,
                    error,
                    next.as_deref(),
                    gate,
                )
            };
            respond_html(stream, &html, &[])
        }

        ("POST", "/pro/mode") => {
            if !ctx.commercial.preview_switch_enabled {
                return respond(
                    stream,
                    "403 Forbidden",
                    "text/plain; charset=utf-8",
                    b"Preview switch is disabled in commercial mode",
                    None,
                    &[],
                );
            }
            let fields = parse_form_fields(&body);
            let tier_raw = fields.get("tier").map(String::as_str).unwrap_or("pro");
            let redirect_to = safe_redirect_target(fields.get("next").map(String::as_str), "/pro");
            let provider = ctx.entitlement_provider();
            if tier_raw == "reset" {
                let _ = provider.clear_preview_tier();
            } else if let Some(tier) = PlanTier::parse(tier_raw) {
                let _ = provider.set_preview_tier(tier);
            }
            respond_redirect_with_cookies(stream, &redirect_to, &[])
        }

        ("POST", "/pro/activate") | ("POST", "/api/license/redeem") => {
            let is_api = path == "/api/license/redeem";
            if platform == ClientPlatform::Ios {
                return respond(
                    stream,
                    "403 Forbidden",
                    "text/plain; charset=utf-8",
                    b"License redemption is disabled on iOS; use App Store in-app purchase",
                    None,
                    &[],
                );
            }
            let fields = parse_json_or_form(&head, &body);
            let license_key = fields
                .get("license_key")
                .map(String::as_str)
                .unwrap_or_default();
            let next_target = safe_redirect_target(fields.get("next").map(String::as_str), "/pro");

            #[cfg(feature = "client-sync")]
            if !scope.is_public_mode() {
                if let (Some(cloud_base), Some(sess)) = (
                    ctx.commercial.cloud_base_url.as_deref(),
                    ctx.repository().load_auth_session().ok().flatten(),
                ) {
                    match cloud_post_json::<_, serde_json::Value>(
                        cloud_base,
                        "/api/license/redeem",
                        Some(&sess.token),
                        &serde_json::json!({ "license_key": license_key }),
                    ) {
                        Ok(val) => {
                            let _ = sync_local_with_cloud(&ctx.repository(), cloud_base);
                            if is_api {
                                return respond_json(stream, "200 OK", &val, &[]);
                            }
                            return respond_redirect_with_cookies(
                                stream,
                                "/pro?notice=activated",
                                &[],
                            );
                        }
                        Err(e) => {
                            if is_api {
                                return respond_json_error(
                                    stream,
                                    http_status_str(e.status),
                                    &e.code,
                                    &e.message,
                                );
                            }
                            return respond_redirect_with_cookies(
                                stream,
                                "/pro?error=invalid_key",
                                &[],
                            );
                        }
                    }
                }
            }

            let pubkey = ctx
                .commercial
                .license_pubkey_hex
                .as_deref()
                .unwrap_or_default();
            match verify_license(pubkey, license_key, now) {
                Ok(payload) => {
                    #[cfg(feature = "cloud-server")]
                    if let Some(store) = scope.cloud_store() {
                        let Some(ref user) = scope.public_user else {
                            if is_api {
                                return respond_json_error(
                                    stream,
                                    "401 Unauthorized",
                                    "LOGIN_REQUIRED",
                                    "请先登录手机号账号后再兑换权益码。",
                                );
                            }
                            return respond_redirect_with_cookies(stream, "/auth?next=/pro", &[]);
                        };
                        let event_id = format!("license:{}", payload.order_id);
                        match store.apply_duration_grant(
                            &user.id,
                            &payload.sku_code,
                            &event_id,
                            None,
                            payload.grant_days,
                            "license_redeem",
                            &format!("兑换码激活 Pro（+{} 天）", payload.grant_days),
                            now,
                        ) {
                            Ok((applied, st)) => {
                                if is_api {
                                    return respond_json(
                                        stream,
                                        "200 OK",
                                        &serde_json::json!({
                                            "ok": true,
                                            "applied": applied,
                                            "access_expires_at": st.access_expires_at
                                        }),
                                        &[],
                                    );
                                }
                                let dest = if next_target == "/pro" {
                                    "/pro?notice=activated".to_string()
                                } else {
                                    next_target
                                };
                                return respond_redirect_with_cookies(stream, &dest, &[]);
                            }
                            Err(err) => {
                                return respond_json_error(
                                    stream,
                                    "500 Internal Server Error",
                                    "REDEEM_FAIL",
                                    &err.to_string(),
                                );
                            }
                        }
                    }
                    let provider = ctx.entitlement_provider();
                    let event_id = format!("license:{}", payload.order_id);
                    match provider.stack_duration_grant(
                        "license-key",
                        &payload.sku_code,
                        &payload.order_id,
                        payload.grant_days,
                        Some(&event_id),
                        &format!("兑换码激活 Pro（+{} 天）", payload.grant_days),
                        now,
                    ) {
                        Ok(applied) => {
                            if is_api {
                                return respond_json(
                                    stream,
                                    "200 OK",
                                    &serde_json::json!({"ok": true, "applied": applied}),
                                    &[],
                                );
                            }
                            let dest = if next_target == "/pro" {
                                "/pro?notice=activated".to_string()
                            } else {
                                next_target
                            };
                            respond_redirect_with_cookies(stream, &dest, &[])
                        }
                        Err(err) => respond(
                            stream,
                            "500 Internal Server Error",
                            "text/plain; charset=utf-8",
                            format!("activate license: {err}").as_bytes(),
                            None,
                            &[],
                        ),
                    }
                }
                Err(err) => {
                    if is_api {
                        respond_json_error(
                            stream,
                            "400 Bad Request",
                            err.query_code(),
                            err.message(),
                        )
                    } else {
                        respond_redirect_with_cookies(
                            stream,
                            &format!("/pro?error={}", err.query_code()),
                            &[],
                        )
                    }
                }
            }
        }

        ("POST", "/pro/restore") => {
            #[cfg(feature = "client-sync")]
            if !scope.is_public_mode() {
                if let Some(cloud_base) = ctx.commercial.cloud_base_url.as_deref() {
                    let _ = sync_local_with_cloud(&ctx.repository(), cloud_base);
                }
            }
            let refreshed = scope.entitlement(now);
            let notice = match refreshed.status {
                EntitlementStatus::Active | EntitlementStatus::Preview => "restored_active",
                EntitlementStatus::Expired => "restored_expired",
                EntitlementStatus::Revoked => "restored_revoked",
                EntitlementStatus::Free => "restored_free",
            };
            respond_redirect_with_cookies(stream, &format!("/pro?notice={notice}"), &[])
        }

        // ==================== Payment Orders & Notify ====================
        ("POST", "/api/pay/orders") => {
            if platform == ClientPlatform::Ios {
                return respond_json_error(
                    stream,
                    "403 Forbidden",
                    "IOS_USE_IAP",
                    "iOS 请使用 App Store 非续期购买。",
                );
            }
            let fields = parse_json_or_form(&head, &body);
            let sku_code = fields
                .get("sku_code")
                .map(String::as_str)
                .unwrap_or(SKU_PASS_30D);
            let quantity = fields
                .get("quantity")
                .and_then(|s| s.parse::<i64>().ok())
                .unwrap_or(1);
            let channel = fields
                .get("channel")
                .map(String::as_str)
                .unwrap_or("wechat_native");

            if scope.is_public_mode() {
                #[cfg(feature = "cloud-server")]
                {
                    let Some(store) = scope.cloud_store() else {
                        return respond_json_error(
                            stream,
                            "500 Internal Server Error",
                            "NO_STORE",
                            "数据库未初始化",
                        );
                    };
                    let Some(ref user) = scope.public_user else {
                        return respond_json_error(
                            stream,
                            "401 Unauthorized",
                            "LOGIN_REQUIRED",
                            "请先登录手机号账号后再下单购买。",
                        );
                    };
                    if !ctx
                        .rate_limiter
                        .check_and_record("pay_order", &user.id, 15, 60, now)
                    {
                        return respond_json_error(
                            stream,
                            "429 Too Many Requests",
                            "RATE_LIMIT",
                            "下单过于频繁，请稍后再试。",
                        );
                    }
                    match create_order_for_user(
                        store,
                        &ctx.commercial,
                        user,
                        sku_code,
                        quantity,
                        channel,
                        &client_ip,
                        now,
                    ) {
                        Ok(res) => return respond_json(stream, "200 OK", &res, &[]),
                        Err(e) => return respond_json_error(stream, e.status, e.code, &e.message),
                    }
                }
            }
            #[cfg(feature = "client-sync")]
            if let Some(cloud_base) = ctx.commercial.cloud_base_url.as_deref() {
                if let Some(sess) = ctx.repository().load_auth_session().ok().flatten() {
                    match cloud_post_json::<_, serde_json::Value>(
                        cloud_base,
                        "/api/pay/orders",
                        Some(&sess.token),
                        &serde_json::json!({ "sku_code": sku_code, "quantity": quantity, "channel": channel }),
                    ) {
                        Ok(v) => return respond_json(stream, "200 OK", &v, &[]),
                        Err(e) => {
                            return respond_json_error(
                                stream,
                                http_status_str(e.status),
                                &e.code,
                                &e.message,
                            )
                        }
                    }
                }
                return respond_json_error(
                    stream,
                    "401 Unauthorized",
                    "LOGIN_REQUIRED",
                    "请先登录手机号账号后再购买。",
                );
            }
            respond_json_error(
                stream,
                "400 Bad Request",
                "CLOUD_NOT_CONFIGURED",
                "当前为本地离线模式，请连接云端服务后购买。",
            )
        }

        ("GET", path) if path.starts_with("/api/pay/orders/") => {
            let order_no = path
                .trim_start_matches("/api/pay/orders/")
                .trim_end_matches('/');
            if scope.is_public_mode() {
                #[cfg(feature = "cloud-server")]
                {
                    let (Some(store), Some(user)) =
                        (scope.cloud_store(), scope.public_user.as_ref())
                    else {
                        return respond_json_error(
                            stream,
                            "401 Unauthorized",
                            "LOGIN_REQUIRED",
                            "请先登录",
                        );
                    };
                    match store.get_payment_order(order_no) {
                        Ok(Some(ord)) if ord.user_id == user.id => {
                            let ent = crate::auth::build_entitlement_dto(
                                store,
                                &ctx.commercial,
                                user,
                                now,
                            )
                            .ok();
                            return respond_json(
                                stream,
                                "200 OK",
                                &serde_json::json!({
                                    "order": ord,
                                    "entitlement": ent
                                }),
                                &[],
                            );
                        }
                        Ok(_) => {
                            return respond_json_error(
                                stream,
                                "404 Not Found",
                                "ORDER_NOT_FOUND",
                                "订单不存在",
                            )
                        }
                        Err(e) => {
                            return respond_json_error(
                                stream,
                                "500 Internal Server Error",
                                "DB_ERR",
                                &e.to_string(),
                            )
                        }
                    }
                }
            }
            #[cfg(feature = "client-sync")]
            if let Some(cloud_base) = ctx.commercial.cloud_base_url.as_deref() {
                if let Some(sess) = ctx.repository().load_auth_session().ok().flatten() {
                    match cloud_get_json::<serde_json::Value>(
                        cloud_base,
                        &format!("/api/pay/orders/{order_no}"),
                        Some(&sess.token),
                    ) {
                        Ok(val) => {
                            if val
                                .get("order")
                                .and_then(|o| o.get("status"))
                                .and_then(|s| s.as_str())
                                == Some("paid")
                            {
                                let _ = sync_local_with_cloud(&ctx.repository(), cloud_base);
                            }
                            return respond_json(stream, "200 OK", &val, &[]);
                        }
                        Err(e) => {
                            return respond_json_error(
                                stream,
                                http_status_str(e.status),
                                &e.code,
                                &e.message,
                            )
                        }
                    }
                }
            }
            respond_json_error(stream, "404 Not Found", "ORDER_NOT_FOUND", "订单不存在")
        }

        ("POST", "/api/pay/alipay/notify") => {
            #[cfg(feature = "cloud-server")]
            if let Some(store) = scope.cloud_store() {
                let fields_map = parse_form_fields(&body);
                let sorted: BTreeMap<String, String> = fields_map.into_iter().collect();
                match verify_alipay_notify_and_settle(store, &ctx.commercial, &sorted, now) {
                    Ok(txt) => {
                        return respond(
                            stream,
                            "200 OK",
                            "text/plain; charset=utf-8",
                            txt.as_bytes(),
                            None,
                            &[],
                        )
                    }
                    Err(e) => {
                        return respond(
                            stream,
                            e.status,
                            "text/plain; charset=utf-8",
                            e.message.as_bytes(),
                            None,
                            &[],
                        )
                    }
                }
            }
            respond(
                stream,
                "404 Not Found",
                "text/plain; charset=utf-8",
                b"Not public server",
                None,
                &[],
            )
        }

        ("POST", "/api/pay/wechat/notify") => {
            #[cfg(feature = "cloud-server")]
            if let Some(store) = scope.cloud_store() {
                let ts = header_value(&head, "wechatpay-timestamp").unwrap_or_default();
                let nonce = header_value(&head, "wechatpay-nonce").unwrap_or_default();
                let sig = header_value(&head, "wechatpay-signature").unwrap_or_default();
                match verify_wechat_v3_notify_and_settle(
                    store,
                    &ctx.commercial,
                    ts,
                    nonce,
                    sig,
                    &body,
                    now,
                ) {
                    Ok(()) => {
                        return respond_json(
                            stream,
                            "200 OK",
                            &serde_json::json!({"code": "SUCCESS", "message": "成功"}),
                            &[],
                        );
                    }
                    Err(e) => {
                        return respond_json(
                            stream,
                            e.status,
                            &serde_json::json!({"code": e.code, "message": e.message}),
                            &[],
                        );
                    }
                }
            }
            respond_json_error(stream, "404 Not Found", "NOT_PUBLIC", "Not public server")
        }

        ("POST", "/api/pay/apple/verify") => {
            #[cfg(feature = "cloud-server")]
            if let Some(store) = scope.cloud_store() {
                let Some(ref user) = scope.public_user else {
                    return respond_json_error(
                        stream,
                        "401 Unauthorized",
                        "LOGIN_REQUIRED",
                        "请先登录后完成 App Store 订单入账。",
                    );
                };
                let fields = parse_json_or_form(&head, &body);
                let jws = fields
                    .get("signed_transaction_jws")
                    .map(String::as_str)
                    .unwrap_or_default();
                match verify_apple_jws_and_grant(store, &ctx.commercial, user, jws, now) {
                    Ok((applied, ent)) => {
                        return respond_json(
                            stream,
                            "200 OK",
                            &serde_json::json!({"ok": true, "applied": applied, "entitlement": ent}),
                            &[],
                        );
                    }
                    Err(e) => return respond_json_error(stream, e.status, e.code, &e.message),
                }
            }
            respond_json_error(stream, "404 Not Found", "NOT_PUBLIC", "Not public server")
        }

        ("POST", "/api/pay/sandbox/notify") | ("POST", "/api/pay/sandbox/complete") => {
            #[cfg(feature = "cloud-server")]
            if let Some(store) = scope.cloud_store() {
                if !ctx.commercial.pay_sandbox {
                    return respond_json_error(
                        stream,
                        "404 Not Found",
                        "SANDBOX_DISABLED",
                        "Not enabled",
                    );
                }
                let fields = parse_json_or_form(&head, &body);
                let order_no = fields
                    .get("order_no")
                    .map(String::as_str)
                    .unwrap_or_default();
                let action = fields.get("action").map(String::as_str).unwrap_or("paid");
                match process_sandbox_payment(store, &ctx.commercial, order_no, action, now) {
                    Ok(()) => {
                        return respond_json(
                            stream,
                            "200 OK",
                            &serde_json::json!({"ok": true, "action": action}),
                            &[],
                        )
                    }
                    Err(e) => return respond_json_error(stream, e.status, e.code, &e.message),
                }
            }
            respond_json_error(stream, "404 Not Found", "NOT_PUBLIC", "Not enabled")
        }

        ("GET", "/api/entitlement") => {
            let signed_token: Option<String>;
            #[cfg(not(feature = "cloud-server"))]
            {
                signed_token = None;
            }
            #[cfg(feature = "cloud-server")]
            {
                let mut tok = None;
                if let (Some(store), Some(user)) = (scope.cloud_store(), scope.public_user.as_ref())
                {
                    if let Ok(dto) =
                        crate::auth::build_entitlement_dto(store, &ctx.commercial, user, now)
                    {
                        tok = dto.signed_token;
                    }
                }
                signed_token = tok;
            }
            let txs = scope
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
                remaining_days: entitlement.remaining_days,
                preview_switch_enabled: entitlement.preview_switch_enabled,
                user_id: entitlement.user_id.clone(),
                phone_masked: entitlement.phone_masked.clone(),
                email: entitlement.email.clone(),
                nickname: entitlement.nickname.clone(),
                has_password: entitlement.has_password,
                cloud_linked: entitlement.cloud_linked,
                signed_token,
                transactions: txs,
            };
            respond_json(stream, "200 OK", &resp, &[])
        }

        ("POST", "/api/billing/webhook") => {
            let Some(secret) = ctx.commercial.webhook_secret.as_deref() else {
                return respond(
                    stream,
                    "503 Service Unavailable",
                    "application/json; charset=utf-8",
                    br#"{"ok":false,"error":"billing webhook secret not configured"}"#,
                    None,
                    &[],
                );
            };
            let sig = header_value(&head, "x-mbti-signature").unwrap_or_default();
            if let Err(err) = verify_webhook_signature(secret, sig, body_bytes, now) {
                let payload = serde_json::json!({ "ok": false, "error": err });
                return respond(
                    stream,
                    "401 Unauthorized",
                    "application/json; charset=utf-8",
                    payload.to_string().as_bytes(),
                    None,
                    &[],
                );
            }
            let event: BillingWebhookEvent = match serde_json::from_slice(body_bytes) {
                Ok(v) => v,
                Err(err) => {
                    let payload =
                        serde_json::json!({ "ok": false, "error": format!("invalid json: {err}") });
                    return respond(
                        stream,
                        "400 Bad Request",
                        "application/json; charset=utf-8",
                        payload.to_string().as_bytes(),
                        None,
                        &[],
                    );
                }
            };
            let provider = ctx.entitlement_provider();
            match process_webhook_event(&provider, &ctx.commercial, &event, now) {
                Ok(outcome) => respond_json(stream, "200 OK", &outcome, &[]),
                Err(err) => respond_json_error(stream, "400 Bad Request", "WEBHOOK_ERROR", &err),
            }
        }

        ("GET", "/privacy") => {
            let html = if app_request {
                app_ui::render_privacy_page(ctx.commercial.support_email.as_deref())
            } else {
                web_ui::render_privacy_page(&entitlement, ctx.commercial.support_email.as_deref())
            };
            respond_html(stream, &html, &[])
        }

        ("GET", "/terms") => {
            let html = if app_request {
                app_ui::render_terms_page(ctx.commercial.support_email.as_deref())
            } else {
                web_ui::render_terms_page(&entitlement, ctx.commercial.support_email.as_deref())
            };
            respond_html(stream, &html, &[])
        }

        // ==================== SEO / PWA / Assets / Health ====================
        ("GET", "/manifest.webmanifest") => respond(
            stream,
            "200 OK",
            "application/manifest+json; charset=utf-8",
            pwa::manifest_json().as_bytes(),
            None,
            &[],
        ),
        ("GET", "/sw.js") => respond(
            stream,
            "200 OK",
            "application/javascript; charset=utf-8",
            pwa::service_worker_js().as_bytes(),
            None,
            &[],
        ),
        ("GET", "/robots.txt") => {
            let txt = pwa::robots_txt(ctx.commercial.public_base_url.as_deref());
            respond(
                stream,
                "200 OK",
                "text/plain; charset=utf-8",
                txt.as_bytes(),
                None,
                &[],
            )
        }
        ("GET", "/sitemap.xml") => {
            let xml = pwa::sitemap_xml(ctx.commercial.public_base_url.as_deref());
            respond(
                stream,
                "200 OK",
                "application/xml; charset=utf-8",
                xml.as_bytes(),
                None,
                &[],
            )
        }
        ("GET", "/assets/app.css") => respond(
            stream,
            "200 OK",
            "text/css; charset=utf-8",
            web_ui::CSS.as_bytes(),
            None,
            &[],
        ),
        ("GET", "/assets/app-native.css") => respond(
            stream,
            "200 OK",
            "text/css; charset=utf-8",
            app_ui::CSS.as_bytes(),
            None,
            &[],
        ),
        ("GET", "/assets/personality-atlas.png") => {
            respond(stream, "200 OK", "image/png", PERSONALITY_ATLAS, None, &[])
        }
        ("GET", path) if path.starts_with("/assets/personality-avatars/") => {
            let kind = path
                .trim_start_matches("/assets/personality-avatars/")
                .strip_suffix(".webp")
                .unwrap_or_default();
            if let Some(bytes) = personality_avatar_asset(kind) {
                respond(stream, "200 OK", "image/webp", bytes, None, &[])
            } else {
                respond(
                    stream,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    b"Personality avatar not found",
                    None,
                    &[],
                )
            }
        }
        ("GET", "/assets/mbti-icon.svg") => respond(
            stream,
            "200 OK",
            "image/svg+xml; charset=utf-8",
            MBTI_ICON_SVG.as_bytes(),
            None,
            &[],
        ),
        ("GET", "/assets/mbti-logo.svg") => respond(
            stream,
            "200 OK",
            "image/svg+xml; charset=utf-8",
            MBTI_LOGO_SVG.as_bytes(),
            None,
            &[],
        ),
        ("GET", "/health") | ("GET", "/healthz") => respond(
            stream,
            "200 OK",
            "text/plain; charset=utf-8",
            b"ok",
            None,
            &[],
        ),

        _ => respond(
            stream,
            "404 Not Found",
            "text/plain; charset=utf-8",
            b"Not found",
            None,
            &[],
        ),
    }
}

// ==================== Scope Helpers (Local SQLite vs Public Multi-Tenant) ====================

fn parse_json_or_form(head: &str, body: &str) -> HashMap<String, String> {
    let ct = header_value(head, "content-type")
        .unwrap_or_default()
        .to_ascii_lowercase();
    let trimmed = body.trim();
    if ct.contains("application/json") || trimmed.starts_with('{') {
        if let Ok(serde_json::Value::Object(map)) =
            serde_json::from_str::<serde_json::Value>(trimmed)
        {
            let mut out = HashMap::new();
            for (k, v) in map {
                match v {
                    serde_json::Value::String(s) => {
                        out.insert(k, s);
                    }
                    serde_json::Value::Number(n) => {
                        out.insert(k, n.to_string());
                    }
                    serde_json::Value::Bool(b) => {
                        out.insert(k, if b { "1".into() } else { "0".into() });
                    }
                    _ => {}
                }
            }
            return out;
        }
    }
    parse_form_fields(body)
}

fn ensure_active_profile_in_scope(scope: &mut RequestScope<'_>, now: i64) -> String {
    let _ = now;
    #[cfg(feature = "cloud-server")]
    if scope.cloud_store().is_some() {
        let snap = scope.snapshot();
        if let Some(s) = snap {
            if let Some(u) = scope.public_user.clone() {
                if s.active.id == "guest-default" {
                    let pid = new_cloud_id("local");
                    let acc = LocalAccount {
                        id: pid.clone(),
                        display_name: "我的档案".to_string(),
                        created_at: now,
                        updated_at: now,
                        revision: 1,
                    };
                    if let Some(store) = scope.cloud_store() {
                        let _ = store.save_domain_item(
                            &WebOwner::User(&u.id),
                            "profile",
                            &pid,
                            &serde_json::to_string(&acc).unwrap_or_default(),
                            now,
                        );
                        let _ = store.save_domain_item(
                            &WebOwner::User(&u.id),
                            "active_profile",
                            "active",
                            &serde_json::to_string(&pid).unwrap_or_default(),
                            now,
                        );
                    }
                    return pid;
                }
                return s.active.id;
            }
            let gid = scope.ensure_public_guest_id();
            if s.active.id == "guest-default" {
                let pid = new_cloud_id("local");
                let acc = LocalAccount {
                    id: pid.clone(),
                    display_name: "我的档案".to_string(),
                    created_at: now,
                    updated_at: now,
                    revision: 1,
                };
                if let Some(store) = scope.cloud_store() {
                    let _ = store.save_domain_item(
                        &WebOwner::Guest(&gid),
                        "profile",
                        &pid,
                        &serde_json::to_string(&acc).unwrap_or_default(),
                        now,
                    );
                    let _ = store.save_domain_item(
                        &WebOwner::Guest(&gid),
                        "active_profile",
                        "active",
                        &serde_json::to_string(&pid).unwrap_or_default(),
                        now,
                    );
                }
                return pid;
            }
            return s.active.id;
        }
    }
    scope
        .ctx
        .repository()
        .active_account_id()
        .unwrap_or_else(|_| "local-default".to_string())
}

fn clear_draft_in_scope(
    scope: &mut RequestScope<'_>,
    account_id: &str,
    question_count: usize,
    now: i64,
) {
    #[cfg(feature = "cloud-server")]
    if scope.cloud_store().is_some() {
        let id = format!("{account_id}:{question_count}");
        if let Some(u) = scope.public_user.clone() {
            if let Some(store) = scope.cloud_store() {
                let _ = store.delete_domain_item(&WebOwner::User(&u.id), "draft", &id, now);
            }
        } else if let Some(gid) = scope.guest_id.clone() {
            if let Some(store) = scope.cloud_store() {
                let _ = store.delete_domain_item(&WebOwner::Guest(&gid), "draft", &id, now);
            }
        }
        return;
    }
    let _ = now;
    let _ = scope
        .ctx
        .repository()
        .clear_draft(account_id, question_count);
}

fn save_draft_in_scope(
    scope: &mut RequestScope<'_>,
    draft: &AssessmentDraft,
    now: i64,
) -> rusqlite::Result<()> {
    #[cfg(feature = "cloud-server")]
    if scope.cloud_store().is_some() {
        let json = serde_json::to_string(draft).unwrap_or_default();
        let eid = format!("{}:{}", draft.account_id, draft.question_count);
        if let Some(u) = scope.public_user.clone() {
            if let Some(store) = scope.cloud_store() {
                return store.save_domain_item(&WebOwner::User(&u.id), "draft", &eid, &json, now);
            }
        } else {
            let gid = scope.ensure_public_guest_id();
            if let Some(store) = scope.cloud_store() {
                return store.save_domain_item(&WebOwner::Guest(&gid), "draft", &eid, &json, now);
            }
        }
    }
    let _ = now;
    scope.ctx.repository().save_draft(draft)
}

fn record_assessment_in_scope(
    scope: &mut RequestScope<'_>,
    assessment: &StoredAssessment,
    now: i64,
) -> rusqlite::Result<()> {
    #[cfg(feature = "cloud-server")]
    if scope.cloud_store().is_some() {
        let json = serde_json::to_string(assessment).unwrap_or_default();
        let draft_id = format!("{}:{}", assessment.account_id, assessment.question_count);
        if let Some(u) = scope.public_user.clone() {
            if let Some(store) = scope.cloud_store() {
                store.save_domain_item(
                    &WebOwner::User(&u.id),
                    "assessment",
                    &assessment.report_id,
                    &json,
                    now,
                )?;
                let _ = store.delete_domain_item(&WebOwner::User(&u.id), "draft", &draft_id, now);
                return Ok(());
            }
        } else {
            let gid = scope.ensure_public_guest_id();
            if let Some(store) = scope.cloud_store() {
                store.save_domain_item(
                    &WebOwner::Guest(&gid),
                    "assessment",
                    &assessment.report_id,
                    &json,
                    now,
                )?;
                let _ = store.delete_domain_item(&WebOwner::Guest(&gid), "draft", &draft_id, now);
                return Ok(());
            }
        }
    }
    let _ = now;
    let repo = scope.ctx.repository();
    repo.record_assessment(assessment)?;
    repo.clear_draft(&assessment.account_id, assessment.question_count)
}

fn create_profile_in_scope(
    scope: &mut RequestScope<'_>,
    name: &str,
    now: i64,
) -> rusqlite::Result<()> {
    #[cfg(feature = "cloud-server")]
    if scope.cloud_store().is_some() {
        let pid = new_cloud_id("local");
        let acc = LocalAccount {
            id: pid.clone(),
            display_name: if name.trim().is_empty() {
                "未命名档案".into()
            } else {
                name.trim().chars().take(24).collect()
            },
            created_at: now,
            updated_at: now,
            revision: 1,
        };
        let json = serde_json::to_string(&acc).unwrap_or_default();
        let active_json = serde_json::to_string(&pid).unwrap_or_default();
        if let Some(u) = scope.public_user.clone() {
            if let Some(store) = scope.cloud_store() {
                store.save_domain_item(&WebOwner::User(&u.id), "profile", &pid, &json, now)?;
                store.save_domain_item(
                    &WebOwner::User(&u.id),
                    "active_profile",
                    "active",
                    &active_json,
                    now,
                )?;
                return Ok(());
            }
        } else {
            let gid = scope.ensure_public_guest_id();
            if let Some(store) = scope.cloud_store() {
                store.save_domain_item(&WebOwner::Guest(&gid), "profile", &pid, &json, now)?;
                store.save_domain_item(
                    &WebOwner::Guest(&gid),
                    "active_profile",
                    "active",
                    &active_json,
                    now,
                )?;
                return Ok(());
            }
        }
    }
    let _ = now;
    scope.ctx.repository().create_account(name).map(|_| ())
}

fn switch_profile_in_scope(
    scope: &mut RequestScope<'_>,
    id: &str,
    now: i64,
) -> rusqlite::Result<()> {
    #[cfg(feature = "cloud-server")]
    if scope.cloud_store().is_some() {
        let exists = scope
            .snapshot()
            .map(|s| s.accounts.iter().any(|a| a.id == id))
            .unwrap_or(false);
        if !exists {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        let active_json = serde_json::to_string(id).unwrap_or_default();
        if let Some(u) = scope.public_user.clone() {
            if let Some(store) = scope.cloud_store() {
                return store.save_domain_item(
                    &WebOwner::User(&u.id),
                    "active_profile",
                    "active",
                    &active_json,
                    now,
                );
            }
        } else {
            let gid = scope.ensure_public_guest_id();
            if let Some(store) = scope.cloud_store() {
                return store.save_domain_item(
                    &WebOwner::Guest(&gid),
                    "active_profile",
                    "active",
                    &active_json,
                    now,
                );
            }
        }
    }
    let _ = now;
    scope.ctx.repository().switch_account(id)
}

fn rename_profile_in_scope(
    scope: &mut RequestScope<'_>,
    id: &str,
    name: &str,
    now: i64,
) -> rusqlite::Result<()> {
    #[cfg(feature = "cloud-server")]
    if scope.cloud_store().is_some() {
        let Some(mut acc) = scope
            .snapshot()
            .and_then(|s| s.accounts.into_iter().find(|a| a.id == id))
        else {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        };
        acc.display_name = if name.trim().is_empty() {
            "未命名档案".into()
        } else {
            name.trim().chars().take(24).collect()
        };
        acc.updated_at = now;
        acc.revision += 1;
        let json = serde_json::to_string(&acc).unwrap_or_default();
        if let Some(u) = scope.public_user.clone() {
            if let Some(store) = scope.cloud_store() {
                return store.save_domain_item(
                    &WebOwner::User(&u.id),
                    "profile",
                    &acc.id,
                    &json,
                    now,
                );
            }
        } else {
            let gid = scope.ensure_public_guest_id();
            if let Some(store) = scope.cloud_store() {
                return store.save_domain_item(
                    &WebOwner::Guest(&gid),
                    "profile",
                    &acc.id,
                    &json,
                    now,
                );
            }
        }
    }
    let _ = now;
    scope.ctx.repository().rename_account(id, name)
}

fn delete_profile_in_scope(
    scope: &mut RequestScope<'_>,
    id: &str,
    now: i64,
) -> rusqlite::Result<()> {
    #[cfg(feature = "cloud-server")]
    if scope.cloud_store().is_some() {
        let Some(snap) = scope.snapshot() else {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        };
        if snap.accounts.len() <= 1 || !snap.accounts.iter().any(|a| a.id == id) {
            return Err(rusqlite::Error::InvalidParameterName(
                "cannot delete".into(),
            ));
        }
        let fallback = snap
            .accounts
            .iter()
            .find(|a| a.id != id)
            .map(|a| a.id.clone())
            .unwrap_or_default();
        let active_json = serde_json::to_string(&fallback).unwrap_or_default();
        if let Some(u) = scope.public_user.clone() {
            if let Some(store) = scope.cloud_store() {
                store.delete_domain_item(&WebOwner::User(&u.id), "profile", id, now)?;
                return store.save_domain_item(
                    &WebOwner::User(&u.id),
                    "active_profile",
                    "active",
                    &active_json,
                    now,
                );
            }
        } else {
            let gid = scope.ensure_public_guest_id();
            if let Some(store) = scope.cloud_store() {
                store.delete_domain_item(&WebOwner::Guest(&gid), "profile", id, now)?;
                return store.save_domain_item(
                    &WebOwner::Guest(&gid),
                    "active_profile",
                    "active",
                    &active_json,
                    now,
                );
            }
        }
    }
    let _ = now;
    scope.ctx.repository().delete_account(id)
}

fn export_backup_in_scope(scope: &RequestScope<'_>) -> Result<String, String> {
    #[cfg(feature = "cloud-server")]
    if scope.cloud_store().is_some() {
        let snap = scope
            .snapshot()
            .ok_or_else(|| "snapshot unavailable".to_string())?;
        return SqliteCloudRepository::export_backup_json_for_snapshot(&snap);
    }
    scope.ctx.repository().export_backup_json()
}

fn import_backup_in_scope(
    scope: &mut RequestScope<'_>,
    raw_json: &str,
    now: i64,
) -> Result<crate::account_store::BackupImportSummary, String> {
    #[cfg(feature = "cloud-server")]
    if scope.cloud_store().is_some() {
        if let Some(u) = scope.public_user.clone() {
            if let Some(store) = scope.cloud_store() {
                return store.import_backup_for_owner(&WebOwner::User(&u.id), raw_json, now);
            }
        } else {
            let gid = scope.ensure_public_guest_id();
            if let Some(store) = scope.cloud_store() {
                return store.import_backup_for_owner(&WebOwner::Guest(&gid), raw_json, now);
            }
        }
    }
    let _ = now;
    scope.ctx.repository().import_backup_json(raw_json)
}

fn add_circle_in_scope(
    scope: &mut RequestScope<'_>,
    account_id: &str,
    name: &str,
    role: &str,
    kind: &str,
    note: &str,
    now: i64,
) -> rusqlite::Result<()> {
    #[cfg(feature = "cloud-server")]
    if scope.cloud_store().is_some() {
        let id = new_cloud_id("contact");
        let contact = CircleContact {
            id: id.clone(),
            account_id: account_id.to_string(),
            name: if name.trim().is_empty() {
                "未命名联系人".into()
            } else {
                name.trim().chars().take(24).collect()
            },
            relation_role: role.to_string(),
            kind: kind.to_string(),
            note: note.trim().chars().take(200).collect(),
            created_at: now,
            updated_at: now,
            revision: 1,
        };
        let json = serde_json::to_string(&contact).unwrap_or_default();
        if let Some(u) = scope.public_user.clone() {
            if let Some(store) = scope.cloud_store() {
                return store.save_domain_item(&WebOwner::User(&u.id), "circle", &id, &json, now);
            }
        } else {
            let gid = scope.ensure_public_guest_id();
            if let Some(store) = scope.cloud_store() {
                return store.save_domain_item(&WebOwner::Guest(&gid), "circle", &id, &json, now);
            }
        }
    }
    let _ = now;
    scope
        .ctx
        .repository()
        .add_circle_contact(account_id, name, role, kind, note)
        .map(|_| ())
}

fn delete_circle_in_scope(scope: &mut RequestScope<'_>, contact_id: &str, now: i64) {
    #[cfg(feature = "cloud-server")]
    if scope.cloud_store().is_some() {
        if let Some(u) = scope.public_user.clone() {
            if let Some(store) = scope.cloud_store() {
                let _ = store.delete_domain_item(&WebOwner::User(&u.id), "circle", contact_id, now);
            }
        } else if let Some(gid) = scope.guest_id.clone() {
            if let Some(store) = scope.cloud_store() {
                let _ = store.delete_domain_item(&WebOwner::Guest(&gid), "circle", contact_id, now);
            }
        }
        return;
    }
    let _ = now;
    let repo = scope.ctx.repository();
    let _ = repo
        .active_account_id()
        .and_then(|acc| repo.delete_circle_contact(&acc, contact_id));
}

fn save_team_in_scope(
    scope: &mut RequestScope<'_>,
    account_id: &str,
    name: &str,
    members: &[TeamMember],
    now: i64,
) -> rusqlite::Result<String> {
    #[cfg(feature = "cloud-server")]
    if scope.cloud_store().is_some() {
        let id = new_cloud_id("team");
        let ws = TeamWorkspace {
            id: id.clone(),
            account_id: account_id.to_string(),
            name: if name.trim().is_empty() {
                "我的协作团队".into()
            } else {
                name.trim().chars().take(32).collect()
            },
            members: crate::cloud_store::normalize_team_members(members.to_vec()),
            created_at: now,
            updated_at: now,
            revision: 1,
        };
        let json = serde_json::to_string(&ws).unwrap_or_default();
        if let Some(u) = scope.public_user.clone() {
            if let Some(store) = scope.cloud_store() {
                store.save_domain_item(&WebOwner::User(&u.id), "team", &id, &json, now)?;
                return Ok(id);
            }
        } else {
            let gid = scope.ensure_public_guest_id();
            if let Some(store) = scope.cloud_store() {
                store.save_domain_item(&WebOwner::Guest(&gid), "team", &id, &json, now)?;
                return Ok(id);
            }
        }
    }
    let _ = now;
    scope
        .ctx
        .repository()
        .save_team_workspace(account_id, name, members)
        .map(|w| w.id)
}

fn delete_team_in_scope(scope: &mut RequestScope<'_>, team_id: &str, now: i64) {
    #[cfg(feature = "cloud-server")]
    if scope.cloud_store().is_some() {
        if let Some(u) = scope.public_user.clone() {
            if let Some(store) = scope.cloud_store() {
                let _ = store.delete_domain_item(&WebOwner::User(&u.id), "team", team_id, now);
            }
        } else if let Some(gid) = scope.guest_id.clone() {
            if let Some(store) = scope.cloud_store() {
                let _ = store.delete_domain_item(&WebOwner::Guest(&gid), "team", team_id, now);
            }
        }
        return;
    }
    let _ = now;
    let repo = scope.ctx.repository();
    let _ = repo
        .active_account_id()
        .and_then(|acc| repo.delete_team_workspace(&acc, team_id));
}

fn start_growth_in_scope(scope: &mut RequestScope<'_>, account_id: &str, kind: &str, now: i64) {
    #[cfg(feature = "cloud-server")]
    if scope.cloud_store().is_some() {
        let gp = GrowthPlan {
            account_id: account_id.to_string(),
            kind: kind.to_string(),
            started_at: now,
        };
        let eid = format!("{account_id}:{kind}");
        let json = serde_json::to_string(&gp).unwrap_or_default();
        if let Some(u) = scope.public_user.clone() {
            if let Some(store) = scope.cloud_store() {
                let _ =
                    store.save_domain_item(&WebOwner::User(&u.id), "growth_plan", &eid, &json, now);
            }
        } else {
            let gid = scope.ensure_public_guest_id();
            if let Some(store) = scope.cloud_store() {
                let _ =
                    store.save_domain_item(&WebOwner::Guest(&gid), "growth_plan", &eid, &json, now);
            }
        }
        return;
    }
    let _ = now;
    let _ = scope.ctx.repository().start_growth_plan(account_id, kind);
}

fn reset_growth_in_scope(scope: &mut RequestScope<'_>, account_id: &str, kind: &str, now: i64) {
    start_growth_in_scope(scope, account_id, kind, now);
    if !scope.is_public_mode() {
        let _ = scope.ctx.repository().reset_growth_plan(account_id, kind);
    }
}

#[allow(clippy::too_many_arguments)]
fn checkin_growth_in_scope(
    scope: &mut RequestScope<'_>,
    account_id: &str,
    kind: &str,
    task_id: &str,
    completed: bool,
    proof_note: &str,
    feeling: &str,
    now: i64,
) {
    #[cfg(feature = "cloud-server")]
    if scope.cloud_store().is_some() {
        let gc = GrowthCheckin {
            account_id: account_id.to_string(),
            kind: kind.to_string(),
            task_id: task_id.to_string(),
            completed,
            proof_note: proof_note.chars().take(400).collect(),
            feeling: feeling.to_string(),
            completed_at: if completed { now } else { 0 },
            updated_at: now,
        };
        let eid = format!("{account_id}:{kind}:{task_id}");
        let json = serde_json::to_string(&gc).unwrap_or_default();
        if let Some(u) = scope.public_user.clone() {
            if let Some(store) = scope.cloud_store() {
                let _ = store.save_domain_item(
                    &WebOwner::User(&u.id),
                    "growth_checkin",
                    &eid,
                    &json,
                    now,
                );
            }
        } else {
            let gid = scope.ensure_public_guest_id();
            if let Some(store) = scope.cloud_store() {
                let _ = store.save_domain_item(
                    &WebOwner::Guest(&gid),
                    "growth_checkin",
                    &eid,
                    &json,
                    now,
                );
            }
        }
        return;
    }
    let _ = now;
    let _ = scope
        .ctx
        .repository()
        .record_growth_checkin(account_id, kind, task_id, completed, proof_note, feeling);
}

fn add_note_in_scope(
    scope: &mut RequestScope<'_>,
    account_id: &str,
    category: &str,
    energy_level: &str,
    title: &str,
    body: &str,
    now: i64,
) {
    #[cfg(feature = "cloud-server")]
    if scope.cloud_store().is_some() {
        let id = new_cloud_id("note");
        let gn = GrowthNote {
            id: id.clone(),
            account_id: account_id.to_string(),
            category: category.to_string(),
            energy_level: energy_level.to_string(),
            title: title.trim().chars().take(60).collect(),
            body: body.trim().chars().take(1000).collect(),
            created_at: now,
        };
        let json = serde_json::to_string(&gn).unwrap_or_default();
        if let Some(u) = scope.public_user.clone() {
            if let Some(store) = scope.cloud_store() {
                let _ =
                    store.save_domain_item(&WebOwner::User(&u.id), "growth_note", &id, &json, now);
            }
        } else {
            let gid = scope.ensure_public_guest_id();
            if let Some(store) = scope.cloud_store() {
                let _ =
                    store.save_domain_item(&WebOwner::Guest(&gid), "growth_note", &id, &json, now);
            }
        }
        return;
    }
    let _ = now;
    let _ = scope
        .ctx
        .repository()
        .add_growth_note(account_id, category, energy_level, title, body);
}

fn delete_note_in_scope(scope: &mut RequestScope<'_>, note_id: &str, now: i64) {
    #[cfg(feature = "cloud-server")]
    if scope.cloud_store().is_some() {
        if let Some(u) = scope.public_user.clone() {
            if let Some(store) = scope.cloud_store() {
                let _ =
                    store.delete_domain_item(&WebOwner::User(&u.id), "growth_note", note_id, now);
            }
        } else if let Some(gid) = scope.guest_id.clone() {
            if let Some(store) = scope.cloud_store() {
                let _ =
                    store.delete_domain_item(&WebOwner::Guest(&gid), "growth_note", note_id, now);
            }
        }
        return;
    }
    let _ = now;
    let repo = scope.ctx.repository();
    let _ = repo
        .active_account_id()
        .and_then(|acc| repo.delete_growth_note(&acc, note_id));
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

fn http_status_str(code: u16) -> &'static str {
    match code {
        400 => "400 Bad Request",
        401 => "401 Unauthorized",
        403 => "403 Forbidden",
        404 => "404 Not Found",
        409 => "409 Conflict",
        429 => "429 Too Many Requests",
        503 => "503 Service Unavailable",
        _ => "500 Internal Server Error",
    }
}

fn respond_json<T: Serialize>(
    stream: &mut TcpStream,
    status: &str,
    payload: &T,
    set_cookies: &[String],
) -> std::io::Result<()> {
    let json = serde_json::to_string(payload).unwrap_or_else(|_| "{}".to_string());
    respond(
        stream,
        status,
        "application/json; charset=utf-8",
        json.as_bytes(),
        None,
        set_cookies,
    )
}

fn respond_json_error(
    stream: &mut TcpStream,
    status: &str,
    code: &str,
    message: &str,
) -> std::io::Result<()> {
    let payload = serde_json::json!({ "ok": false, "code": code, "message": message });
    respond(
        stream,
        status,
        "application/json; charset=utf-8",
        payload.to_string().as_bytes(),
        None,
        &[],
    )
}

fn respond_html(stream: &mut TcpStream, html: &str, set_cookies: &[String]) -> std::io::Result<()> {
    respond(
        stream,
        "200 OK",
        "text/html; charset=utf-8",
        html.as_bytes(),
        None,
        set_cookies,
    )
}

fn respond_redirect_with_cookies(
    stream: &mut TcpStream,
    location: &str,
    set_cookies: &[String],
) -> std::io::Result<()> {
    let body = format!("See other: {location}");
    let mut headers = format!(
        "HTTP/1.1 303 See Other\r\nLocation: {location}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store, private\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: SAMEORIGIN\r\nReferrer-Policy: no-referrer\r\n",
        body.len()
    );
    for c in set_cookies {
        headers.push_str(&format!("Set-Cookie: {c}\r\n"));
    }
    headers.push_str("\r\n");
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
    set_cookies: &[String],
) -> std::io::Result<()> {
    let cache = if content_type.starts_with("text/css")
        || content_type.starts_with("image/")
        || content_type.contains("manifest")
    {
        "public, max-age=3600"
    } else {
        "no-store, private"
    };
    let mut headers = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: {cache}\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: SAMEORIGIN\r\nReferrer-Policy: no-referrer\r\n",
        body.len()
    );
    if let Some(disposition) = disposition {
        headers.push_str(&format!("Content-Disposition: {disposition}\r\n"));
    }
    for c in set_cookies {
        headers.push_str(&format!("Set-Cookie: {c}\r\n"));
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
    }
}
