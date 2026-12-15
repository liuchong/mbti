use crate::auth::{build_entitlement_dto, CloudEntitlementSummaryDto};
use crate::cloud_store::{CloudUser, SqliteCloudRepository};
#[cfg(test)]
use crate::entitlement::SKU_PASS_30D;
use crate::entitlement::{
    amount_fen_for_sku, duration_days_for_sku, is_valid_pass_sku, sku_for_product_id,
    CommercialConfig, SKU_PASS_365D,
};
use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine as _;
use p256::ecdsa::{
    signature::Verifier as EcVerifier, Signature as P256Signature, VerifyingKey as P256VerifyingKey,
};
use qrcode::render::svg;
use qrcode::QrCode;
use rsa::pkcs1::{DecodeRsaPrivateKey, DecodeRsaPublicKey};
use rsa::pkcs1v15::{
    Signature as RsaSignature, SigningKey as RsaSigningKey, VerifyingKey as RsaVerifyingKey,
};
use rsa::pkcs8::{DecodePrivateKey, DecodePublicKey};
use rsa::signature::{RandomizedSigner, SignatureEncoding};
use rsa::{RsaPrivateKey, RsaPublicKey};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CreateOrderResponse {
    pub order_no: String,
    pub sku_code: String,
    pub quantity: i64,
    pub grant_days: i64,
    pub amount_fen: i64,
    pub amount_yuan: String,
    pub channel: String,
    pub status: String,
    pub expires_at: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pay_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_string: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qr_svg: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_url: Option<String>,
    pub sandbox_available: bool,
    pub notice: String,
}

#[derive(Debug)]
pub struct PaymentError {
    pub status: &'static str,
    pub code: &'static str,
    pub message: String,
}

impl PaymentError {
    pub fn bad_request(code: &'static str, msg: impl Into<String>) -> Self {
        Self {
            status: "400 Bad Request",
            code,
            message: msg.into(),
        }
    }

    pub fn forbidden(code: &'static str, msg: impl Into<String>) -> Self {
        Self {
            status: "403 Forbidden",
            code,
            message: msg.into(),
        }
    }

    pub fn conflict(code: &'static str, msg: impl Into<String>) -> Self {
        Self {
            status: "409 Conflict",
            code,
            message: msg.into(),
        }
    }

    pub fn not_found(code: &'static str, msg: impl Into<String>) -> Self {
        Self {
            status: "404 Not Found",
            code,
            message: msg.into(),
        }
    }

    pub fn internal(msg: impl Into<String>) -> Self {
        Self {
            status: "500 Internal Server Error",
            code: "INTERNAL_ERROR",
            message: msg.into(),
        }
    }
}

pub fn format_fen_to_yuan(fen: i64) -> String {
    let sign = if fen < 0 { "-" } else { "" };
    let abs = fen.abs();
    format!("{sign}{}.{:02}", abs / 100, abs % 100)
}

pub fn render_qr_svg(content: &str) -> Result<String, String> {
    let code = QrCode::new(content.as_bytes()).map_err(|e| format!("qr encode: {e}"))?;
    let svg_xml = code
        .render::<svg::Color>()
        .min_dimensions(200, 200)
        .dark_color(svg::Color("#111827"))
        .light_color(svg::Color("#ffffff"))
        .build();
    Ok(svg_xml)
}

pub fn is_allowed_web_android_channel(channel: &str) -> bool {
    matches!(
        channel.trim(),
        "alipay_page"
            | "alipay_wap"
            | "alipay_app"
            | "wechat_native"
            | "wechat_h5"
            | "wechat_jsapi"
            | "wechat_app"
            | "sandbox"
    )
}

#[allow(clippy::too_many_arguments)]
pub fn create_order_for_user(
    store: &SqliteCloudRepository,
    config: &CommercialConfig,
    user: &CloudUser,
    sku_code: &str,
    quantity: i64,
    channel: &str,
    client_ip: &str,
    now_unix: i64,
) -> Result<CreateOrderResponse, PaymentError> {
    if !is_valid_pass_sku(sku_code) {
        return Err(PaymentError::bad_request(
            "INVALID_SKU",
            "不支持的商品规格。",
        ));
    }
    if !(1..=12).contains(&quantity) {
        return Err(PaymentError::bad_request(
            "INVALID_QUANTITY",
            "单笔订单购买份数需在 1 到 12 份之间。",
        ));
    }
    let ch = channel.trim();
    if !is_allowed_web_android_channel(ch) {
        return Err(PaymentError::bad_request(
            "INVALID_CHANNEL",
            "不支持的支付渠道（仅支持支付宝、微信支付或沙箱调试）。",
        ));
    }
    if ch == "sandbox" && !config.pay_sandbox {
        return Err(PaymentError::forbidden(
            "SANDBOX_DISABLED",
            "当前服务未开启沙箱模拟支付。",
        ));
    }

    let amount_fen = amount_fen_for_sku(sku_code, quantity)
        .ok_or_else(|| PaymentError::bad_request("INVALID_SKU", "无法计算订单金额。"))?;
    let order = store
        .create_payment_order(
            &user.id, sku_code, quantity, amount_fen, ch, client_ip, now_unix,
        )
        .map_err(|e| PaymentError::internal(e.to_string()))?;

    let amount_yuan = format_fen_to_yuan(amount_fen);
    let subject = match sku_code {
        SKU_PASS_365D => format!("MBTI Pro 365 天使用权 ×{quantity}"),
        _ => format!("MBTI Pro 30 天使用权 ×{quantity}"),
    };

    let mut pay_url = None;
    let mut order_string = None;
    let mut qr_svg = None;
    let mut code_url = None;
    let notice;

    if ch.starts_with("alipay") {
        if let (Some(app_id), Some(priv_pem)) = (
            config.alipay_app_id.as_deref(),
            config.alipay_private_key_pem.as_deref(),
        ) {
            let notify_url = config
                .public_base_url
                .as_deref()
                .map(|b| format!("{b}/api/pay/alipay/notify"))
                .unwrap_or_default();
            let return_url = config
                .public_base_url
                .as_deref()
                .map(|b| format!("{b}/pro?paid_order={}", order.order_no))
                .unwrap_or_default();
            let signed_query = build_alipay_signed_query(
                app_id,
                priv_pem,
                ch,
                &order.order_no,
                &amount_yuan,
                &subject,
                &notify_url,
                &return_url,
                now_unix,
            )
            .map_err(PaymentError::internal)?;
            if ch == "alipay_app" {
                order_string = Some(signed_query);
                notice = "已生成支付宝官方 App 支付签名参数。".to_string();
            } else {
                let gateway = format!("https://openapi.alipay.com/gateway.do?{signed_query}");
                pay_url = Some(gateway.clone());
                if ch == "alipay_page" {
                    qr_svg = render_qr_svg(&gateway).ok();
                }
                notice = "请使用支付宝扫码或前往支付宝收银台完成付款。".to_string();
            }
        } else if config.pay_sandbox {
            let demo = format!(
                "alipay://sandbox/pay?out_trade_no={}&amount={amount_yuan}",
                order.order_no
            );
            qr_svg = render_qr_svg(&demo).ok();
            code_url = Some(demo.clone());
            order_string = Some(demo);
            notice = "沙箱模式已就绪：未配置真实支付宝商户私钥，可点击下方模拟支付验证完整入账。"
                .to_string();
        } else {
            return Err(PaymentError::bad_request(
                "ALIPAY_NOT_CONFIGURED",
                "管理员尚未配置支付宝开放平台商户 AppID 与私钥，暂时无法发起支付宝收款。",
            ));
        }
    } else if ch.starts_with("wechat") {
        if config.pay_sandbox
            && (config.wechat_mch_id.is_none() || config.wechat_private_key_pem.is_none())
        {
            let demo = format!("weixin://wxpay/bizpayurl?pr=SANDBOX_{}", order.order_no);
            code_url = Some(demo.clone());
            qr_svg = render_qr_svg(&demo).ok();
            notice = "沙箱模式已就绪：未配置真实微信商户证书，可点击下方模拟支付验证完整入账。"
                .to_string();
        } else if let (Some(app_id), Some(mch_id), Some(serial_no), Some(priv_pem)) = (
            config.wechat_app_id.as_deref(),
            config.wechat_mch_id.as_deref(),
            config.wechat_serial_no.as_deref(),
            config.wechat_private_key_pem.as_deref(),
        ) {
            let notify_url = config
                .public_base_url
                .as_deref()
                .map(|b| format!("{b}/api/pay/wechat/notify"))
                .ok_or_else(|| {
                    PaymentError::bad_request(
                        "PUBLIC_URL_REQUIRED",
                        "发起真实微信支付前需配置公网回调基址 MBTI_PUBLIC_BASE_URL。",
                    )
                })?;
            let prepay_res = call_wechat_v3_unified_order(
                app_id,
                mch_id,
                serial_no,
                priv_pem,
                ch,
                &order.order_no,
                amount_fen,
                &subject,
                &notify_url,
                client_ip,
                now_unix,
            )
            .map_err(PaymentError::internal)?;
            if let Some(cu) = prepay_res.code_url {
                qr_svg = render_qr_svg(&cu).ok();
                code_url = Some(cu);
            }
            pay_url = prepay_res.h5_url;
            order_string = prepay_res.app_params_json;
            notice = "请使用微信扫一扫或调起微信客户端完成支付，付款后自动延长 Pro 使用期限。"
                .to_string();
        } else {
            return Err(PaymentError::bad_request(
                "WECHAT_NOT_CONFIGURED",
                "管理员尚未配置微信支付 V3 商户号与证书私钥，暂时无法发起微信收款。",
            ));
        }
    } else {
        let demo = format!("sandbox://order/{}", order.order_no);
        qr_svg = render_qr_svg(&demo).ok();
        code_url = Some(demo);
        notice = "已创建沙箱测试订单，可立即模拟付款成功与叠加时长。".to_string();
    }

    Ok(CreateOrderResponse {
        order_no: order.order_no,
        sku_code: order.sku_code.clone(),
        quantity: order.quantity,
        grant_days: duration_days_for_sku(&order.sku_code).unwrap_or(0) * order.quantity,
        amount_fen: order.amount_fen,
        amount_yuan,
        channel: order.channel,
        status: order.status,
        expires_at: order.expires_at,
        pay_url,
        order_string,
        qr_svg,
        code_url,
        sandbox_available: config.pay_sandbox,
        notice,
    })
}

fn parse_rsa_private_key(pem_str: &str) -> Result<RsaPrivateKey, String> {
    let trimmed = pem_str.replace("\\n", "\n");
    if let Ok(k) = RsaPrivateKey::from_pkcs8_pem(&trimmed) {
        return Ok(k);
    }
    RsaPrivateKey::from_pkcs1_pem(&trimmed).map_err(|e| format!("invalid RSA private key PEM: {e}"))
}

fn parse_rsa_public_key(pem_str: &str) -> Result<RsaPublicKey, String> {
    let trimmed = pem_str.replace("\\n", "\n");
    if let Ok(k) = RsaPublicKey::from_public_key_pem(&trimmed) {
        return Ok(k);
    }
    RsaPublicKey::from_pkcs1_pem(&trimmed).map_err(|e| format!("invalid RSA public key PEM: {e}"))
}

pub fn sign_rsa_sha256_base64(private_key_pem: &str, message: &[u8]) -> Result<String, String> {
    let key = parse_rsa_private_key(private_key_pem)?;
    let signing_key = RsaSigningKey::<Sha256>::new(key);
    let mut rng = rand_core::OsRng;
    let sig = signing_key.sign_with_rng(&mut rng, message);
    Ok(STANDARD.encode(sig.to_bytes()))
}

pub fn verify_rsa_sha256_base64(
    public_key_pem: &str,
    message: &[u8],
    sig_b64: &str,
) -> Result<(), String> {
    let pub_key = parse_rsa_public_key(public_key_pem)?;
    let verifying_key = RsaVerifyingKey::<Sha256>::new(pub_key);
    let raw = STANDARD
        .decode(sig_b64.trim())
        .map_err(|_| "invalid base64 signature".to_string())?;
    let sig = RsaSignature::try_from(raw.as_slice())
        .map_err(|_| "invalid RSA signature length".to_string())?;
    verifying_key
        .verify(message, &sig)
        .map_err(|_| "RSA2 signature verification failed".to_string())
}

#[allow(clippy::too_many_arguments)]
fn build_alipay_signed_query(
    app_id: &str,
    private_key_pem: &str,
    channel: &str,
    order_no: &str,
    total_amount_yuan: &str,
    subject: &str,
    notify_url: &str,
    return_url: &str,
    now_unix: i64,
) -> Result<String, String> {
    let (method, product_code) = match channel {
        "alipay_app" => ("alipay.trade.app.pay", "QUICK_MSECURITY_PAY"),
        "alipay_wap" => ("alipay.trade.wap.pay", "QUICK_WAP_WAY"),
        _ => ("alipay.trade.page.pay", "FAST_INSTANT_TRADE_PAY"),
    };
    let biz_content = serde_json::json!({
        "out_trade_no": order_no,
        "product_code": product_code,
        "total_amount": total_amount_yuan,
        "subject": subject,
    })
    .to_string();

    let mut params = BTreeMap::new();
    params.insert("app_id", app_id.to_string());
    params.insert("biz_content", biz_content);
    params.insert("charset", "utf-8".to_string());
    params.insert("format", "JSON".to_string());
    params.insert("method", method.to_string());
    if !notify_url.is_empty() {
        params.insert("notify_url", notify_url.to_string());
    }
    if !return_url.is_empty() && channel != "alipay_app" {
        params.insert("return_url", return_url.to_string());
    }
    params.insert("sign_type", "RSA2".to_string());
    params.insert("timestamp", format_cn_datetime(now_unix));
    params.insert("version", "1.0".to_string());

    let content_to_sign = params
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("&");
    let sign = sign_rsa_sha256_base64(private_key_pem, content_to_sign.as_bytes())?;
    let mut query = params
        .iter()
        .map(|(k, v)| format!("{k}={}", url_encode(v)))
        .collect::<Vec<_>>()
        .join("&");
    query.push_str("&sign=");
    query.push_str(&url_encode(&sign));
    Ok(query)
}

pub fn verify_alipay_notify_and_settle(
    store: &SqliteCloudRepository,
    config: &CommercialConfig,
    fields: &BTreeMap<String, String>,
    now_unix: i64,
) -> Result<&'static str, PaymentError> {
    let pub_pem = config
        .alipay_public_key_pem
        .as_deref()
        .ok_or_else(|| PaymentError::bad_request("ALIPAY_NOT_CONFIGURED", "未配置支付宝公钥"))?;
    let sign = fields
        .get("sign")
        .ok_or_else(|| PaymentError::bad_request("MISSING_SIGN", "缺少签名字段"))?;

    let mut sorted = BTreeMap::new();
    for (k, v) in fields {
        if k != "sign" && k != "sign_type" && !v.is_empty() {
            sorted.insert(k.as_str(), v.as_str());
        }
    }
    let unsigned = sorted
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("&");
    verify_rsa_sha256_base64(pub_pem, unsigned.as_bytes(), sign)
        .map_err(|msg| PaymentError::forbidden("INVALID_ALIPAY_SIGN", msg))?;

    if let Some(expected_app) = config.alipay_app_id.as_deref() {
        let got_app = fields.get("app_id").map(String::as_str).unwrap_or("");
        if got_app != expected_app {
            return Err(PaymentError::forbidden("APP_ID_MISMATCH", "app_id 不匹配"));
        }
    }

    let order_no = fields.get("out_trade_no").map(String::as_str).unwrap_or("");
    let trade_no = fields.get("trade_no").map(String::as_str).unwrap_or("");
    let trade_status = fields.get("trade_status").map(String::as_str).unwrap_or("");
    let total_amount = fields.get("total_amount").map(String::as_str).unwrap_or("");

    let order = store
        .get_payment_order(order_no)
        .map_err(|e| PaymentError::internal(e.to_string()))?
        .ok_or_else(|| PaymentError::not_found("ORDER_NOT_FOUND", "订单不存在"))?;

    if !total_amount.is_empty() && total_amount != format_fen_to_yuan(order.amount_fen) {
        return Err(PaymentError::forbidden(
            "AMOUNT_MISMATCH",
            "回调金额与订单金额不一致",
        ));
    }

    match trade_status {
        "TRADE_SUCCESS" | "TRADE_FINISHED" => {
            let days = duration_days_for_sku(&order.sku_code).unwrap_or(30) * order.quantity;
            let event_id = format!("alipay:{trade_no}");
            let _ = store
                .mark_order_paid_and_grant(
                    &order.order_no,
                    trade_no,
                    &event_id,
                    days,
                    &format!("支付宝支付成功（+{} 天）", days),
                    now_unix,
                )
                .map_err(|e| PaymentError::internal(e.to_string()))?;
            Ok("success")
        }
        "TRADE_CLOSED" => {
            if let Some(refund_fee) = fields.get("refund_fee").filter(|f| !f.is_empty()) {
                if *refund_fee == format_fen_to_yuan(order.amount_fen) {
                    let days =
                        duration_days_for_sku(&order.sku_code).unwrap_or(30) * order.quantity;
                    let _ = store.apply_refund_revoke(
                        &order.order_no,
                        &format!("alipay_refund:{trade_no}"),
                        days,
                        "支付宝全额退款撤销 Pro 天数",
                        now_unix,
                    );
                }
            }
            Ok("success")
        }
        _ => Ok("success"),
    }
}

struct WechatUnifiedResult {
    code_url: Option<String>,
    h5_url: Option<String>,
    app_params_json: Option<String>,
}

#[allow(clippy::too_many_arguments)]
fn call_wechat_v3_unified_order(
    app_id: &str,
    mch_id: &str,
    serial_no: &str,
    private_key_pem: &str,
    channel: &str,
    order_no: &str,
    amount_fen: i64,
    description: &str,
    notify_url: &str,
    client_ip: &str,
    now_unix: i64,
) -> Result<WechatUnifiedResult, String> {
    let endpoint = match channel {
        "wechat_h5" => "/v3/pay/transactions/h5",
        "wechat_app" => "/v3/pay/transactions/app",
        _ => "/v3/pay/transactions/native",
    };
    let mut payload = serde_json::json!({
        "appid": app_id,
        "mchid": mch_id,
        "description": description,
        "out_trade_no": order_no,
        "notify_url": notify_url,
        "amount": {
            "total": amount_fen,
            "currency": "CNY"
        }
    });
    if channel == "wechat_h5" {
        payload["scene_info"] = serde_json::json!({
            "payer_client_ip": if client_ip.is_empty() { "127.0.0.1" } else { client_ip },
            "h5_info": { "type": "Wap" }
        });
    }
    let body_str = payload.to_string();
    let nonce = format!("{:016x}", now_unix as u64 ^ 0x9e37_79b9_7f4a_7c15);
    let msg = format!("POST\n{endpoint}\n{now_unix}\n{nonce}\n{body_str}\n");
    let signature = sign_rsa_sha256_base64(private_key_pem, msg.as_bytes())?;
    let auth_header = format!(
        r#"WECHATPAY2-SHA256-RSA2048 mchid="{mch_id}",nonce_str="{nonce}",signature="{signature}",timestamp="{now_unix}",serial_no="{serial_no}""#
    );

    let url = format!("https://api.mch.weixin.qq.com{endpoint}");
    let mut resp = ureq::post(&url)
        .header("Authorization", &auth_header)
        .header("Accept", "application/json")
        .header("Content-Type", "application/json")
        .header("User-Agent", "MBTI-Server/1.0")
        .send(body_str.as_bytes())
        .map_err(|e| format!("wechat v3 request failed: {e}"))?;
    let resp_str = resp
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("read wechat v3 response: {e}"))?;
    let parsed: serde_json::Value =
        serde_json::from_str(&resp_str).map_err(|e| format!("parse wechat response: {e}"))?;

    if channel == "wechat_app" {
        let prepay_id = parsed
            .get("prepay_id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| format!("wechat missing prepay_id: {resp_str}"))?;
        let app_msg = format!("{app_id}\n{now_unix}\n{nonce}\n{prepay_id}\n");
        let app_sig = sign_rsa_sha256_base64(private_key_pem, app_msg.as_bytes())?;
        let app_json = serde_json::json!({
            "appid": app_id,
            "partnerid": mch_id,
            "prepayid": prepay_id,
            "package": "Sign=WXPay",
            "noncestr": nonce,
            "timestamp": now_unix.to_string(),
            "sign": app_sig,
        })
        .to_string();
        return Ok(WechatUnifiedResult {
            code_url: None,
            h5_url: None,
            app_params_json: Some(app_json),
        });
    }

    Ok(WechatUnifiedResult {
        code_url: parsed
            .get("code_url")
            .and_then(|v| v.as_str())
            .map(str::to_string),
        h5_url: parsed
            .get("h5_url")
            .and_then(|v| v.as_str())
            .map(str::to_string),
        app_params_json: None,
    })
}

pub fn verify_wechat_v3_notify_and_settle(
    store: &SqliteCloudRepository,
    config: &CommercialConfig,
    timestamp: &str,
    nonce: &str,
    signature_b64: &str,
    body: &str,
    now_unix: i64,
) -> Result<(), PaymentError> {
    let pub_pem = config.wechat_platform_pub_pem.as_deref().ok_or_else(|| {
        PaymentError::bad_request("WECHAT_NOT_CONFIGURED", "未配置微信支付平台公钥")
    })?;
    let v3_key = config.wechat_api_v3_key.as_deref().ok_or_else(|| {
        PaymentError::bad_request("WECHAT_NOT_CONFIGURED", "未配置微信 APIv3 密钥")
    })?;
    if v3_key.len() != 32 {
        return Err(PaymentError::internal("微信 APIv3 密钥长度必须为 32 字节"));
    }

    let message = format!("{timestamp}\n{nonce}\n{body}\n");
    verify_rsa_sha256_base64(pub_pem, message.as_bytes(), signature_b64)
        .map_err(|m| PaymentError::forbidden("INVALID_WECHAT_SIGN", m))?;

    let envelope: serde_json::Value = serde_json::from_str(body)
        .map_err(|_| PaymentError::bad_request("INVALID_JSON", "微信回调 JSON 无效"))?;
    let event_type = envelope
        .get("event_type")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let resource = envelope
        .get("resource")
        .ok_or_else(|| PaymentError::bad_request("MISSING_RESOURCE", "缺少加密资源块"))?;
    let ciphertext_b64 = resource
        .get("ciphertext")
        .and_then(|v| v.as_str())
        .ok_or_else(|| PaymentError::bad_request("MISSING_CIPHERTEXT", "缺少密文"))?;
    let res_nonce = resource
        .get("nonce")
        .and_then(|v| v.as_str())
        .ok_or_else(|| PaymentError::bad_request("MISSING_NONCE", "缺少随机串"))?;
    let aad = resource
        .get("associated_data")
        .and_then(|v| v.as_str())
        .unwrap_or("");

    let cipher = Aes256Gcm::new_from_slice(v3_key.as_bytes())
        .map_err(|e| PaymentError::internal(format!("aes-gcm init: {e}")))?;
    let ct_bytes = STANDARD
        .decode(ciphertext_b64)
        .map_err(|_| PaymentError::bad_request("INVALID_CIPHERTEXT", "密文 Base64 无效"))?;
    let plaintext = cipher
        .decrypt(
            Nonce::from_slice(res_nonce.as_bytes()),
            Payload {
                msg: &ct_bytes,
                aad: aad.as_bytes(),
            },
        )
        .map_err(|_| PaymentError::forbidden("WECHAT_DECRYPT_FAILED", "微信回调解密失败"))?;
    let data: serde_json::Value = serde_json::from_slice(&plaintext)
        .map_err(|_| PaymentError::bad_request("INVALID_PLAINTEXT", "解密后载荷非有效 JSON"))?;

    if let Some(expected_mch) = config.wechat_mch_id.as_deref() {
        let got_mch = data.get("mchid").and_then(|v| v.as_str()).unwrap_or("");
        if !got_mch.is_empty() && got_mch != expected_mch {
            return Err(PaymentError::forbidden("MCH_ID_MISMATCH", "商户号不匹配"));
        }
    }

    let order_no = data
        .get("out_trade_no")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let order = store
        .get_payment_order(order_no)
        .map_err(|e| PaymentError::internal(e.to_string()))?
        .ok_or_else(|| PaymentError::not_found("ORDER_NOT_FOUND", "订单不存在"))?;

    match event_type {
        "TRANSACTION.SUCCESS" => {
            let state = data
                .get("trade_state")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if state != "SUCCESS" {
                return Ok(());
            }
            let total = data
                .get("amount")
                .and_then(|a| a.get("total"))
                .and_then(|t| t.as_i64())
                .unwrap_or(-1);
            if total != order.amount_fen {
                return Err(PaymentError::forbidden(
                    "AMOUNT_MISMATCH",
                    "微信付款金额不一致",
                ));
            }
            let tx_id = data
                .get("transaction_id")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let days = duration_days_for_sku(&order.sku_code).unwrap_or(30) * order.quantity;
            let _ = store
                .mark_order_paid_and_grant(
                    &order.order_no,
                    tx_id,
                    &format!("wechat:{tx_id}"),
                    days,
                    &format!("微信支付成功（+{days} 天）"),
                    now_unix,
                )
                .map_err(|e| PaymentError::internal(e.to_string()))?;
            Ok(())
        }
        "REFUND.SUCCESS" => {
            let refund_id = data.get("refund_id").and_then(|v| v.as_str()).unwrap_or("");
            let refund_amt = data
                .get("amount")
                .and_then(|a| a.get("refund"))
                .and_then(|t| t.as_i64())
                .unwrap_or(0);
            if refund_amt >= order.amount_fen {
                let days = duration_days_for_sku(&order.sku_code).unwrap_or(30) * order.quantity;
                let _ = store.apply_refund_revoke(
                    &order.order_no,
                    &format!("wechat_refund:{refund_id}"),
                    days,
                    "微信支付全额退款撤销 Pro 天数",
                    now_unix,
                );
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

#[derive(Debug, Deserialize)]
struct JwsHeader {
    #[serde(default)]
    alg: String,
    #[serde(default)]
    x5c: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AppleTransactionPayload {
    #[serde(default)]
    transaction_id: String,
    #[serde(default)]
    original_transaction_id: String,
    #[serde(default)]
    bundle_id: String,
    #[serde(default)]
    product_id: String,
    #[serde(default)]
    revocation_date: Option<i64>,
}

/// Verifies an Apple StoreKit 2 JWS transaction (via `x5c` leaf certificate chain or configured
/// `apple_pubkey_pem` for offline/test keys) and binds it idempotently to `user`.
/// Same Apple ID switching to a second platform account produces distinct `transactionId`s;
/// replaying the exact same `transactionId` on another account is rejected with `409 Conflict`.
pub fn verify_apple_jws_and_grant(
    store: &SqliteCloudRepository,
    config: &CommercialConfig,
    user: &CloudUser,
    jws: &str,
    now_unix: i64,
) -> Result<(bool, CloudEntitlementSummaryDto), PaymentError> {
    let parts: Vec<&str> = jws.trim().split('.').collect();
    if parts.len() != 3 {
        return Err(PaymentError::bad_request(
            "INVALID_JWS",
            "App Store 交易凭证格式不正确。",
        ));
    }
    let header_bytes = URL_SAFE_NO_PAD
        .decode(parts[0])
        .map_err(|_| PaymentError::bad_request("INVALID_JWS", "交易头解码失败。"))?;
    let header: JwsHeader = serde_json::from_slice(&header_bytes)
        .map_err(|_| PaymentError::bad_request("INVALID_JWS", "交易头 JSON 无效。"))?;
    if !header.alg.is_empty() && header.alg != "ES256" {
        return Err(PaymentError::bad_request(
            "UNSUPPORTED_JWS_ALG",
            "仅支持 ES256 苹果交易签名。",
        ));
    }

    let sig_bytes = URL_SAFE_NO_PAD
        .decode(parts[2])
        .map_err(|_| PaymentError::bad_request("INVALID_JWS", "交易签名 Base64 无效。"))?;
    let signature = P256Signature::from_slice(&sig_bytes)
        .map_err(|_| PaymentError::forbidden("INVALID_APPLE_SIGN", "苹果 ES256 签名格式错误。"))?;

    let verifying_key = if let Some(pem_str) = config.apple_pubkey_pem.as_deref() {
        P256VerifyingKey::from_public_key_pem(&pem_str.replace("\\n", "\n"))
            .map_err(|e| PaymentError::internal(format!("apple_pubkey_pem invalid: {e}")))?
    } else if let Some(leaf_b64) = header.x5c.first() {
        let leaf_der = STANDARD
            .decode(leaf_b64)
            .map_err(|_| PaymentError::forbidden("INVALID_X5C", "Apple x5c 证书解码失败。"))?;
        let (_, cert) = x509_parser::parse_x509_certificate(&leaf_der)
            .map_err(|_| PaymentError::forbidden("INVALID_X5C", "Apple x5c 证书解析失败。"))?;
        let spki_bytes = &cert.public_key().subject_public_key.data;
        P256VerifyingKey::from_sec1_bytes(spki_bytes).map_err(|_| {
            PaymentError::forbidden(
                "INVALID_X5C_KEY",
                "Apple x5c 证书公钥不是有效的 P-256 密钥。",
            )
        })?
    } else {
        return Err(PaymentError::forbidden(
            "MISSING_APPLE_CERT",
            "缺少 Apple x5c 证书链或验签公钥。",
        ));
    };

    let signed_msg = format!("{}.{}", parts[0], parts[1]);
    verifying_key
        .verify(signed_msg.as_bytes(), &signature)
        .map_err(|_| {
            PaymentError::forbidden("INVALID_APPLE_SIGN", "App Store 交易签名校验失败。")
        })?;

    let payload_bytes = URL_SAFE_NO_PAD
        .decode(parts[1])
        .map_err(|_| PaymentError::bad_request("INVALID_JWS", "交易体解码失败。"))?;
    let payload: AppleTransactionPayload = serde_json::from_slice(&payload_bytes)
        .map_err(|_| PaymentError::bad_request("INVALID_JWS", "交易体 JSON 无效。"))?;

    if payload.bundle_id != config.apple_bundle_id {
        return Err(PaymentError::forbidden(
            "BUNDLE_MISMATCH",
            "交易包名与本应用不匹配。",
        ));
    }
    if payload.revocation_date.is_some() {
        return Err(PaymentError::forbidden(
            "TX_REVOKED",
            "该笔苹果内购交易已被退款撤销。",
        ));
    }
    if payload.transaction_id.trim().is_empty() {
        return Err(PaymentError::bad_request("MISSING_TX_ID", "交易编号缺失。"));
    }

    let sku_code = sku_for_product_id(&payload.product_id).ok_or_else(|| {
        PaymentError::bad_request("UNKNOWN_PRODUCT", "未知的 App Store 商品标识。")
    })?;
    let days = duration_days_for_sku(sku_code).unwrap_or(30);
    let event_id = format!("apple:{}", payload.transaction_id.trim());

    // Prevent another account from claiming the exact same transactionId!
    if let Ok(conn) = store.open() {
        let existing_owner: Option<String> = conn
            .query_row(
                "SELECT user_id FROM entitlement_ledger WHERE event_id=?1",
                rusqlite::params![&event_id],
                |r| r.get(0),
            )
            .ok();
        if let Some(owner_id) = existing_owner {
            if owner_id != user.id {
                return Err(PaymentError::conflict(
                    "APPLE_TX_ALREADY_CLAIMED",
                    "该笔苹果交易凭证已核销至其他平台账号，请切回原账号或在本账号重新下单购买。",
                ));
            }
            let ent = build_entitlement_dto(store, config, user, now_unix)
                .map_err(|e| PaymentError::internal(e.message))?;
            return Ok((false, ent));
        }
    }

    let (applied, _) = store
        .apply_duration_grant(
            &user.id,
            sku_code,
            &event_id,
            None,
            days,
            "apple_iap",
            &format!(
                "App Store 非续期购买（+{days} 天，原始单号 {}）",
                payload.original_transaction_id
            ),
            now_unix,
        )
        .map_err(|e| PaymentError::internal(e.to_string()))?;

    let ent = build_entitlement_dto(store, config, user, now_unix)
        .map_err(|e| PaymentError::internal(e.message))?;
    Ok((applied, ent))
}

pub fn process_sandbox_payment(
    store: &SqliteCloudRepository,
    config: &CommercialConfig,
    order_no: &str,
    action: &str,
    now_unix: i64,
) -> Result<(), PaymentError> {
    if !config.pay_sandbox {
        return Err(PaymentError::not_found(
            "SANDBOX_DISABLED",
            "未开启沙箱模拟支付",
        ));
    }
    let order = store
        .get_payment_order(order_no)
        .map_err(|e| PaymentError::internal(e.to_string()))?
        .ok_or_else(|| PaymentError::not_found("ORDER_NOT_FOUND", "订单不存在"))?;
    let days = duration_days_for_sku(&order.sku_code).unwrap_or(30) * order.quantity;
    match action {
        "paid" => {
            let _ = store
                .mark_order_paid_and_grant(
                    &order.order_no,
                    &format!("sbx_{}", order.order_no),
                    &format!("sandbox_paid:{}", order.order_no),
                    days,
                    &format!("沙箱模拟支付成功（+{days} 天）"),
                    now_unix,
                )
                .map_err(|e| PaymentError::internal(e.to_string()))?;
            Ok(())
        }
        "refunded" => {
            let _ = store
                .apply_refund_revoke(
                    &order.order_no,
                    &format!("sandbox_refund:{}", order.order_no),
                    days,
                    "沙箱全额退款撤销 Pro 天数",
                    now_unix,
                )
                .map_err(|e| PaymentError::internal(e.to_string()))?;
            Ok(())
        }
        _ => Err(PaymentError::bad_request("INVALID_ACTION", "未知沙箱动作")),
    }
}

fn url_encode(raw: &str) -> String {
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

fn format_cn_datetime(ts: i64) -> String {
    let secs = (ts + 8 * 3600).max(0);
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
    format!("{year:04}-{m:02}-{d:02} {hh:02}:{mm:02}:{ss:02}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cloud_store::SqliteCloudRepository;
    use crate::entitlement::{PRODUCT_ID_PASS_30D, PRODUCT_ID_PASS_365D};
    use p256::ecdsa::{signature::Signer as EcSigner, SigningKey as P256SigningKey};
    use p256::pkcs8::EncodePublicKey;
    use pkcs8::EncodePrivateKey;
    use std::sync::atomic::{AtomicU64, Ordering};

    #[test]
    fn alipay_rsa2_wechat_aead_and_apple_jws_isolation() {
        static SEQ: AtomicU64 = AtomicU64::new(1);
        let id = SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("mbti-pay-unit-{id}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let store = SqliteCloudRepository::new(dir.join("cloud.sqlite3"));
        store.initialize().unwrap();

        let t0 = 1_750_000_000;
        let user_a = store
            .create_user_with_phone("+8613800138001", None, None, "A", t0)
            .unwrap();
        let user_b = store
            .create_user_with_phone("+8613800138002", None, None, "B", t0)
            .unwrap();

        // 1. Alipay RSA2 roundtrip
        let mut rng = rand_core::OsRng;
        let rsa_priv = RsaPrivateKey::new(&mut rng, 2048).unwrap();
        let rsa_pub = RsaPublicKey::from(&rsa_priv);
        let rsa_priv_pem = rsa_priv
            .to_pkcs8_pem(pkcs8::LineEnding::LF)
            .unwrap()
            .to_string();
        let rsa_pub_pem = rsa_pub.to_public_key_pem(pkcs8::LineEnding::LF).unwrap();

        // 2. Apple P-256 ES256 JWS test key
        let ec_priv = P256SigningKey::random(&mut rng);
        let ec_pub_pem = ec_priv
            .verifying_key()
            .to_public_key_pem(pkcs8::LineEnding::LF)
            .unwrap();

        let cfg = CommercialConfig {
            alipay_app_id: Some("20260001".to_string()),
            alipay_private_key_pem: Some(rsa_priv_pem.clone()),
            alipay_public_key_pem: Some(rsa_pub_pem.clone()),
            wechat_mch_id: Some("1600001".to_string()),
            wechat_api_v3_key: Some("0123456789abcdef0123456789abcdef".to_string()),
            wechat_platform_pub_pem: Some(rsa_pub_pem),
            apple_pubkey_pem: Some(ec_pub_pem),
            pay_sandbox: true,
            ..CommercialConfig::default()
        };

        // Order for user A: pass_30d x2 = ¥19.8 = 60 days
        let ord = create_order_for_user(
            &store,
            &cfg,
            &user_a,
            SKU_PASS_30D,
            2,
            "alipay_page",
            "127.0.0.1",
            t0,
        )
        .unwrap();
        assert_eq!(ord.amount_fen, 1980);
        assert!(ord.qr_svg.as_deref().unwrap_or("").contains("<svg"));

        // Build valid Alipay notify
        let mut notify = BTreeMap::new();
        notify.insert("app_id".to_string(), "20260001".to_string());
        notify.insert("out_trade_no".to_string(), ord.order_no.clone());
        notify.insert("total_amount".to_string(), "19.80".to_string());
        notify.insert("trade_no".to_string(), "20261215001".to_string());
        notify.insert("trade_status".to_string(), "TRADE_SUCCESS".to_string());
        let unsigned = notify
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("&");
        let sig = sign_rsa_sha256_base64(&rsa_priv_pem, unsigned.as_bytes()).unwrap();
        notify.insert("sign".to_string(), sig);
        notify.insert("sign_type".to_string(), "RSA2".to_string());

        assert_eq!(
            verify_alipay_notify_and_settle(&store, &cfg, &notify, t0 + 10).unwrap(),
            "success"
        );
        // Replay blocked idempotently (stays +60d, not +120d)
        assert_eq!(
            verify_alipay_notify_and_settle(&store, &cfg, &notify, t0 + 15).unwrap(),
            "success"
        );
        let ent_a = store.get_entitlement(&user_a.id).unwrap();
        assert_eq!(ent_a.access_expires_at, Some(t0 + 10 + 60 * 86_400));

        // 3. WeChat V3 AEAD notify for user A (365 days stacked on top of 60 days!)
        let ord_wx = create_order_for_user(
            &store,
            &cfg,
            &user_a,
            SKU_PASS_365D,
            1,
            "wechat_native",
            "127.0.0.1",
            t0 + 20,
        )
        .unwrap();
        let plain_tx = serde_json::json!({
            "mchid": "1600001",
            "out_trade_no": ord_wx.order_no,
            "transaction_id": "wx_tx_7788",
            "trade_state": "SUCCESS",
            "amount": { "total": 3990 }
        })
        .to_string();
        let cipher =
            Aes256Gcm::new_from_slice(cfg.wechat_api_v3_key.as_ref().unwrap().as_bytes()).unwrap();
        let res_nonce = "nonce1234567";
        let aad = "transaction";
        let ct = cipher
            .encrypt(
                Nonce::from_slice(res_nonce.as_bytes()),
                Payload {
                    msg: plain_tx.as_bytes(),
                    aad: aad.as_bytes(),
                },
            )
            .unwrap();
        let wx_body = serde_json::json!({
            "event_type": "TRANSACTION.SUCCESS",
            "resource": {
                "ciphertext": STANDARD.encode(ct),
                "nonce": res_nonce,
                "associated_data": aad,
            }
        })
        .to_string();
        let ts = "1750000030";
        let hdr_nonce = "hdrnonce";
        let wx_msg = format!("{ts}\n{hdr_nonce}\n{wx_body}\n");
        let wx_sig = sign_rsa_sha256_base64(&rsa_priv_pem, wx_msg.as_bytes()).unwrap();
        verify_wechat_v3_notify_and_settle(&store, &cfg, ts, hdr_nonce, &wx_sig, &wx_body, t0 + 30)
            .unwrap();
        let ent_a2 = store.get_entitlement(&user_a.id).unwrap();
        assert_eq!(
            ent_a2.access_expires_at,
            Some(t0 + 10 + (60 + 365) * 86_400)
        );

        // 4. Apple ES256 JWS transaction isolation
        let make_jws = |tx_id: &str, pid: &str| {
            let h = URL_SAFE_NO_PAD.encode(br#"{"alg":"ES256"}"#);
            let p = URL_SAFE_NO_PAD.encode(
                serde_json::json!({
                    "transactionId": tx_id,
                    "originalTransactionId": tx_id,
                    "bundleId": "com.liuchong.mbti",
                    "productId": pid
                })
                .to_string(),
            );
            let msg = format!("{h}.{p}");
            let sig: P256Signature = ec_priv.sign(msg.as_bytes());
            format!("{msg}.{}", URL_SAFE_NO_PAD.encode(sig.to_bytes()))
        };
        let jws_1 = make_jws("apple_tx_101", PRODUCT_ID_PASS_30D);
        let (applied, dto_b) =
            verify_apple_jws_and_grant(&store, &cfg, &user_b, &jws_1, t0 + 40).unwrap();
        assert!(applied);
        assert_eq!(dto_b.remaining_days, 30);

        // Replaying exact same Apple transaction on user_a -> 409 Conflict!
        let conflict = verify_apple_jws_and_grant(&store, &cfg, &user_a, &jws_1, t0 + 50);
        assert!(matches!(conflict, Err(e) if e.code == "APPLE_TX_ALREADY_CLAIMED"));

        // Same Apple ID buying a second Non-Renewing item for user_a gets distinct tx_102 -> succeeds!
        let jws_2 = make_jws("apple_tx_102", PRODUCT_ID_PASS_365D);
        assert!(
            verify_apple_jws_and_grant(&store, &cfg, &user_a, &jws_2, t0 + 60)
                .unwrap()
                .0
        );

        let _ = std::fs::remove_dir_all(dir);
    }
}
