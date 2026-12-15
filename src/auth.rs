use crate::account_store::unix_time;
use crate::cloud_store::{CloudUser, PendingAuthTicket, SqliteCloudRepository};
use crate::entitlement::{
    normalize_email, normalize_phone_e164, remaining_days_ceil, CommercialConfig, SKU_PASS_30D,
};
use crate::license::{encode_hex, sign_entitlement_token, SignedEntitlementPayload};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

type HmacSha256 = Hmac<Sha256>;

const PBKDF2_ITERS: u32 = 120_000;
const SESSION_TTL_SECS: i64 = 30 * 86_400;
const CODE_TTL_SECS: i64 = 300;
const SMS_COOLDOWN_SECS: i64 = 60;
const SMS_DAILY_LIMIT: i64 = 10;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SmsPurpose {
    Login,
    BindPhone,
    BindEmail,
    ResetPwd,
    DeleteAccount,
}

impl SmsPurpose {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "login" => Some(Self::Login),
            "bind_phone" => Some(Self::BindPhone),
            "bind_email" => Some(Self::BindEmail),
            "reset_pwd" | "reset_password" => Some(Self::ResetPwd),
            "delete_account" => Some(Self::DeleteAccount),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Login => "login",
            Self::BindPhone => "bind_phone",
            Self::BindEmail => "bind_email",
            Self::ResetPwd => "reset_pwd",
            Self::DeleteAccount => "delete_account",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AuthSuccessDto {
    pub next_step: String,
    pub session_token: String,
    pub expires_at: i64,
    pub user: UserSummaryDto,
    pub entitlement: CloudEntitlementSummaryDto,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BindPhonePromptDto {
    pub next_step: String,
    pub ticket: String,
    pub provider: String,
    pub message: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserSummaryDto {
    pub id: String,
    pub phone_masked: String,
    pub email: Option<String>,
    pub nickname: String,
    pub has_password: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CloudEntitlementSummaryDto {
    pub tier: String,
    pub plan_code: String,
    pub access_expires_at: Option<i64>,
    pub remaining_days: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signed_token: Option<String>,
}

#[derive(Debug)]
pub enum AuthOutcome {
    LoggedIn(AuthSuccessDto),
    NeedsPhoneBind(BindPhonePromptDto),
}

#[derive(Debug)]
pub struct AuthError {
    pub status: &'static str,
    pub code: &'static str,
    pub message: String,
}

impl AuthError {
    pub fn bad_request(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status: "400 Bad Request",
            code,
            message: message.into(),
        }
    }

    pub fn unauthorized(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status: "401 Unauthorized",
            code,
            message: message.into(),
        }
    }

    pub fn forbidden(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status: "403 Forbidden",
            code,
            message: message.into(),
        }
    }

    pub fn too_many(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status: "429 Too Many Requests",
            code,
            message: message.into(),
        }
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self {
            status: "500 Internal Server Error",
            code: "INTERNAL_ERROR",
            message: message.into(),
        }
    }
}

type RateBuckets = Arc<Mutex<HashMap<(String, String), Vec<i64>>>>;

#[derive(Clone, Debug)]
pub struct RateLimiter {
    buckets: RateBuckets,
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self {
            buckets: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl RateLimiter {
    pub fn check_and_record(
        &self,
        bucket: &str,
        key: &str,
        max_hits: usize,
        window_secs: i64,
        now_unix: i64,
    ) -> bool {
        let Ok(mut map) = self.buckets.lock() else {
            return true;
        };
        let cutoff = now_unix - window_secs;
        let entry = map
            .entry((bucket.to_string(), key.to_string()))
            .or_default();
        entry.retain(|&ts| ts > cutoff);
        if entry.len() >= max_hits {
            return false;
        }
        entry.push(now_unix);
        true
    }
}

pub fn hash_password(password: &str) -> Result<String, String> {
    if password.chars().count() < 6 || password.len() > 128 {
        return Err("密码长度须在 6 到 128 个字符之间。".to_string());
    }
    let mut salt = [0u8; 16];
    getrandom::getrandom(&mut salt).map_err(|e| format!("random salt: {e}"))?;
    let derived = pbkdf2_hmac_sha256(password.as_bytes(), &salt, PBKDF2_ITERS);
    Ok(format!(
        "$pbkdf2-sha256$i={PBKDF2_ITERS}${}${}",
        URL_SAFE_NO_PAD.encode(salt),
        URL_SAFE_NO_PAD.encode(derived)
    ))
}

pub fn verify_password(password: &str, encoded: &str) -> bool {
    let parts: Vec<&str> = encoded.split('$').collect();
    // ["", "pbkdf2-sha256", "i=120000", "<salt>", "<hash>"]
    if parts.len() != 5 || parts[1] != "pbkdf2-sha256" {
        return false;
    }
    let Some(iters) = parts[2]
        .strip_prefix("i=")
        .and_then(|s| s.parse::<u32>().ok())
    else {
        return false;
    };
    let Ok(salt) = URL_SAFE_NO_PAD.decode(parts[3]) else {
        return false;
    };
    let Ok(expected) = URL_SAFE_NO_PAD.decode(parts[4]) else {
        return false;
    };
    let actual = pbkdf2_hmac_sha256(password.as_bytes(), &salt, iters);
    constant_time_eq(&actual, &expected)
}

fn pbkdf2_hmac_sha256(password: &[u8], salt: &[u8], iterations: u32) -> [u8; 32] {
    let mut u = {
        let mut mac = HmacSha256::new_from_slice(password).expect("hmac accepts any key len");
        mac.update(salt);
        mac.update(&1u32.to_be_bytes());
        mac.finalize().into_bytes()
    };
    let mut out = u;
    for _ in 1..iterations {
        let mut mac = HmacSha256::new_from_slice(password).expect("hmac accepts any key len");
        mac.update(&u);
        u = mac.finalize().into_bytes();
        for (o, &b) in out.iter_mut().zip(u.iter()) {
            *o ^= b;
        }
    }
    out.into()
}

pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub fn random_token(prefix: &str) -> String {
    let mut bytes = [0u8; 24];
    let _ = getrandom::getrandom(&mut bytes);
    format!("{prefix}_{}", URL_SAFE_NO_PAD.encode(bytes))
}

pub fn sha256_hex(input: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input);
    encode_hex(&hasher.finalize())
}

pub fn sign_guest_cookie(secret: &str, guest_id: &str) -> String {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("hmac key initialization");
    mac.update(guest_id.as_bytes());
    let sig = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());
    format!("{guest_id}.{sig}")
}

pub fn verify_guest_cookie(secret: &str, raw_cookie: &str) -> Option<String> {
    let (guest_id, sig) = raw_cookie.trim().split_once('.')?;
    if guest_id.is_empty()
        || guest_id.len() > 64
        || !guest_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return None;
    }
    let expected = sign_guest_cookie(secret, guest_id);
    if constant_time_eq(expected.as_bytes(), format!("{guest_id}.{sig}").as_bytes()) {
        Some(guest_id.to_string())
    } else {
        None
    }
}

pub fn hmac_code_digest(
    secret: &str,
    channel: &str,
    target: &str,
    purpose: &str,
    code: &str,
) -> String {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("hmac init");
    mac.update(channel.as_bytes());
    mac.update(b"|");
    mac.update(target.as_bytes());
    mac.update(b"|");
    mac.update(purpose.as_bytes());
    mac.update(b"|");
    mac.update(code.trim().as_bytes());
    encode_hex(&mac.finalize().into_bytes())
}

fn generate_6digit_code(debug_mode: bool) -> String {
    if debug_mode {
        // Use random digits too unless explicit deterministic test needs a code returned via debug_code.
    }
    let mut raw = [0u8; 4];
    let _ = getrandom::getrandom(&mut raw);
    let num = u32::from_le_bytes(raw) % 900_000 + 100_000;
    format!("{num:06}")
}

pub fn send_sms_verification_code(
    store: &SqliteCloudRepository,
    config: &CommercialConfig,
    limiter: &RateLimiter,
    raw_phone: &str,
    purpose: SmsPurpose,
    client_ip: &str,
    now_unix: i64,
) -> Result<(String, Option<String>), AuthError> {
    let phone = normalize_phone_e164(raw_phone).ok_or_else(|| {
        AuthError::bad_request("INVALID_PHONE", "请输入有效的 11 位中国大陆或国际手机号。")
    })?;

    if !limiter.check_and_record("sms_ip", client_ip, 10, 60, now_unix) {
        return Err(AuthError::too_many(
            "RATE_LIMIT_IP",
            "当前网络请求过于频繁，请稍后再试。",
        ));
    }

    let (daily_count, last_sent) = store
        .count_recent_codes("sms", &phone, purpose.as_str(), now_unix - 86_400)
        .map_err(|e| AuthError::internal(e.to_string()))?;
    if let Some(last) = last_sent {
        let elapsed = now_unix - last;
        if elapsed < SMS_COOLDOWN_SECS {
            let wait = SMS_COOLDOWN_SECS - elapsed;
            return Err(AuthError::too_many(
                "SMS_COOLDOWN",
                format!("验证码发送过于频繁，请在 {wait} 秒后重试。"),
            ));
        }
    }
    if daily_count >= SMS_DAILY_LIMIT {
        return Err(AuthError::too_many(
            "SMS_DAILY_LIMIT",
            "该手机号今日验证码发送次数已达上限，请明天再试。",
        ));
    }

    let code = generate_6digit_code(config.auth_debug_code);
    let code_hash = hmac_code_digest(
        &config.session_secret,
        "sms",
        &phone,
        purpose.as_str(),
        &code,
    );
    store
        .store_verification_code(
            "sms",
            &phone,
            purpose.as_str(),
            &code_hash,
            client_ip,
            now_unix + CODE_TTL_SECS,
            now_unix,
        )
        .map_err(|e| AuthError::internal(e.to_string()))?;

    dispatch_sms(config, &phone, &code)?;

    let debug_echo = if config.auth_debug_code {
        Some(code)
    } else {
        None
    };
    Ok((phone, debug_echo))
}

fn dispatch_sms(config: &CommercialConfig, phone: &str, code: &str) -> Result<(), AuthError> {
    match config.sms_provider.trim().to_ascii_lowercase().as_str() {
        "sandbox" | "mock" | "" => Ok(()),
        "aliyun" => {
            let Some(access_key) = config.sms_access_key.as_deref() else {
                return Err(AuthError::internal("未配置阿里云短信 AccessKey"));
            };
            let Some(secret_key) = config.sms_secret_key.as_deref() else {
                return Err(AuthError::internal("未配置阿里云短信 SecretKey"));
            };
            let sign_name = config.sms_sign_name.as_deref().unwrap_or("MBTI人格探索");
            let tpl_code = config
                .sms_template_code
                .as_deref()
                .ok_or_else(|| AuthError::internal("未配置阿里云短信模板 ID"))?;
            send_aliyun_sms(access_key, secret_key, sign_name, tpl_code, phone, code)
                .map_err(AuthError::internal)
        }
        "tencent" => {
            let Some(secret_id) = config.sms_access_key.as_deref() else {
                return Err(AuthError::internal("未配置腾讯云短信 SecretId"));
            };
            let Some(secret_key) = config.sms_secret_key.as_deref() else {
                return Err(AuthError::internal("未配置腾讯云短信 SecretKey"));
            };
            let app_id = config
                .sms_template_code
                .as_deref()
                .ok_or_else(|| AuthError::internal("未配置腾讯云短信 AppId/TemplateId"))?;
            let sign_name = config.sms_sign_name.as_deref().unwrap_or("MBTI人格探索");
            let _ = (secret_id, secret_key, app_id, sign_name, phone, code);
            Err(AuthError::internal(
                "请在环境变量补充腾讯云短信 SDKAppId 与签名参数后启用",
            ))
        }
        other => Err(AuthError::internal(format!("不支持的短信网关: {other}"))),
    }
}

fn send_aliyun_sms(
    access_key: &str,
    secret_key: &str,
    sign_name: &str,
    template_code: &str,
    phone_e164: &str,
    code: &str,
) -> Result<(), String> {
    let phone_local = phone_e164.strip_prefix("+86").unwrap_or(phone_e164);
    let now = unix_time();
    let nonce = random_token("sms");
    let ts = format_iso8601_utc(now);
    let tpl_param = format!(r#"{{"code":"{code}"}}"#);
    let mut params = vec![
        ("AccessKeyId", access_key.to_string()),
        ("Action", "SendSms".to_string()),
        ("Format", "JSON".to_string()),
        ("PhoneNumbers", phone_local.to_string()),
        ("RegionId", "cn-hangzhou".to_string()),
        ("SignName", sign_name.to_string()),
        ("SignatureMethod", "HMAC-SHA1".to_string()),
        ("SignatureNonce", nonce),
        ("SignatureVersion", "1.0".to_string()),
        ("TemplateCode", template_code.to_string()),
        ("TemplateParam", tpl_param),
        ("Timestamp", ts),
        ("Version", "2017-05-25".to_string()),
    ];
    params.sort_by(|a, b| a.0.cmp(b.0));
    let canonical_query = params
        .iter()
        .map(|(k, v)| format!("{}={}", aliyun_percent_encode(k), aliyun_percent_encode(v)))
        .collect::<Vec<_>>()
        .join("&");
    let string_to_sign = format!("GET&%2F&{}", aliyun_percent_encode(&canonical_query));
    // HMAC-SHA1 over secret_key + "&"
    let sig_b64 = hmac_sha1_base64(
        format!("{secret_key}&").as_bytes(),
        string_to_sign.as_bytes(),
    );
    let url = format!(
        "https://dysmsapi.aliyuncs.com/?Signature={}&{canonical_query}",
        aliyun_percent_encode(&sig_b64)
    );
    let mut resp = ureq::get(&url)
        .call()
        .map_err(|e| format!("aliyun sms request failed: {e}"))?;
    let body_text = resp
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("read sms response: {e}"))?;
    if !body_text.contains(r#""Code":"OK""#) {
        return Err(format!("aliyun sms error: {body_text}"));
    }
    Ok(())
}

fn aliyun_percent_encode(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() * 2);
    for b in raw.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => {
                out.push('%');
                out.push_str(&format!("{b:02X}"));
            }
        }
    }
    out
}

fn hmac_sha1_base64(key: &[u8], msg: &[u8]) -> String {
    use base64::engine::general_purpose::STANDARD;
    // RFC 2104 HMAC-SHA1 implemented inline for Aliyun POP v1 signature without adding sha1 crate.
    let block = 64usize;
    let mut k_pad = [0u8; 64];
    if key.len() > block {
        let d = sha1_digest(key);
        k_pad[..20].copy_from_slice(&d);
    } else {
        k_pad[..key.len()].copy_from_slice(key);
    }
    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5cu8; 64];
    for i in 0..64 {
        ipad[i] ^= k_pad[i];
        opad[i] ^= k_pad[i];
    }
    let mut inner = Vec::with_capacity(64 + msg.len());
    inner.extend_from_slice(&ipad);
    inner.extend_from_slice(msg);
    let ih = sha1_digest(&inner);
    let mut outer = Vec::with_capacity(84);
    outer.extend_from_slice(&opad);
    outer.extend_from_slice(&ih);
    STANDARD.encode(sha1_digest(&outer))
}

fn sha1_digest(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    let bit_len = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    let (chunks, _) = msg.as_chunks::<64>();
    for chunk in chunks {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999u32),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1u32),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDCu32),
                _ => (b ^ c ^ d, 0xCA62C1D6u32),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    let mut out = [0u8; 20];
    for (i, val) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&val.to_be_bytes());
    }
    out
}

fn format_iso8601_utc(ts: i64) -> String {
    let secs = ts.max(0);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let hh = rem / 3600;
    let mm = (rem % 3600) / 60;
    let ss = rem % 60;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    format!("{year:04}-{m:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}Z")
}

pub fn build_auth_success(
    store: &SqliteCloudRepository,
    config: &CommercialConfig,
    user: &CloudUser,
    platform: &str,
    device_id: &str,
    device_name: &str,
    now_unix: i64,
) -> Result<AuthSuccessDto, AuthError> {
    let raw_token = random_token("mbs");
    let token_hash = sha256_hex(raw_token.as_bytes());
    let expires_at = now_unix + SESSION_TTL_SECS;
    store
        .create_session(
            &user.id,
            &token_hash,
            device_id,
            platform,
            device_name,
            expires_at,
            now_unix,
        )
        .map_err(|e| AuthError::internal(e.to_string()))?;
    let entitlement = build_entitlement_dto(store, config, user, now_unix)?;
    Ok(AuthSuccessDto {
        next_step: "logged_in".to_string(),
        session_token: raw_token,
        expires_at,
        user: UserSummaryDto {
            id: user.id.clone(),
            phone_masked: user.phone_masked(),
            email: user.email.clone(),
            nickname: user.nickname.clone(),
            has_password: user.has_password(),
        },
        entitlement,
    })
}

pub fn build_entitlement_dto(
    store: &SqliteCloudRepository,
    config: &CommercialConfig,
    user: &CloudUser,
    now_unix: i64,
) -> Result<CloudEntitlementSummaryDto, AuthError> {
    let state = store
        .get_entitlement(&user.id)
        .map_err(|e| AuthError::internal(e.to_string()))?;
    let active_exp = state.access_expires_at.filter(|&exp| exp > now_unix);
    let remaining_days = active_exp
        .map(|exp| remaining_days_ceil(exp, now_unix))
        .unwrap_or(0);
    let tier = if active_exp.is_some() { "pro" } else { "free" };
    let plan_code = if active_exp.is_some() {
        if state.plan_code == "free" {
            SKU_PASS_30D.to_string()
        } else {
            state.plan_code
        }
    } else {
        "free".to_string()
    };
    let signed_token = config.license_signing_key_hex.as_deref().and_then(|skey| {
        sign_entitlement_token(
            skey,
            &SignedEntitlementPayload {
                user_id: user.id.clone(),
                phone_masked: user.phone_masked(),
                plan_code: plan_code.clone(),
                access_expires_at: state.access_expires_at,
                issued_at: now_unix,
                valid_until: now_unix + 7 * 86_400,
            },
        )
        .ok()
    });
    Ok(CloudEntitlementSummaryDto {
        tier: tier.to_string(),
        plan_code,
        access_expires_at: state.access_expires_at,
        remaining_days,
        signed_token,
    })
}

#[allow(clippy::too_many_arguments)]
pub fn login_with_sms(
    store: &SqliteCloudRepository,
    config: &CommercialConfig,
    raw_phone: &str,
    code: &str,
    platform: &str,
    device_id: &str,
    device_name: &str,
    guest_id: Option<&str>,
    now_unix: i64,
) -> Result<AuthSuccessDto, AuthError> {
    let phone = normalize_phone_e164(raw_phone)
        .ok_or_else(|| AuthError::bad_request("INVALID_PHONE", "手机号格式不正确。"))?;
    let code_hash = hmac_code_digest(&config.session_secret, "sms", &phone, "login", code);
    let valid = store
        .consume_verification_code("sms", &phone, "login", &code_hash, now_unix)
        .map_err(|e| AuthError::internal(e.to_string()))?;
    if !valid {
        return Err(AuthError::unauthorized(
            "INVALID_CODE",
            "短信验证码错误、已过期或尝试次数过多，请重新获取。",
        ));
    }
    let user = match store
        .find_active_user_by_phone(&phone)
        .map_err(|e| AuthError::internal(e.to_string()))?
    {
        Some(u) => u,
        None => store
            .create_user_with_phone(&phone, None, None, "", now_unix)
            .map_err(|e| AuthError::internal(e.to_string()))?,
    };
    if let Some(gid) = guest_id.filter(|g| !g.trim().is_empty()) {
        let _ = store.merge_web_guest_into_user(gid, &user.id, now_unix);
    }
    build_auth_success(
        store,
        config,
        &user,
        platform,
        device_id,
        device_name,
        now_unix,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn login_with_password(
    store: &SqliteCloudRepository,
    config: &CommercialConfig,
    limiter: &RateLimiter,
    identifier: &str,
    password: &str,
    platform: &str,
    device_id: &str,
    device_name: &str,
    guest_id: Option<&str>,
    now_unix: i64,
) -> Result<AuthSuccessDto, AuthError> {
    let id_key = identifier.trim().to_ascii_lowercase();
    if id_key.is_empty() || password.is_empty() {
        return Err(AuthError::bad_request(
            "MISSING_CREDENTIALS",
            "请输入手机号或已绑定邮箱及密码。",
        ));
    }
    if !limiter.check_and_record("pwd_fail", &id_key, 10, 900, now_unix) {
        return Err(AuthError::too_many(
            "LOGIN_LOCKED",
            "尝试次数过多，请 15 分钟后再试或改用短信验证码登录。",
        ));
    }
    let user = if let Some(phone) = normalize_phone_e164(identifier) {
        store
            .find_active_user_by_phone(&phone)
            .map_err(|e| AuthError::internal(e.to_string()))?
    } else if let Some(email) = normalize_email(identifier) {
        store
            .find_active_user_by_email(&email)
            .map_err(|e| AuthError::internal(e.to_string()))?
    } else {
        return Err(AuthError::bad_request(
            "INVALID_IDENTIFIER",
            "请输入有效的手机号或邮箱地址。",
        ));
    };

    let Some(user) = user else {
        return Err(AuthError::unauthorized(
            "INVALID_CREDENTIALS",
            "账号不存在或密码错误（若未设置密码，请使用短信验证码登录）。",
        ));
    };
    let Some(ref hash) = user.password_hash else {
        return Err(AuthError::unauthorized(
            "NO_PASSWORD_SET",
            "该账号尚未设置密码，请使用手机号短信验证码登录。",
        ));
    };
    if !verify_password(password, hash) {
        return Err(AuthError::unauthorized(
            "INVALID_CREDENTIALS",
            "手机号/邮箱或密码错误。",
        ));
    }
    if let Some(gid) = guest_id.filter(|g| !g.trim().is_empty()) {
        let _ = store.merge_web_guest_into_user(gid, &user.id, now_unix);
    }
    build_auth_success(
        store,
        config,
        &user,
        platform,
        device_id,
        device_name,
        now_unix,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn start_email_auth(
    store: &SqliteCloudRepository,
    config: &CommercialConfig,
    raw_email: &str,
    password: &str,
    platform: &str,
    device_id: &str,
    device_name: &str,
    guest_id: Option<&str>,
    now_unix: i64,
) -> Result<AuthOutcome, AuthError> {
    let email = normalize_email(raw_email)
        .ok_or_else(|| AuthError::bad_request("INVALID_EMAIL", "请输入有效的邮箱地址。"))?;
    if let Some(existing) = store
        .find_active_user_by_email(&email)
        .map_err(|e| AuthError::internal(e.to_string()))?
    {
        let Some(ref hash) = existing.password_hash else {
            return Err(AuthError::unauthorized(
                "NO_PASSWORD_SET",
                "该邮箱关联账号未设置密码，请先用绑定的手机号短信验证码登录。",
            ));
        };
        if !verify_password(password, hash) {
            return Err(AuthError::unauthorized(
                "INVALID_CREDENTIALS",
                "邮箱或密码错误。",
            ));
        }
        if let Some(gid) = guest_id.filter(|g| !g.trim().is_empty()) {
            let _ = store.merge_web_guest_into_user(gid, &existing.id, now_unix);
        }
        return Ok(AuthOutcome::LoggedIn(build_auth_success(
            store,
            config,
            &existing,
            platform,
            device_id,
            device_name,
            now_unix,
        )?));
    }

    // New email registration MUST bind a verified phone number before issuing any session!
    let pwd_hash =
        hash_password(password).map_err(|msg| AuthError::bad_request("WEAK_PASSWORD", msg))?;
    let ticket_id = random_token("tkt");
    store
        .create_pending_ticket(
            &PendingAuthTicket {
                ticket: ticket_id.clone(),
                provider: "email_signup".to_string(),
                subject_id: email.clone(),
                open_id: String::new(),
                email: Some(email),
                password_hash: Some(pwd_hash),
                nickname: String::new(),
                expires_at: now_unix + 900,
            },
            now_unix,
        )
        .map_err(|e| AuthError::internal(e.to_string()))?;

    Ok(AuthOutcome::NeedsPhoneBind(BindPhonePromptDto {
        next_step: "bind_phone".to_string(),
        ticket: ticket_id,
        provider: "email_signup".to_string(),
        message: "按实名与全端统一账号规范，使用邮箱登录/注册需绑定并验证手机号后生效。"
            .to_string(),
    }))
}

#[allow(clippy::too_many_arguments)]
pub fn handle_oauth_identity(
    store: &SqliteCloudRepository,
    config: &CommercialConfig,
    provider: &str,
    subject_id: &str,
    open_id: &str,
    email: Option<String>,
    nickname: &str,
    platform: &str,
    device_id: &str,
    device_name: &str,
    guest_id: Option<&str>,
    now_unix: i64,
) -> Result<AuthOutcome, AuthError> {
    if subject_id.trim().is_empty() {
        return Err(AuthError::bad_request(
            "INVALID_OAUTH_SUBJECT",
            "缺少第三方账号唯一标识。",
        ));
    }
    if let Some(user) = store
        .find_user_by_oauth(provider, subject_id.trim())
        .map_err(|e| AuthError::internal(e.to_string()))?
    {
        if let Some(gid) = guest_id.filter(|g| !g.trim().is_empty()) {
            let _ = store.merge_web_guest_into_user(gid, &user.id, now_unix);
        }
        return Ok(AuthOutcome::LoggedIn(build_auth_success(
            store,
            config,
            &user,
            platform,
            device_id,
            device_name,
            now_unix,
        )?));
    }

    let ticket_id = random_token("tkt");
    store
        .create_pending_ticket(
            &PendingAuthTicket {
                ticket: ticket_id.clone(),
                provider: provider.to_string(),
                subject_id: subject_id.trim().to_string(),
                open_id: open_id.trim().to_string(),
                email,
                password_hash: None,
                nickname: nickname.trim().to_string(),
                expires_at: now_unix + 900,
            },
            now_unix,
        )
        .map_err(|e| AuthError::internal(e.to_string()))?;
    Ok(AuthOutcome::NeedsPhoneBind(BindPhonePromptDto {
        next_step: "bind_phone".to_string(),
        ticket: ticket_id,
        provider: provider.to_string(),
        message: "微信或第三方登录后，必须绑定并验证您的手机号以同步全端档案与 Pro 使用权益。"
            .to_string(),
    }))
}

#[allow(clippy::too_many_arguments)]
pub fn complete_bind_phone(
    store: &SqliteCloudRepository,
    config: &CommercialConfig,
    ticket_id: &str,
    raw_phone: &str,
    sms_code: &str,
    platform: &str,
    device_id: &str,
    device_name: &str,
    guest_id: Option<&str>,
    now_unix: i64,
) -> Result<AuthSuccessDto, AuthError> {
    let phone = normalize_phone_e164(raw_phone)
        .ok_or_else(|| AuthError::bad_request("INVALID_PHONE", "手机号格式不正确。"))?;
    let code_hash = hmac_code_digest(
        &config.session_secret,
        "sms",
        &phone,
        "bind_phone",
        sms_code,
    );
    let ok = store
        .consume_verification_code("sms", &phone, "bind_phone", &code_hash, now_unix)
        .map_err(|e| AuthError::internal(e.to_string()))?;
    if !ok {
        return Err(AuthError::unauthorized(
            "INVALID_CODE",
            "绑定手机号的短信验证码错误或已过期。",
        ));
    }
    let ticket = store
        .consume_pending_ticket(ticket_id.trim(), now_unix)
        .map_err(|e| AuthError::internal(e.to_string()))?
        .ok_or_else(|| {
            AuthError::bad_request(
                "EXPIRED_TICKET",
                "待绑定凭据已失效，请重新发起微信/邮箱登录。",
            )
        })?;

    let user = if let Some(existing) = store
        .find_active_user_by_phone(&phone)
        .map_err(|e| AuthError::internal(e.to_string()))?
    {
        if matches!(ticket.provider.as_str(), "wechat" | "apple") {
            store
                .attach_oauth_binding(
                    &existing.id,
                    &ticket.provider,
                    &ticket.subject_id,
                    &ticket.open_id,
                    &ticket.nickname,
                    now_unix,
                )
                .map_err(|e| AuthError::internal(e.to_string()))?;
        } else if ticket.provider == "email_signup" {
            if let Some(ref em) = ticket.email {
                if existing.email.is_none() {
                    let _ = store.bind_user_email(&existing.id, em, now_unix);
                }
            }
            if let Some(ref ph) = ticket.password_hash {
                if !existing.has_password() {
                    let _ = store.set_user_password(&existing.id, ph, now_unix);
                }
            }
        }
        store
            .find_active_user_by_id(&existing.id)
            .map_err(|e| AuthError::internal(e.to_string()))?
            .unwrap_or(existing)
    } else {
        let created = store
            .create_user_with_phone(
                &phone,
                ticket.email.as_deref(),
                ticket.password_hash.as_deref(),
                &ticket.nickname,
                now_unix,
            )
            .map_err(|e| AuthError::internal(e.to_string()))?;
        if matches!(ticket.provider.as_str(), "wechat" | "apple") {
            store
                .attach_oauth_binding(
                    &created.id,
                    &ticket.provider,
                    &ticket.subject_id,
                    &ticket.open_id,
                    &ticket.nickname,
                    now_unix,
                )
                .map_err(|e| AuthError::internal(e.to_string()))?;
        }
        created
    };

    if let Some(gid) = guest_id.filter(|g| !g.trim().is_empty()) {
        let _ = store.merge_web_guest_into_user(gid, &user.id, now_unix);
    }
    build_auth_success(
        store,
        config,
        &user,
        platform,
        device_id,
        device_name,
        now_unix,
    )
}

pub fn bind_additional_email(
    store: &SqliteCloudRepository,
    user: &CloudUser,
    raw_email: &str,
    now_unix: i64,
) -> Result<(), AuthError> {
    let email = normalize_email(raw_email)
        .ok_or_else(|| AuthError::bad_request("INVALID_EMAIL", "邮箱格式不正确。"))?;
    if let Some(other) = store
        .find_active_user_by_email(&email)
        .map_err(|e| AuthError::internal(e.to_string()))?
    {
        if other.id != user.id {
            return Err(AuthError::bad_request(
                "EMAIL_TAKEN",
                "该邮箱已被其他手机号账号绑定。",
            ));
        }
    }
    store
        .bind_user_email(&user.id, &email, now_unix)
        .map_err(|e| AuthError::internal(e.to_string()))
}

pub fn update_user_password(
    store: &SqliteCloudRepository,
    config: &CommercialConfig,
    user: &CloudUser,
    sms_code: &str,
    new_password: &str,
    now_unix: i64,
) -> Result<(), AuthError> {
    let code_hash = hmac_code_digest(
        &config.session_secret,
        "sms",
        &user.phone_e164,
        "reset_pwd",
        sms_code,
    );
    let ok = store
        .consume_verification_code("sms", &user.phone_e164, "reset_pwd", &code_hash, now_unix)
        .map_err(|e| AuthError::internal(e.to_string()))?;
    if !ok {
        return Err(AuthError::unauthorized(
            "INVALID_CODE",
            "设置/修改密码所需的短信验证码错误或已过期。",
        ));
    }
    let hash =
        hash_password(new_password).map_err(|msg| AuthError::bad_request("WEAK_PASSWORD", msg))?;
    store
        .set_user_password(&user.id, &hash, now_unix)
        .map_err(|e| AuthError::internal(e.to_string()))
}

pub fn delete_account_confirmed(
    store: &SqliteCloudRepository,
    config: &CommercialConfig,
    user: &CloudUser,
    sms_code: &str,
    confirm_phrase: &str,
    now_unix: i64,
) -> Result<(), AuthError> {
    if confirm_phrase.trim() != "注销账号" {
        return Err(AuthError::bad_request(
            "CONFIRM_PHRASE_MISMATCH",
            "请输入完整确认词“注销账号”。",
        ));
    }
    let code_hash = hmac_code_digest(
        &config.session_secret,
        "sms",
        &user.phone_e164,
        "delete_account",
        sms_code,
    );
    let ok = store
        .consume_verification_code(
            "sms",
            &user.phone_e164,
            "delete_account",
            &code_hash,
            now_unix,
        )
        .map_err(|e| AuthError::internal(e.to_string()))?;
    if !ok {
        return Err(AuthError::unauthorized(
            "INVALID_CODE",
            "注销账号需要输入有效短信验证码确认。",
        ));
    }
    store
        .delete_user_account(&user.id, now_unix)
        .map_err(|e| AuthError::internal(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn test_cloud(tag: &str) -> (std::path::PathBuf, SqliteCloudRepository, CommercialConfig) {
        static SEQ: AtomicU64 = AtomicU64::new(1);
        let id = SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("mbti-auth-test-{tag}-{id}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let store = SqliteCloudRepository::new(dir.join("cloud.sqlite3"));
        store.initialize().unwrap();
        let cfg = CommercialConfig {
            auth_debug_code: true,
            session_secret: "unit-test-secret-0123456789".to_string(),
            ..CommercialConfig::default()
        };
        (dir, store, cfg)
    }

    #[test]
    fn password_hash_and_guest_cookie_roundtrip() {
        let h = hash_password("Secret#2026").unwrap();
        assert!(verify_password("Secret#2026", &h));
        assert!(!verify_password("wrong-pass", &h));

        let signed = sign_guest_cookie("sec", "gst_abc123");
        assert_eq!(
            verify_guest_cookie("sec", &signed),
            Some("gst_abc123".into())
        );
        assert_eq!(verify_guest_cookie("sec", "gst_abc123.tampered"), None);
    }

    #[test]
    fn sms_cooldown_lockout_and_email_wechat_force_phone_bind() {
        let (dir, store, cfg) = test_cloud("flow");
        let limiter = RateLimiter::default();
        let t0 = 1_750_000_000;

        let (_, debug_code) = send_sms_verification_code(
            &store,
            &cfg,
            &limiter,
            "13800138000",
            SmsPurpose::Login,
            "1.1.1.1",
            t0,
        )
        .unwrap();
        let code = debug_code.unwrap();
        // Immediate resend blocked by 60s cooldown
        assert!(send_sms_verification_code(
            &store,
            &cfg,
            &limiter,
            "13800138000",
            SmsPurpose::Login,
            "1.1.1.1",
            t0 + 10
        )
        .is_err());

        // 5 failed attempts burn code
        for _ in 0..5 {
            assert!(login_with_sms(
                &store,
                &cfg,
                "13800138000",
                "000000",
                "web",
                "d1",
                "mac",
                None,
                t0 + 11
            )
            .is_err());
        }
        assert!(login_with_sms(
            &store,
            &cfg,
            "13800138000",
            &code,
            "web",
            "d1",
            "mac",
            None,
            t0 + 12
        )
        .is_err());

        // New code after cooldown succeeds
        let (_, code2) = send_sms_verification_code(
            &store,
            &cfg,
            &limiter,
            "13800138000",
            SmsPurpose::Login,
            "1.1.1.1",
            t0 + 70,
        )
        .unwrap();
        let res = login_with_sms(
            &store,
            &cfg,
            "13800138000",
            &code2.unwrap(),
            "web",
            "d1",
            "mac",
            None,
            t0 + 75,
        )
        .unwrap();
        let original_uid = res.user.id.clone();

        // WeChat OAuth with unbound unionid forces bind_phone and merges into existing phone user!
        let outcome = handle_oauth_identity(
            &store,
            &cfg,
            "wechat",
            "wx_union_99",
            "wx_open_1",
            None,
            "微信用户",
            "web",
            "d2",
            "phone",
            None,
            t0 + 80,
        )
        .unwrap();
        let ticket = match outcome {
            AuthOutcome::NeedsPhoneBind(p) => p.ticket,
            _ => panic!("expected bind_phone"),
        };
        let (_, bind_code) = send_sms_verification_code(
            &store,
            &cfg,
            &limiter,
            "13800138000",
            SmsPurpose::BindPhone,
            "1.1.1.1",
            t0 + 140,
        )
        .unwrap();
        let bound = complete_bind_phone(
            &store,
            &cfg,
            &ticket,
            "13800138000",
            &bind_code.unwrap(),
            "web",
            "d2",
            "phone",
            None,
            t0 + 145,
        )
        .unwrap();
        assert_eq!(bound.user.id, original_uid);

        // Delete account frees phone
        let (_, del_code) = send_sms_verification_code(
            &store,
            &cfg,
            &limiter,
            "13800138000",
            SmsPurpose::DeleteAccount,
            "1.1.1.1",
            t0 + 210,
        )
        .unwrap();
        let user = store
            .find_active_user_by_id(&original_uid)
            .unwrap()
            .unwrap();
        delete_account_confirmed(
            &store,
            &cfg,
            &user,
            &del_code.unwrap(),
            "注销账号",
            t0 + 215,
        )
        .unwrap();
        assert!(store
            .find_active_user_by_id(&original_uid)
            .unwrap()
            .is_none());

        let _ = std::fs::remove_dir_all(dir);
    }
}
