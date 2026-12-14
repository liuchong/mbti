use crate::entitlement::{default_product_id_for_plan, normalize_plan_code, PurchaseGrant};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};

pub const LICENSE_PREFIX: &str = "MBTI-PRO-";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LicensePayload {
    pub plan_code: String,
    pub product_id: String,
    pub order_id: String,
    pub issued_at: i64,
    pub expires_at: Option<i64>,
    #[serde(default)]
    pub holder: String,
}

impl LicensePayload {
    pub fn to_purchase_grant(&self) -> PurchaseGrant {
        let plan_code = normalize_plan_code(&self.plan_code, self.expires_at);
        let product_id = if self.product_id.trim().is_empty() {
            default_product_id_for_plan(&plan_code).to_string()
        } else {
            self.product_id.clone()
        };
        PurchaseGrant {
            provider: "license-key".to_string(),
            plan_code,
            product_id,
            receipt_ref: self.order_id.clone(),
            purchased_at: self.issued_at,
            expires_at: self.expires_at,
            auto_renew: false,
            event_id: Some(format!("license:{}", self.order_id)),
            note: if self.holder.trim().is_empty() {
                "通过离线签名授权码激活".to_string()
            } else {
                format!("通过离线签名授权码激活（{}）", self.holder.trim())
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LicenseError {
    UnconfiguredKey,
    InvalidFormat,
    InvalidSignature,
    InvalidPayload(String),
    Expired { expires_at: i64 },
}

impl LicenseError {
    pub fn query_code(&self) -> &'static str {
        match self {
            Self::UnconfiguredKey => "unconfigured_pubkey",
            Self::Expired { .. } => "expired_key",
            Self::InvalidFormat | Self::InvalidSignature | Self::InvalidPayload(_) => "invalid_key",
        }
    }

    pub fn message(&self) -> &'static str {
        match self {
            Self::UnconfiguredKey => "当前客户端尚未配置授权公钥，暂时无法校验离线授权码。",
            Self::Expired { .. } => "该授权码已超过有效期限，请续费或使用新的有效授权码。",
            Self::InvalidFormat | Self::InvalidSignature | Self::InvalidPayload(_) => {
                "授权码格式无效或签名未通过校验，请核对完整授权码后重试。"
            }
        }
    }
}

pub fn generate_keypair() -> Result<(String, String), String> {
    let mut seed = [0u8; 32];
    getrandom::getrandom(&mut seed).map_err(|e| format!("generate random seed: {e}"))?;
    let signing = SigningKey::from_bytes(&seed);
    let verifying = signing.verifying_key();
    Ok((
        encode_hex(&signing.to_bytes()),
        encode_hex(verifying.as_bytes()),
    ))
}

pub fn issue_license(signing_key_hex: &str, payload: &LicensePayload) -> Result<String, String> {
    let key_bytes = decode_hex_32(signing_key_hex)?;
    validate_payload(payload)?;
    let signing = SigningKey::from_bytes(&key_bytes);
    let json = serde_json::to_vec(payload).map_err(|e| format!("serialize license: {e}"))?;
    let body_b64 = URL_SAFE_NO_PAD.encode(json);
    let sig: Signature = signing.sign(body_b64.as_bytes());
    let sig_b64 = URL_SAFE_NO_PAD.encode(sig.to_bytes());
    Ok(format!("{LICENSE_PREFIX}{body_b64}.{sig_b64}"))
}

pub fn verify_license(
    verifying_key_hex: &str,
    token: &str,
    now_unix: i64,
) -> Result<LicensePayload, LicenseError> {
    let trimmed_key = verifying_key_hex.trim();
    if trimmed_key.is_empty() {
        return Err(LicenseError::UnconfiguredKey);
    }
    let key_bytes = decode_hex_32(trimmed_key).map_err(|_| LicenseError::UnconfiguredKey)?;
    let verifying =
        VerifyingKey::from_bytes(&key_bytes).map_err(|_| LicenseError::UnconfiguredKey)?;

    let compact: String = token.chars().filter(|c| !c.is_whitespace()).collect();
    let rest = compact
        .strip_prefix(LICENSE_PREFIX)
        .ok_or(LicenseError::InvalidFormat)?;
    let (body_b64, sig_b64) = rest.split_once('.').ok_or(LicenseError::InvalidFormat)?;
    if body_b64.is_empty() || sig_b64.is_empty() || sig_b64.contains('.') {
        return Err(LicenseError::InvalidFormat);
    }

    let sig_raw = URL_SAFE_NO_PAD
        .decode(sig_b64)
        .map_err(|_| LicenseError::InvalidFormat)?;
    let sig_arr: [u8; 64] = sig_raw
        .try_into()
        .map_err(|_| LicenseError::InvalidFormat)?;
    let signature = Signature::from_bytes(&sig_arr);

    verifying
        .verify_strict(body_b64.as_bytes(), &signature)
        .map_err(|_| LicenseError::InvalidSignature)?;

    let payload_bytes = URL_SAFE_NO_PAD
        .decode(body_b64)
        .map_err(|_| LicenseError::InvalidFormat)?;
    let payload: LicensePayload = serde_json::from_slice(&payload_bytes)
        .map_err(|e| LicenseError::InvalidPayload(e.to_string()))?;
    validate_payload(&payload).map_err(LicenseError::InvalidPayload)?;

    if let Some(exp) = payload.expires_at {
        if now_unix >= exp {
            return Err(LicenseError::Expired { expires_at: exp });
        }
    }
    Ok(payload)
}

fn validate_payload(payload: &LicensePayload) -> Result<(), String> {
    if payload.order_id.trim().is_empty() || payload.order_id.len() > 96 {
        return Err("order_id must be 1..=96 characters".to_string());
    }
    if payload.issued_at <= 0 {
        return Err("issued_at must be positive".to_string());
    }
    match payload.plan_code.as_str() {
        "pro_annual" => {
            let exp = payload
                .expires_at
                .ok_or_else(|| "pro_annual requires expires_at".to_string())?;
            if exp <= payload.issued_at {
                return Err("expires_at must be greater than issued_at".to_string());
            }
        }
        "pro_lifetime" => {
            if payload.expires_at.is_some() {
                return Err("pro_lifetime must not carry expires_at".to_string());
            }
        }
        other => return Err(format!("unsupported plan_code: {other}")),
    }
    Ok(())
}

pub fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

pub fn decode_hex(raw: &str) -> Result<Vec<u8>, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || !trimmed.len().is_multiple_of(2) {
        return Err("hex string must have even non-zero length".to_string());
    }
    let bytes = trimmed.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.as_chunks::<2>().0 {
        let hi = hex_nibble(pair[0]).ok_or_else(|| "invalid hex digit".to_string())?;
        let lo = hex_nibble(pair[1]).ok_or_else(|| "invalid hex digit".to_string())?;
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

fn decode_hex_32(raw: &str) -> Result<[u8; 32], String> {
    let bytes = decode_hex(raw)?;
    bytes
        .try_into()
        .map_err(|_| "expected 32-byte (64-hex-char) ed25519 key".to_string())
}

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entitlement::{PRODUCT_ID_PRO_ANNUAL, PRODUCT_ID_PRO_LIFETIME};

    #[test]
    fn license_rejects_malformed_tampered_and_boundary_expired_tokens() {
        let (sk, pk) = generate_keypair().expect("keygen");
        let (_, other_pk) = generate_keypair().expect("keygen2");
        let now = 1_750_000_000;

        let annual = LicensePayload {
            plan_code: "pro_annual".to_string(),
            product_id: PRODUCT_ID_PRO_ANNUAL.to_string(),
            order_id: "ORD-TEST-01".to_string(),
            issued_at: now - 100,
            expires_at: Some(now + 1000),
            holder: "tester".to_string(),
        };
        let token = issue_license(&sk, &annual).expect("issue annual");

        // Boundary: now == expires_at - 1 succeeds; now == expires_at fails as Expired
        assert!(verify_license(&pk, &token, now + 999).is_ok());
        assert_eq!(
            verify_license(&pk, &token, now + 1000),
            Err(LicenseError::Expired {
                expires_at: now + 1000
            })
        );

        // Wrong pubkey & unconfigured pubkey
        assert_eq!(
            verify_license("", &token, now),
            Err(LicenseError::UnconfiguredKey)
        );
        assert_eq!(
            verify_license(&other_pk, &token, now),
            Err(LicenseError::InvalidSignature)
        );

        // Malformed tokens & truncated signature
        assert_eq!(
            verify_license(&pk, "WRONG-abc.def", now),
            Err(LicenseError::InvalidFormat)
        );
        assert_eq!(
            verify_license(&pk, "MBTI-PRO-nodot", now),
            Err(LicenseError::InvalidFormat)
        );
        assert_eq!(
            verify_license(&pk, "MBTI-PRO-YWJj.!!!", now),
            Err(LicenseError::InvalidFormat)
        );
        assert_eq!(
            verify_license(&pk, "MBTI-PRO-YWJj.AQID", now),
            Err(LicenseError::InvalidFormat)
        );

        // Invalid payload rules on issue
        let annual_no_exp = LicensePayload {
            expires_at: None,
            ..annual.clone()
        };
        assert!(issue_license(&sk, &annual_no_exp).is_err());

        let lifetime_with_exp = LicensePayload {
            plan_code: "pro_lifetime".to_string(),
            product_id: PRODUCT_ID_PRO_LIFETIME.to_string(),
            expires_at: Some(now + 1000),
            ..annual
        };
        assert!(issue_license(&sk, &lifetime_with_exp).is_err());

        // Tampered payload body rejected by signature check
        let mut flipped = token.clone();
        let last = flipped.pop().unwrap_or('A');
        flipped.push(if last == 'A' { 'B' } else { 'A' });
        assert!(matches!(
            verify_license(&pk, &flipped, now),
            Err(LicenseError::InvalidSignature | LicenseError::InvalidFormat)
        ));
    }
}
