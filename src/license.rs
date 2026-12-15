use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};

pub const LICENSE_PREFIX: &str = "MBTI-PRO-";
pub const ENTITLEMENT_TOKEN_PREFIX: &str = "MBTI-ENT-";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LicensePayload {
    pub sku_code: String,
    pub grant_days: i64,
    pub order_id: String,
    pub issued_at: i64,
    #[serde(default)]
    pub redeem_before: Option<i64>,
    #[serde(default)]
    pub holder: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedEntitlementPayload {
    pub user_id: String,
    pub phone_masked: String,
    pub plan_code: String,
    pub access_expires_at: Option<i64>,
    pub issued_at: i64,
    pub valid_until: i64,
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
            Self::UnconfiguredKey => "当前端尚未配置授权公钥，暂时无法校验兑换码。",
            Self::Expired { .. } => "该兑换码已超过有效兑换截止期。",
            Self::InvalidFormat | Self::InvalidSignature | Self::InvalidPayload(_) => {
                "兑换码格式无效或签名未通过校验，请核对完整兑换码后重试。"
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

fn sign_prefixed_json<T: Serialize>(
    prefix: &str,
    signing_key_hex: &str,
    payload: &T,
) -> Result<String, String> {
    let key_bytes = decode_hex_32(signing_key_hex)?;
    let signing = SigningKey::from_bytes(&key_bytes);
    let json = serde_json::to_vec(payload).map_err(|e| format!("serialize payload: {e}"))?;
    let body_b64 = URL_SAFE_NO_PAD.encode(json);
    let sig: Signature = signing.sign(body_b64.as_bytes());
    let sig_b64 = URL_SAFE_NO_PAD.encode(sig.to_bytes());
    Ok(format!("{prefix}{body_b64}.{sig_b64}"))
}

fn verify_prefixed_json<T: for<'de> Deserialize<'de>>(
    prefix: &str,
    verifying_key_hex: &str,
    token: &str,
) -> Result<T, LicenseError> {
    let trimmed_key = verifying_key_hex.trim();
    if trimmed_key.is_empty() {
        return Err(LicenseError::UnconfiguredKey);
    }
    let key_bytes = decode_hex_32(trimmed_key).map_err(|_| LicenseError::UnconfiguredKey)?;
    let verifying =
        VerifyingKey::from_bytes(&key_bytes).map_err(|_| LicenseError::UnconfiguredKey)?;

    let compact: String = token.chars().filter(|c| !c.is_whitespace()).collect();
    let rest = compact
        .strip_prefix(prefix)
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
    serde_json::from_slice::<T>(&payload_bytes)
        .map_err(|e| LicenseError::InvalidPayload(e.to_string()))
}

pub fn issue_license(signing_key_hex: &str, payload: &LicensePayload) -> Result<String, String> {
    validate_payload(payload)?;
    sign_prefixed_json(LICENSE_PREFIX, signing_key_hex, payload)
}

pub fn verify_license(
    verifying_key_hex: &str,
    token: &str,
    now_unix: i64,
) -> Result<LicensePayload, LicenseError> {
    let payload: LicensePayload = verify_prefixed_json(LICENSE_PREFIX, verifying_key_hex, token)?;
    validate_payload(&payload).map_err(LicenseError::InvalidPayload)?;
    if let Some(exp) = payload.redeem_before {
        if now_unix >= exp {
            return Err(LicenseError::Expired { expires_at: exp });
        }
    }
    Ok(payload)
}

pub fn sign_entitlement_token(
    signing_key_hex: &str,
    payload: &SignedEntitlementPayload,
) -> Result<String, String> {
    sign_prefixed_json(ENTITLEMENT_TOKEN_PREFIX, signing_key_hex, payload)
}

pub fn verify_entitlement_token(
    verifying_key_hex: &str,
    token: &str,
    now_unix: i64,
) -> Result<SignedEntitlementPayload, LicenseError> {
    let payload: SignedEntitlementPayload =
        verify_prefixed_json(ENTITLEMENT_TOKEN_PREFIX, verifying_key_hex, token)?;
    if now_unix >= payload.valid_until {
        return Err(LicenseError::Expired {
            expires_at: payload.valid_until,
        });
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
    if !(1..=3650).contains(&payload.grant_days) {
        return Err("grant_days must be within 1..=3650".to_string());
    }
    if let Some(exp) = payload.redeem_before {
        if exp <= payload.issued_at {
            return Err("redeem_before must be greater than issued_at".to_string());
        }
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
    if !trimmed.len().is_multiple_of(2) {
        return Err("hex string length must be even".to_string());
    }
    let bytes = trimmed.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.as_chunks::<2>().0 {
        let hi = hex_nibble(pair[0]).ok_or_else(|| "invalid hex character".to_string())?;
        let lo = hex_nibble(pair[1]).ok_or_else(|| "invalid hex character".to_string())?;
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

fn decode_hex_32(raw: &str) -> Result<[u8; 32], String> {
    let bytes = decode_hex(raw)?;
    bytes
        .try_into()
        .map_err(|_| "expected 32-byte (64-hex-char) Ed25519 key".to_string())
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
    use crate::entitlement::SKU_PASS_365D;

    #[test]
    fn license_roundtrip_and_tamper_expiry_guards() {
        let (skey, pkey) = generate_keypair().unwrap();
        let now = 1_750_000_000;
        let payload = LicensePayload {
            sku_code: SKU_PASS_365D.to_string(),
            grant_days: 365,
            order_id: "ORD-2026-0001".to_string(),
            issued_at: now,
            redeem_before: Some(now + 86_400),
            holder: "Tester".to_string(),
        };
        let token = issue_license(&skey, &payload).unwrap();
        assert!(token.starts_with(LICENSE_PREFIX));

        let verified = verify_license(&pkey, &format!(" {token}\n"), now + 100).unwrap();
        assert_eq!(verified, payload);

        let expired = verify_license(&pkey, &token, now + 86_400);
        assert!(matches!(expired, Err(LicenseError::Expired { .. })));

        // Tamper signature / payload
        let mut tampered = token.clone();
        let last = tampered.pop().unwrap();
        tampered.push(if last == 'A' { 'B' } else { 'A' });
        assert!(matches!(
            verify_license(&pkey, &tampered, now + 100),
            Err(LicenseError::InvalidSignature)
        ));
    }

    #[test]
    fn entitlement_token_roundtrip_and_expiry() {
        let (skey, pkey) = generate_keypair().unwrap();
        let now = 1_750_000_000;
        let ent = SignedEntitlementPayload {
            user_id: "usr_123".to_string(),
            phone_masked: "138****8000".to_string(),
            plan_code: SKU_PASS_365D.to_string(),
            access_expires_at: Some(now + 365 * 86_400),
            issued_at: now,
            valid_until: now + 7 * 86_400,
        };
        let tok = sign_entitlement_token(&skey, &ent).unwrap();
        assert!(verify_entitlement_token(&pkey, &tok, now + 60).is_ok());
        assert!(matches!(
            verify_entitlement_token(&pkey, &tok, now + 7 * 86_400),
            Err(LicenseError::Expired { .. })
        ));
    }
}
