use crate::account_store::{
    unix_time, CloudEntitlementCache, CloudSyncItem, SqliteAccountRepository, StoredAuthSession,
};
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CloudApiUser {
    pub id: String,
    pub phone_masked: String,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub nickname: String,
    #[serde(default)]
    pub has_password: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CloudEntSyncDto {
    pub tier: String,
    pub plan_code: String,
    pub access_expires_at: Option<i64>,
    pub remaining_days: i64,
    #[serde(default)]
    pub signed_token: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CloudAuthResponse {
    pub next_step: String,
    #[serde(default)]
    pub session_token: String,
    #[serde(default)]
    pub expires_at: i64,
    #[serde(default)]
    pub ticket: String,
    #[serde(default)]
    pub provider: String,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub user: Option<CloudApiUser>,
    #[serde(default)]
    pub entitlement: Option<CloudEntSyncDto>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SyncPushResponse {
    pub ok: bool,
    pub server_seq: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SyncPullResponse {
    pub ok: bool,
    pub items: Vec<CloudSyncItem>,
    pub server_seq: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct SyncSummary {
    pub pushed_count: usize,
    pub pulled_count: usize,
    pub server_seq: i64,
    pub remaining_days: i64,
}

#[derive(Clone, Debug)]
pub struct CloudClientError {
    pub status: u16,
    pub code: String,
    pub message: String,
}

impl CloudClientError {
    pub fn network(msg: impl Into<String>) -> Self {
        Self {
            status: 503,
            code: "CLOUD_UNREACHABLE".to_string(),
            message: msg.into(),
        }
    }
}

static CRYPTO_INIT: std::sync::Once = std::sync::Once::new();

#[allow(deprecated)]
fn agent() -> ureq::Agent {
    CRYPTO_INIT.call_once(|| {
        let _ = rustls::crypto::ring::default_provider().install_default();
    });
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(12)))
        .http_status_as_error(false)
        .build();
    config.into()
}

pub fn post_json<B: Serialize, R: for<'de> Deserialize<'de>>(
    cloud_base: &str,
    path: &str,
    bearer: Option<&str>,
    body: &B,
) -> Result<R, CloudClientError> {
    let url = format!("{}{path}", cloud_base.trim_end_matches('/'));
    let body_str = serde_json::to_string(body)
        .map_err(|e| CloudClientError::network(format!("encode json: {e}")))?;
    let mut req = agent()
        .post(&url)
        .header("Content-Type", "application/json")
        .header("Accept", "application/json");
    if let Some(tok) = bearer {
        req = req.header("Authorization", &format!("Bearer {tok}"));
    }
    let mut resp = req
        .send(body_str.as_bytes())
        .map_err(|e| CloudClientError::network(format!("无法连接云端服务：{e}")))?;
    let status = resp.status().as_u16();
    let text = resp
        .body_mut()
        .read_to_string()
        .map_err(|e| CloudClientError::network(format!("读取响应失败：{e}")))?;
    if status >= 400 {
        return Err(parse_error_payload(status, &text));
    }
    serde_json::from_str::<R>(&text)
        .map_err(|e| CloudClientError::network(format!("解析云端响应失败：{e}")))
}

pub fn get_json<R: for<'de> Deserialize<'de>>(
    cloud_base: &str,
    path: &str,
    bearer: Option<&str>,
) -> Result<R, CloudClientError> {
    let url = format!("{}{path}", cloud_base.trim_end_matches('/'));
    let mut req = agent().get(&url).header("Accept", "application/json");
    if let Some(tok) = bearer {
        req = req.header("Authorization", &format!("Bearer {tok}"));
    }
    let mut resp = req
        .call()
        .map_err(|e| CloudClientError::network(format!("无法连接云端服务：{e}")))?;
    let status = resp.status().as_u16();
    let text = resp
        .body_mut()
        .read_to_string()
        .map_err(|e| CloudClientError::network(format!("读取响应失败：{e}")))?;
    if status >= 400 {
        return Err(parse_error_payload(status, &text));
    }
    serde_json::from_str::<R>(&text)
        .map_err(|e| CloudClientError::network(format!("解析云端响应失败：{e}")))
}

fn parse_error_payload(status: u16, body: &str) -> CloudClientError {
    if let Ok(val) = serde_json::from_str::<serde_json::Value>(body) {
        let code = val
            .get("code")
            .and_then(|v| v.as_str())
            .unwrap_or("CLOUD_ERROR")
            .to_string();
        let message = val
            .get("message")
            .and_then(|v| v.as_str())
            .or_else(|| val.get("error").and_then(|v| v.as_str()))
            .unwrap_or("云端请求失败")
            .to_string();
        return CloudClientError {
            status,
            code,
            message,
        };
    }
    CloudClientError {
        status,
        code: "CLOUD_ERROR".to_string(),
        message: format!("云端返回状态 {status}"),
    }
}

pub fn apply_cloud_auth_response(
    repo: &SqliteAccountRepository,
    res: &CloudAuthResponse,
    merge_guest: bool,
) -> Result<(), CloudClientError> {
    if res.next_step != "logged_in" {
        return Ok(());
    }
    let Some(ref user) = res.user else {
        return Ok(());
    };
    repo.save_auth_session(&StoredAuthSession {
        user_id: user.id.clone(),
        token: res.session_token.clone(),
        phone_masked: user.phone_masked.clone(),
        email: user.email.clone().unwrap_or_default(),
        nickname: user.nickname.clone(),
        has_password: user.has_password,
        expires_at: res.expires_at,
    })
    .map_err(|e| CloudClientError::network(e.to_string()))?;

    if merge_guest {
        let _ = repo.merge_guest_into_user(&user.id);
    }

    if let Some(ref ent) = res.entitlement {
        let _ = repo.save_cloud_entitlement_cache(&CloudEntitlementCache {
            user_id: user.id.clone(),
            phone_masked: user.phone_masked.clone(),
            email: user.email.clone().unwrap_or_default(),
            nickname: user.nickname.clone(),
            has_password: user.has_password,
            plan_code: ent.plan_code.clone(),
            access_expires_at: ent.access_expires_at,
            signed_token: ent.signed_token.clone().unwrap_or_default(),
            updated_at: unix_time(),
        });
    }
    Ok(())
}

pub fn sync_local_with_cloud(
    repo: &SqliteAccountRepository,
    cloud_base: &str,
) -> Result<SyncSummary, CloudClientError> {
    let sess = repo
        .load_auth_session()
        .map_err(|e| CloudClientError::network(e.to_string()))?
        .ok_or_else(|| CloudClientError {
            status: 401,
            code: "NOT_LOGGED_IN".to_string(),
            message: "尚未登录云端账号".to_string(),
        })?;

    let items = repo
        .export_sync_snapshot_items(&sess.user_id)
        .map_err(|e| CloudClientError::network(e.to_string()))?;
    let pushed_count = items.len();
    let push_body = serde_json::json!({ "items": items });
    let push_resp: SyncPushResponse =
        post_json(cloud_base, "/api/sync/push", Some(&sess.token), &push_body)?;

    let cursor = repo.get_sync_cursor(&sess.user_id);
    let pull_resp: SyncPullResponse = get_json(
        cloud_base,
        &format!("/api/sync/pull?since_seq={cursor}"),
        Some(&sess.token),
    )?;
    let pulled_count = pull_resp.items.len();
    let next_seq = pull_resp.server_seq.max(push_resp.server_seq);
    repo.apply_remote_sync_items(&sess.user_id, &pull_resp.items, next_seq)
        .map_err(|e| CloudClientError::network(e.to_string()))?;

    #[derive(Deserialize)]
    struct EntEnvelope {
        #[serde(default)]
        plan_code: String,
        #[serde(default)]
        expires_at: Option<i64>,
        #[serde(default)]
        remaining_days: i64,
        #[serde(default)]
        signed_token: Option<String>,
        #[serde(default)]
        phone_masked: String,
        #[serde(default)]
        email: String,
        #[serde(default)]
        nickname: String,
        #[serde(default)]
        has_password: bool,
    }
    let ent_resp: EntEnvelope = get_json(cloud_base, "/api/entitlement", Some(&sess.token))?;
    repo.save_cloud_entitlement_cache(&CloudEntitlementCache {
        user_id: sess.user_id.clone(),
        phone_masked: if ent_resp.phone_masked.is_empty() {
            sess.phone_masked
        } else {
            ent_resp.phone_masked
        },
        email: if ent_resp.email.is_empty() {
            sess.email
        } else {
            ent_resp.email
        },
        nickname: if ent_resp.nickname.is_empty() {
            sess.nickname
        } else {
            ent_resp.nickname
        },
        has_password: ent_resp.has_password || sess.has_password,
        plan_code: ent_resp.plan_code,
        access_expires_at: ent_resp.expires_at,
        signed_token: ent_resp.signed_token.unwrap_or_default(),
        updated_at: unix_time(),
    })
    .map_err(|e| CloudClientError::network(e.to_string()))?;

    Ok(SyncSummary {
        pushed_count,
        pulled_count,
        server_seq: next_seq,
        remaining_days: ent_resp.remaining_days,
    })
}

pub fn submit_apple_jws_to_cloud(
    repo: &SqliteAccountRepository,
    cloud_base: &str,
    jws: &str,
) -> Result<CloudEntSyncDto, CloudClientError> {
    let sess = repo
        .load_auth_session()
        .map_err(|e| CloudClientError::network(e.to_string()))?
        .ok_or_else(|| CloudClientError {
            status: 401,
            code: "LOGIN_REQUIRED".to_string(),
            message: "请先登录手机号账号后再购买，权益将自动同步全端。".to_string(),
        })?;
    #[derive(Deserialize)]
    struct AppleVerifyResp {
        entitlement: CloudEntSyncDto,
    }
    let payload = serde_json::json!({ "signed_transaction_jws": jws });
    let resp: AppleVerifyResp = post_json(
        cloud_base,
        "/api/pay/apple/verify",
        Some(&sess.token),
        &payload,
    )?;
    repo.save_cloud_entitlement_cache(&CloudEntitlementCache {
        user_id: sess.user_id,
        phone_masked: sess.phone_masked,
        email: sess.email,
        nickname: sess.nickname,
        has_password: sess.has_password,
        plan_code: resp.entitlement.plan_code.clone(),
        access_expires_at: resp.entitlement.access_expires_at,
        signed_token: resp.entitlement.signed_token.clone().unwrap_or_default(),
        updated_at: unix_time(),
    })
    .map_err(|e| CloudClientError::network(e.to_string()))?;
    Ok(resp.entitlement)
}
