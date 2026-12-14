use crate::entitlement::{
    default_product_id_for_plan, normalize_plan_code, CommercialConfig, LocalEntitlementProvider,
    PurchaseGrant,
};
use crate::license::{decode_hex, issue_license, LicensePayload};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

const WEBHOOK_TOLERANCE_SECS: i64 = 300;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct BillingWebhookEvent {
    pub event_id: String,
    pub event_type: String,
    #[serde(default = "default_web_provider")]
    pub provider: String,
    #[serde(default)]
    pub plan_code: String,
    #[serde(default)]
    pub product_id: String,
    pub receipt_ref: String,
    #[serde(default)]
    pub purchased_at: Option<i64>,
    #[serde(default)]
    pub expires_at: Option<i64>,
    #[serde(default)]
    pub auto_renew: Option<bool>,
    #[serde(default)]
    pub holder: String,
    #[serde(default)]
    pub reason: String,
}

fn default_web_provider() -> String {
    "web-webhook".to_string()
}

#[derive(Clone, Debug, Serialize)]
pub struct WebhookOutcome {
    pub ok: bool,
    pub duplicate: bool,
    pub action: String,
    pub tier: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license_key: Option<String>,
}

pub fn verify_webhook_signature(
    secret: &str,
    signature_header: &str,
    body: &[u8],
    now_unix: i64,
) -> Result<(), String> {
    let secret = secret.trim();
    if secret.is_empty() {
        return Err("webhook secret not configured".to_string());
    }
    let header = signature_header.trim();
    if header.is_empty() {
        return Err("missing signature header".to_string());
    }

    if let Some(hex_sig) = header.strip_prefix("sha256=") {
        let expected = decode_hex(hex_sig)?;
        let mut mac =
            HmacSha256::new_from_slice(secret.as_bytes()).map_err(|e| format!("hmac init: {e}"))?;
        mac.update(body);
        return mac
            .verify_slice(&expected)
            .map_err(|_| "invalid webhook signature".to_string());
    }

    let mut timestamp: Option<i64> = None;
    let mut v1_sig: Option<Vec<u8>> = None;
    for part in header.split(',') {
        let Some((k, v)) = part.split_once('=') else {
            continue;
        };
        match k.trim() {
            "t" => timestamp = v.trim().parse::<i64>().ok(),
            "v1" => v1_sig = decode_hex(v.trim()).ok(),
            _ => {}
        }
    }
    let ts = timestamp.ok_or_else(|| "missing signature timestamp".to_string())?;
    let sig = v1_sig.ok_or_else(|| "missing v1 signature".to_string())?;
    if (now_unix - ts).abs() > WEBHOOK_TOLERANCE_SECS {
        return Err("webhook signature timestamp outside tolerance window".to_string());
    }

    let mut mac =
        HmacSha256::new_from_slice(secret.as_bytes()).map_err(|e| format!("hmac init: {e}"))?;
    mac.update(ts.to_string().as_bytes());
    mac.update(b".");
    mac.update(body);
    mac.verify_slice(&sig)
        .map_err(|_| "invalid webhook signature".to_string())
}

pub fn process_webhook_event(
    provider: &LocalEntitlementProvider,
    config: &CommercialConfig,
    event: &BillingWebhookEvent,
    now_unix: i64,
) -> Result<WebhookOutcome, String> {
    if event.event_id.trim().is_empty() || event.receipt_ref.trim().is_empty() {
        return Err("event_id and receipt_ref are required".to_string());
    }
    let channel = if event.provider.trim().is_empty() {
        "web-webhook"
    } else {
        event.provider.trim()
    };

    match event.event_type.as_str() {
        "purchase.succeeded" | "subscription.renewed" => {
            let plan_code = normalize_plan_code(&event.plan_code, event.expires_at);
            let product_id = if event.product_id.trim().is_empty() {
                default_product_id_for_plan(&plan_code).to_string()
            } else {
                event.product_id.trim().to_string()
            };
            let purchased_at = event.purchased_at.unwrap_or(now_unix);
            let auto_renew = event
                .auto_renew
                .unwrap_or_else(|| plan_code == "pro_annual");
            let applied = provider
                .activate_grant(&PurchaseGrant {
                    provider: channel.to_string(),
                    plan_code: plan_code.clone(),
                    product_id: product_id.clone(),
                    receipt_ref: event.receipt_ref.trim().to_string(),
                    purchased_at,
                    expires_at: event.expires_at,
                    auto_renew,
                    event_id: Some(event.event_id.trim().to_string()),
                    note: if event.event_type == "subscription.renewed" {
                        "订阅自动续期成功".to_string()
                    } else {
                        "订单支付成功激活 Pro".to_string()
                    },
                })
                .map_err(|e| format!("activate webhook grant: {e}"))?;

            let license_key = if applied {
                config.license_signing_key_hex.as_deref().and_then(|skey| {
                    let payload = LicensePayload {
                        plan_code: plan_code.clone(),
                        product_id: product_id.clone(),
                        order_id: event.receipt_ref.trim().to_string(),
                        issued_at: purchased_at,
                        expires_at: event.expires_at,
                        holder: event.holder.clone(),
                    };
                    issue_license(skey, &payload).ok()
                })
            } else {
                None
            };

            let snap = provider.snapshot_at(now_unix);
            Ok(WebhookOutcome {
                ok: true,
                duplicate: !applied,
                action: if applied {
                    "activated".to_string()
                } else {
                    "duplicate".to_string()
                },
                tier: snap.tier.as_str().to_string(),
                status: snap.status.as_str().to_string(),
                license_key,
            })
        }
        "subscription.expired" => {
            let reason = if event.reason.trim().is_empty() {
                "订阅到期未续费".to_string()
            } else {
                event.reason.trim().to_string()
            };
            let applied = provider
                .mark_expired(
                    channel,
                    &event.receipt_ref,
                    event.expires_at,
                    &reason,
                    Some(event.event_id.trim()),
                )
                .map_err(|e| format!("expire webhook grant: {e}"))?;
            let snap = provider.snapshot_at(now_unix);
            Ok(WebhookOutcome {
                ok: true,
                duplicate: !applied,
                action: if applied {
                    "expired".to_string()
                } else {
                    "duplicate".to_string()
                },
                tier: snap.tier.as_str().to_string(),
                status: snap.status.as_str().to_string(),
                license_key: None,
            })
        }
        "purchase.refunded" => {
            let reason = if event.reason.trim().is_empty() {
                "订单已退款，权益撤销".to_string()
            } else {
                event.reason.trim().to_string()
            };
            let applied = provider
                .revoke_entitlement(
                    channel,
                    &event.receipt_ref,
                    &reason,
                    Some(event.event_id.trim()),
                )
                .map_err(|e| format!("revoke webhook grant: {e}"))?;
            let snap = provider.snapshot_at(now_unix);
            Ok(WebhookOutcome {
                ok: true,
                duplicate: !applied,
                action: if applied {
                    "revoked".to_string()
                } else {
                    "duplicate".to_string()
                },
                tier: snap.tier.as_str().to_string(),
                status: snap.status.as_str().to_string(),
                license_key: None,
            })
        }
        other => Err(format!("unsupported event_type: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::account_store::SqliteAccountRepository;
    use crate::license::encode_hex;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn sign_v1(secret: &str, ts: i64, body: &[u8]) -> String {
        let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(ts.to_string().as_bytes());
        mac.update(b".");
        mac.update(body);
        format!("t={ts},v1={}", encode_hex(&mac.finalize().into_bytes()))
    }

    fn sign_sha256(secret: &str, body: &[u8]) -> String {
        let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(body);
        format!("sha256={}", encode_hex(&mac.finalize().into_bytes()))
    }

    fn temp_repo(tag: &str) -> (PathBuf, SqliteAccountRepository) {
        static NEXT_ID: AtomicU64 = AtomicU64::new(1);
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("mbti-billing-test-{tag}-{id}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let db = dir.join("mbti.sqlite3");
        let repo = SqliteAccountRepository::new(db);
        repo.initialize().unwrap();
        (dir, repo)
    }

    #[test]
    fn webhook_signature_accepts_v1_and_sha256_and_blocks_replay_and_tampering() {
        let secret = "whsec_unit_test_secret";
        let now = 1_750_000_000;
        let body = br#"{"event_id":"ev_1","event_type":"purchase.succeeded"}"#;

        let v1_header = sign_v1(secret, now - 120, body);
        assert!(verify_webhook_signature(secret, &v1_header, body, now).is_ok());

        let sha_header = sign_sha256(secret, body);
        assert!(verify_webhook_signature(secret, &sha_header, body, now).is_ok());

        // Replay outside +-300s window
        let expired_v1 = sign_v1(secret, now - 301, body);
        assert!(verify_webhook_signature(secret, &expired_v1, body, now).is_err());
        let future_v1 = sign_v1(secret, now + 301, body);
        assert!(verify_webhook_signature(secret, &future_v1, body, now).is_err());

        // Tampered body or empty secret
        assert!(
            verify_webhook_signature(secret, &v1_header, br#"{"tampered":true}"#, now).is_err()
        );
        assert!(verify_webhook_signature("", &v1_header, body, now).is_err());
    }

    #[test]
    fn webhook_rejects_unknown_event_type() {
        let (dir, repo) = temp_repo("unknown-evt");
        let provider = LocalEntitlementProvider::with_config(repo, CommercialConfig::default());
        let event = BillingWebhookEvent {
            event_id: "ev_unknown".to_string(),
            event_type: "invoice.voided".to_string(),
            provider: "web-webhook".to_string(),
            plan_code: "pro_annual".to_string(),
            product_id: String::new(),
            receipt_ref: "REC-01".to_string(),
            purchased_at: None,
            expires_at: None,
            auto_renew: None,
            holder: String::new(),
            reason: String::new(),
        };
        assert!(process_webhook_event(
            &provider,
            &CommercialConfig::default(),
            &event,
            1_750_000_000
        )
        .is_err());
        let _ = std::fs::remove_dir_all(dir);
    }
}
