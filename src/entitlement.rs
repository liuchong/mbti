use crate::account_store::{unix_time, EntitlementTransaction, SqliteAccountRepository};
use std::env;

pub const SKU_PASS_30D: &str = "pass_30d";
pub const SKU_PASS_365D: &str = "pass_365d";

pub const PRODUCT_ID_PASS_30D: &str = "com.liuchong.mbti.pass.30d";
pub const PRODUCT_ID_PASS_365D: &str = "com.liuchong.mbti.pass.365d";

pub const DAYS_PASS_30D: i64 = 30;
pub const DAYS_PASS_365D: i64 = 365;
pub const PRICE_FEN_PASS_30D: i64 = 990;
pub const PRICE_FEN_PASS_365D: i64 = 3990;

pub const FREE_CIRCLE_LIMIT: usize = 2;
pub const FREE_ACCOUNT_LIMIT: usize = 1;

const ALL_ENTITLEMENT_STATE_KEYS: &[&str] = &[
    "active_tier",
    "active_status",
    "plan_code",
    "product_id",
    "provider",
    "receipt_ref",
    "purchased_at",
    "expires_at",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServerMode {
    Public,
    Local,
}

impl ServerMode {
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "public" | "web" | "cloud" => Self::Public,
            _ => Self::Local,
        }
    }

    pub fn is_public(self) -> bool {
        matches!(self, Self::Public)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanTier {
    Free,
    Pro,
}

impl PlanTier {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Free => "free",
            Self::Pro => "pro",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Free => "免费体验版",
            Self::Pro => "Pro 使用权",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "free" => Some(Self::Free),
            "pro" => Some(Self::Pro),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntitlementStatus {
    Free,
    Active,
    Expired,
    Revoked,
    Preview,
}

impl EntitlementStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Free => "free",
            Self::Active => "active",
            Self::Expired => "expired",
            Self::Revoked => "revoked",
            Self::Preview => "preview",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Free => "免费体验",
            Self::Active => "权益有效",
            Self::Expired => "已到期",
            Self::Revoked => "已撤销/退款",
            Self::Preview => "预览模式",
        }
    }

    pub fn css_class(self) -> &'static str {
        match self {
            Self::Free => "tier-free",
            Self::Active => "tier-pro",
            Self::Expired => "tier-rules",
            Self::Revoked => "tier-tension",
            Self::Preview => "tier-translate",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FeatureGate {
    DeepAssessment,
    FacetsAndCognitive,
    FullTopicGuides,
    CareerExplorer,
    FullPairPlaybook,
    CircleAndTeamTools,
    GrowthJournal,
    ReportExportsAndCard,
    MultiProfiles,
}

impl FeatureGate {
    pub fn code(self) -> &'static str {
        match self {
            Self::DeepAssessment => "deep_assessment",
            Self::FacetsAndCognitive => "facets_cognitive",
            Self::FullTopicGuides => "full_topics",
            Self::CareerExplorer => "career_explorer",
            Self::FullPairPlaybook => "full_pair_playbook",
            Self::CircleAndTeamTools => "circle_team_tools",
            Self::GrowthJournal => "growth_journal",
            Self::ReportExportsAndCard => "report_exports_card",
            Self::MultiProfiles => "multi_profiles",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim() {
            "deep_assessment" => Some(Self::DeepAssessment),
            "facets_cognitive" => Some(Self::FacetsAndCognitive),
            "full_topics" => Some(Self::FullTopicGuides),
            "career_explorer" => Some(Self::CareerExplorer),
            "full_pair_playbook" => Some(Self::FullPairPlaybook),
            "circle_team_tools" => Some(Self::CircleAndTeamTools),
            "growth_journal" => Some(Self::GrowthJournal),
            "report_exports_card" => Some(Self::ReportExportsAndCard),
            "multi_profiles" => Some(Self::MultiProfiles),
            _ => None,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::DeepAssessment => "深度递进测评与无限持续探索",
            Self::FacetsAndCognitive => "20 项子维度剖面与荣格八维动力学",
            Self::FullTopicGuides => "96 个全领域逐型深度专栏",
            Self::CareerExplorer => "80+ 细分职业探索库与求职实战",
            Self::FullPairPlaybook => "256 组双向沟通、职场配合与五场景相处手册",
            Self::CircleAndTeamTools => "无限亲友关系簿与团队动力学分析仪",
            Self::GrowthJournal => "90 天分阶段成长计划与观察日记",
            Self::ReportExportsAndCard => "22 章专业 PDF / Word 报告与高清名片海报",
            Self::MultiProfiles => "多角色独立档案管理（工作 / 生活 / 家人）",
        }
    }

    pub fn summary(self) -> &'static str {
        match self {
            Self::DeepAssessment => {
                "解锁 80 / 120 / 200 题四层完整校准与 200 题后无限持续情境探索，随时复用历史答案无损升级。"
            }
            Self::FacetsAndCognitive => {
                "查看 20 项行为子维度（含反偏好亮点）、荣格八维主栈与 5–8 阴影功能、Loop 内耗与 Grip 高压脱困方案。"
            }
            Self::FullTopicGuides => {
                "完整阅读职业、学习、爱情、生活、交友与个人成长全部 6 大深度章节与可直接照做的清单话术。"
            }
            Self::CareerExplorer => {
                "检索 80+ 真实细分岗位说明书、与已测人格的个人适配解读、避坑岗位预警、简历/STAR 面试与转行实验。"
            }
            Self::FullPairPlaybook => {
                "查看 A→B 与 B→A 双向沟通指南、高频误解翻译表、上下级/同事/合伙配合规则、五大场景法则与冲突修复剧本。"
            }
            Self::CircleAndTeamTools => {
                "在关系簿无限保存伴侣、朋友、家人与同事画像，并一键导入 2–8 人团队动力学分析仪定位认知盲区与分工建议。"
            }
            Self::GrowthJournal => {
                "启用按人格定制的 90 天按周解锁微实验清单、完成凭证留档与每日高能/消耗观察日记。"
            }
            Self::ReportExportsAndCard => {
                "一键生成 22 章杂志级完整 PDF 与 Word（DOCX）专业档案以及 1080×1920 高清原创化身分享名片。"
            }
            Self::MultiProfiles => {
                "为工作、生活或伴侣家人建立多个完全独立的数据档案；单档案管理与全量 JSON 备份导出/恢复永久免费。"
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommercialConfig {
    pub server_mode: ServerMode,
    pub default_tier: PlanTier,
    pub preview_switch_enabled: bool,
    pub cloud_base_url: Option<String>,
    pub public_base_url: Option<String>,
    pub session_secret: String,
    pub auth_debug_code: bool,
    pub pay_sandbox: bool,
    pub ios_allow_third_party_login: bool,
    pub sms_provider: String,
    pub sms_access_key: Option<String>,
    pub sms_secret_key: Option<String>,
    pub sms_sign_name: Option<String>,
    pub sms_template_code: Option<String>,
    pub support_email: Option<String>,
    pub wechat_app_id: Option<String>,
    pub wechat_app_secret: Option<String>,
    pub wechat_mch_id: Option<String>,
    pub wechat_api_v3_key: Option<String>,
    pub wechat_serial_no: Option<String>,
    pub wechat_private_key_pem: Option<String>,
    pub wechat_platform_pub_pem: Option<String>,
    pub alipay_app_id: Option<String>,
    pub alipay_private_key_pem: Option<String>,
    pub alipay_public_key_pem: Option<String>,
    pub apple_bundle_id: String,
    pub apple_pubkey_pem: Option<String>,
    pub webhook_secret: Option<String>,
    pub license_pubkey_hex: Option<String>,
    pub license_signing_key_hex: Option<String>,
}

impl Default for CommercialConfig {
    fn default() -> Self {
        Self {
            server_mode: ServerMode::Local,
            default_tier: PlanTier::Free,
            preview_switch_enabled: false,
            cloud_base_url: None,
            public_base_url: None,
            session_secret: "mbti-local-dev-session-secret".to_string(),
            auth_debug_code: false,
            pay_sandbox: false,
            ios_allow_third_party_login: false,
            sms_provider: "sandbox".to_string(),
            sms_access_key: None,
            sms_secret_key: None,
            sms_sign_name: None,
            sms_template_code: None,
            support_email: None,
            wechat_app_id: None,
            wechat_app_secret: None,
            wechat_mch_id: None,
            wechat_api_v3_key: None,
            wechat_serial_no: None,
            wechat_private_key_pem: None,
            wechat_platform_pub_pem: None,
            alipay_app_id: None,
            alipay_private_key_pem: None,
            alipay_public_key_pem: None,
            apple_bundle_id: "com.liuchong.mbti".to_string(),
            apple_pubkey_pem: None,
            webhook_secret: None,
            license_pubkey_hex: option_env!("MBTI_LICENSE_PUBKEY_HEX")
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(str::to_string),
            license_signing_key_hex: None,
        }
    }
}

impl CommercialConfig {
    pub fn from_env() -> Self {
        let server_mode = env::var("MBTI_SERVER_MODE")
            .ok()
            .map(|raw| ServerMode::parse(&raw))
            .unwrap_or(ServerMode::Local);
        let default_tier = env::var("MBTI_DEFAULT_TIER")
            .ok()
            .and_then(|value| PlanTier::parse(&value))
            .unwrap_or(PlanTier::Free);
        let preview_switch_enabled = env_flag("MBTI_ALLOW_PREVIEW_SWITCH");
        let license_pubkey_hex = env_non_empty("MBTI_LICENSE_PUBKEY_HEX").or_else(|| {
            option_env!("MBTI_LICENSE_PUBKEY_HEX")
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(str::to_string)
        });
        Self {
            server_mode,
            default_tier,
            preview_switch_enabled,
            cloud_base_url: safe_http_url(env_non_empty("MBTI_CLOUD_BASE_URL").or_else(|| {
                option_env!("MBTI_CLOUD_BASE_URL")
                    .map(str::trim)
                    .filter(|v| !v.is_empty())
                    .map(str::to_string)
            })),
            public_base_url: safe_http_url(env_non_empty("MBTI_PUBLIC_BASE_URL")),
            session_secret: env_non_empty("MBTI_SESSION_SECRET")
                .unwrap_or_else(|| "mbti-local-dev-session-secret".to_string()),
            auth_debug_code: env_flag("MBTI_AUTH_DEBUG_CODE"),
            pay_sandbox: env_flag("MBTI_PAY_SANDBOX"),
            ios_allow_third_party_login: env_flag("MBTI_IOS_ALLOW_THIRD_PARTY_LOGIN"),
            sms_provider: env_non_empty("MBTI_SMS_PROVIDER")
                .unwrap_or_else(|| "sandbox".to_string()),
            sms_access_key: env_non_empty("MBTI_SMS_ACCESS_KEY"),
            sms_secret_key: env_non_empty("MBTI_SMS_SECRET_KEY"),
            sms_sign_name: env_non_empty("MBTI_SMS_SIGN_NAME"),
            sms_template_code: env_non_empty("MBTI_SMS_TEMPLATE_CODE"),
            support_email: env_non_empty("MBTI_SUPPORT_EMAIL"),
            wechat_app_id: env_non_empty("MBTI_WECHAT_APP_ID"),
            wechat_app_secret: env_non_empty("MBTI_WECHAT_APP_SECRET"),
            wechat_mch_id: env_non_empty("MBTI_WECHAT_MCH_ID"),
            wechat_api_v3_key: env_non_empty("MBTI_WECHAT_API_V3_KEY"),
            wechat_serial_no: env_non_empty("MBTI_WECHAT_SERIAL_NO"),
            wechat_private_key_pem: env_non_empty("MBTI_WECHAT_PRIVATE_KEY_PEM"),
            wechat_platform_pub_pem: env_non_empty("MBTI_WECHAT_PLATFORM_PUB_PEM"),
            alipay_app_id: env_non_empty("MBTI_ALIPAY_APP_ID"),
            alipay_private_key_pem: env_non_empty("MBTI_ALIPAY_PRIVATE_KEY_PEM"),
            alipay_public_key_pem: env_non_empty("MBTI_ALIPAY_PUBLIC_KEY_PEM"),
            apple_bundle_id: env_non_empty("MBTI_APPLE_BUNDLE_ID")
                .unwrap_or_else(|| "com.liuchong.mbti".to_string()),
            apple_pubkey_pem: env_non_empty("MBTI_APPLE_PUBKEY_PEM"),
            webhook_secret: env_non_empty("MBTI_BILLING_WEBHOOK_SECRET"),
            license_pubkey_hex,
            license_signing_key_hex: env_non_empty("MBTI_LICENSE_SIGNING_KEY_HEX"),
        }
    }
}

fn env_non_empty(name: &str) -> Option<String> {
    env::var(name)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn env_flag(name: &str) -> bool {
    env::var(name)
        .ok()
        .map(|raw| {
            matches!(
                raw.trim().to_ascii_lowercase().as_str(),
                "1" | "true" | "yes" | "on"
            )
        })
        .unwrap_or(false)
}

fn safe_http_url(candidate: Option<String>) -> Option<String> {
    candidate
        .map(|s| s.trim_end_matches('/').to_string())
        .filter(|url| url.starts_with("https://") || url.starts_with("http://"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntitlementSnapshot {
    pub tier: PlanTier,
    pub status: EntitlementStatus,
    pub plan_code: String,
    pub product_id: Option<String>,
    pub source: String,
    pub provider: String,
    pub receipt_ref: Option<String>,
    pub purchased_at: Option<i64>,
    pub expires_at: Option<i64>,
    pub remaining_days: i64,
    pub is_preview_override: bool,
    pub preview_switch_enabled: bool,
    pub user_id: String,
    pub phone_masked: String,
    pub email: String,
    pub nickname: String,
    pub cloud_linked: bool,
    pub has_password: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PurchaseGrant {
    pub provider: String,
    pub plan_code: String,
    pub product_id: String,
    pub receipt_ref: String,
    pub purchased_at: i64,
    pub expires_at: Option<i64>,
    pub event_id: Option<String>,
    pub note: String,
}

pub trait EntitlementProvider: Send + Sync {
    fn snapshot(&self) -> EntitlementSnapshot;

    fn current_tier(&self) -> PlanTier {
        self.snapshot().tier
    }

    fn can_access(&self, gate: FeatureGate) -> bool {
        let _ = gate;
        self.current_tier() == PlanTier::Pro
    }
}

#[derive(Clone, Debug)]
pub struct LocalEntitlementProvider {
    repository: SqliteAccountRepository,
    config: CommercialConfig,
}

impl LocalEntitlementProvider {
    pub fn new(repository: SqliteAccountRepository) -> Self {
        Self::with_config(repository, CommercialConfig::from_env())
    }

    pub fn with_config(repository: SqliteAccountRepository, config: CommercialConfig) -> Self {
        Self { repository, config }
    }

    pub fn config(&self) -> &CommercialConfig {
        &self.config
    }

    pub fn snapshot_at(&self, now_unix: i64) -> EntitlementSnapshot {
        let preview = if self.config.preview_switch_enabled {
            self.repository
                .get_entitlement_value("preview_tier")
                .ok()
                .flatten()
                .and_then(|raw| PlanTier::parse(&raw))
        } else {
            None
        };

        let cloud_session = self.repository.load_auth_session().ok().flatten();
        let owner_user_id = cloud_session
            .as_ref()
            .map(|s| s.user_id.clone())
            .filter(|id| !id.is_empty())
            .unwrap_or_else(|| self.repository.active_owner_user_id());
        let cached_cloud_ent = self
            .repository
            .load_cloud_entitlement_cache(&owner_user_id)
            .ok()
            .flatten();

        let (user_id, phone_masked, email, nickname, cloud_linked, has_password) =
            match (&cloud_session, &cached_cloud_ent) {
                (Some(sess), Some(ent)) => (
                    sess.user_id.clone(),
                    if ent.phone_masked.is_empty() {
                        sess.phone_masked.clone()
                    } else {
                        ent.phone_masked.clone()
                    },
                    if ent.email.is_empty() {
                        sess.email.clone()
                    } else {
                        ent.email.clone()
                    },
                    if ent.nickname.is_empty() {
                        sess.nickname.clone()
                    } else {
                        ent.nickname.clone()
                    },
                    true,
                    ent.has_password || sess.has_password,
                ),
                (Some(sess), None) => (
                    sess.user_id.clone(),
                    sess.phone_masked.clone(),
                    sess.email.clone(),
                    sess.nickname.clone(),
                    true,
                    sess.has_password,
                ),
                (None, _) => (
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    false,
                    false,
                ),
            };

        if let Some(tier) = preview {
            return EntitlementSnapshot {
                tier,
                status: EntitlementStatus::Preview,
                plan_code: if tier == PlanTier::Pro {
                    SKU_PASS_365D.to_string()
                } else {
                    "free".to_string()
                },
                product_id: None,
                source: "开发预览视角".to_string(),
                provider: "preview-switch".to_string(),
                receipt_ref: None,
                purchased_at: None,
                expires_at: None,
                remaining_days: if tier == PlanTier::Pro { 365 } else { 0 },
                is_preview_override: true,
                preview_switch_enabled: self.config.preview_switch_enabled,
                user_id,
                phone_masked,
                email,
                nickname,
                cloud_linked,
                has_password,
            };
        }

        // Logged-in cloud account uses cached signed/synced cloud entitlement first.
        if let Some(cloud_ent) = cached_cloud_ent.as_ref().filter(|_| cloud_linked) {
            if let Some(exp) = cloud_ent.access_expires_at {
                if exp > now_unix {
                    let days = remaining_days_ceil(exp, now_unix);
                    return EntitlementSnapshot {
                        tier: PlanTier::Pro,
                        status: EntitlementStatus::Active,
                        plan_code: cloud_ent.plan_code.clone(),
                        product_id: default_product_id_for_plan(&cloud_ent.plan_code)
                            .map(str::to_string),
                        source: format!(
                            "Pro 使用权有效至 {}（剩余 {days} 天）",
                            format_unix_date(exp)
                        ),
                        provider: "cloud-account".to_string(),
                        receipt_ref: Some(user_id.clone()),
                        purchased_at: Some(cloud_ent.updated_at),
                        expires_at: Some(exp),
                        remaining_days: days,
                        is_preview_override: false,
                        preview_switch_enabled: self.config.preview_switch_enabled,
                        user_id,
                        phone_masked,
                        email,
                        nickname,
                        cloud_linked,
                        has_password,
                    };
                }
                return EntitlementSnapshot {
                    tier: PlanTier::Free,
                    status: EntitlementStatus::Expired,
                    plan_code: "free".to_string(),
                    product_id: None,
                    source: "Pro 使用期已到期，历史记录完整保留，购买后可随时叠加延长".to_string(),
                    provider: "cloud-account".to_string(),
                    receipt_ref: Some(user_id.clone()),
                    purchased_at: Some(cloud_ent.updated_at),
                    expires_at: Some(exp),
                    remaining_days: 0,
                    is_preview_override: false,
                    preview_switch_enabled: self.config.preview_switch_enabled,
                    user_id,
                    phone_masked,
                    email,
                    nickname,
                    cloud_linked,
                    has_password,
                };
            }
            if self.config.default_tier != PlanTier::Pro {
                return EntitlementSnapshot {
                    tier: PlanTier::Free,
                    status: EntitlementStatus::Free,
                    plan_code: "free".to_string(),
                    product_id: None,
                    source: "当前账号为免费体验版，开通 Pro 使用权后全端同步解锁".to_string(),
                    provider: "cloud-account".to_string(),
                    receipt_ref: None,
                    purchased_at: None,
                    expires_at: None,
                    remaining_days: 0,
                    is_preview_override: false,
                    preview_switch_enabled: self.config.preview_switch_enabled,
                    user_id,
                    phone_masked,
                    email,
                    nickname,
                    cloud_linked,
                    has_password,
                };
            }
        }

        // Local guest offline entitlement fallback (e.g. offline license key before login).
        let stored_tier = if !cloud_linked {
            self.repository
                .get_entitlement_value("active_tier")
                .ok()
                .flatten()
                .and_then(|raw| PlanTier::parse(&raw))
        } else {
            None
        };
        let stored_status = if !cloud_linked {
            self.repository
                .get_entitlement_value("active_status")
                .ok()
                .flatten()
        } else {
            None
        };
        let plan_code = self
            .repository
            .get_entitlement_value("plan_code")
            .ok()
            .flatten()
            .filter(|v| !v.trim().is_empty());
        let product_id = self
            .repository
            .get_entitlement_value("product_id")
            .ok()
            .flatten()
            .filter(|v| !v.trim().is_empty());
        let provider = self
            .repository
            .get_entitlement_value("provider")
            .ok()
            .flatten()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| "none".to_string());
        let receipt_ref = self
            .repository
            .get_entitlement_value("receipt_ref")
            .ok()
            .flatten()
            .filter(|v| !v.trim().is_empty());
        let purchased_at = self
            .repository
            .get_entitlement_value("purchased_at")
            .ok()
            .flatten()
            .and_then(|raw| raw.parse::<i64>().ok());
        let expires_at = self
            .repository
            .get_entitlement_value("expires_at")
            .ok()
            .flatten()
            .and_then(|raw| raw.parse::<i64>().ok());

        if stored_status.as_deref() == Some("revoked") {
            return EntitlementSnapshot {
                tier: PlanTier::Free,
                status: EntitlementStatus::Revoked,
                plan_code: "free".to_string(),
                product_id,
                source: "原订单已退款或撤销，当前为免费体验层".to_string(),
                provider,
                receipt_ref,
                purchased_at,
                expires_at,
                remaining_days: 0,
                is_preview_override: false,
                preview_switch_enabled: self.config.preview_switch_enabled,
                user_id,
                phone_masked,
                email,
                nickname,
                cloud_linked,
                has_password,
            };
        }

        if stored_status.as_deref() == Some("expired") {
            return EntitlementSnapshot {
                tier: PlanTier::Free,
                status: EntitlementStatus::Expired,
                plan_code: "free".to_string(),
                product_id,
                source: "Pro 使用期已到期，历史记录完整保留，购买后可随时叠加延长".to_string(),
                provider,
                receipt_ref,
                purchased_at,
                expires_at,
                remaining_days: 0,
                is_preview_override: false,
                preview_switch_enabled: self.config.preview_switch_enabled,
                user_id,
                phone_masked,
                email,
                nickname,
                cloud_linked,
                has_password,
            };
        }

        if stored_tier == Some(PlanTier::Pro) {
            if let Some(exp) = expires_at {
                if now_unix >= exp {
                    return EntitlementSnapshot {
                        tier: PlanTier::Free,
                        status: EntitlementStatus::Expired,
                        plan_code: "free".to_string(),
                        product_id,
                        source: "Pro 使用期已到期，历史记录完整保留，购买后可随时叠加延长"
                            .to_string(),
                        provider,
                        receipt_ref,
                        purchased_at,
                        expires_at,
                        remaining_days: 0,
                        is_preview_override: false,
                        preview_switch_enabled: self.config.preview_switch_enabled,
                        user_id,
                        phone_masked,
                        email,
                        nickname,
                        cloud_linked,
                        has_password,
                    };
                }
            }
            let effective_plan = normalize_pass_sku(plan_code.as_deref().unwrap_or(SKU_PASS_365D));
            let remaining_days = expires_at
                .map(|exp| remaining_days_ceil(exp, now_unix))
                .unwrap_or(0);
            let source = match expires_at {
                Some(exp) => format!(
                    "{}有效至 {}（剩余 {remaining_days} 天）",
                    plan_label(&effective_plan),
                    format_unix_date(exp)
                ),
                None => format!("{}有效", plan_label(&effective_plan)),
            };
            return EntitlementSnapshot {
                tier: PlanTier::Pro,
                status: EntitlementStatus::Active,
                plan_code: effective_plan,
                product_id,
                source,
                provider,
                receipt_ref,
                purchased_at,
                expires_at,
                remaining_days,
                is_preview_override: false,
                preview_switch_enabled: self.config.preview_switch_enabled,
                user_id,
                phone_masked,
                email,
                nickname,
                cloud_linked,
                has_password,
            };
        }

        let default_tier = self.config.default_tier;
        EntitlementSnapshot {
            tier: default_tier,
            status: if default_tier == PlanTier::Pro {
                EntitlementStatus::Active
            } else {
                EntitlementStatus::Free
            },
            plan_code: if default_tier == PlanTier::Pro {
                SKU_PASS_365D.to_string()
            } else {
                "free".to_string()
            },
            product_id: None,
            source: if default_tier == PlanTier::Pro {
                "已默认开启完整 Pro 使用权".to_string()
            } else {
                "当前使用免费体验层，开通 Pro 使用权后全端同步解锁".to_string()
            },
            provider,
            receipt_ref: None,
            purchased_at: None,
            expires_at: None,
            remaining_days: if default_tier == PlanTier::Pro {
                365
            } else {
                0
            },
            is_preview_override: false,
            preview_switch_enabled: self.config.preview_switch_enabled,
            user_id,
            phone_masked,
            email,
            nickname,
            cloud_linked,
            has_password,
        }
    }

    pub fn activate_grant(&self, grant: &PurchaseGrant) -> rusqlite::Result<bool> {
        if let Some(event_id) = grant.event_id.as_deref() {
            if self.repository.has_entitlement_event(event_id)? {
                return Ok(false);
            }
        }
        let now = unix_time();
        let purchased_at = if grant.purchased_at > 0 {
            grant.purchased_at
        } else {
            now
        };
        let plan_code = normalize_pass_sku(&grant.plan_code);
        let product_id = if grant.product_id.trim().is_empty() {
            default_product_id_for_plan(&plan_code)
                .unwrap_or(PRODUCT_ID_PASS_30D)
                .to_string()
        } else {
            grant.product_id.trim().to_string()
        };

        self.repository
            .set_entitlement_value("active_tier", PlanTier::Pro.as_str())?;
        self.repository
            .set_entitlement_value("active_status", "active")?;
        self.repository
            .set_entitlement_value("plan_code", &plan_code)?;
        self.repository
            .set_entitlement_value("product_id", &product_id)?;
        self.repository
            .set_entitlement_value("provider", grant.provider.trim())?;
        self.repository
            .set_entitlement_value("receipt_ref", grant.receipt_ref.trim())?;
        self.repository
            .set_entitlement_value("purchased_at", &purchased_at.to_string())?;
        if let Some(ts) = grant.expires_at {
            self.repository
                .set_entitlement_value("expires_at", &ts.to_string())?;
        } else {
            self.repository.clear_entitlement_value("expires_at")?;
        }
        self.repository.clear_entitlement_value("preview_tier")?;

        self.repository
            .record_entitlement_transaction(&EntitlementTransaction {
                id: String::new(),
                event_id: grant.event_id.clone(),
                provider: grant.provider.trim().to_string(),
                plan_code,
                product_id,
                action: "activate".to_string(),
                receipt_ref: grant.receipt_ref.trim().to_string(),
                purchased_at,
                expires_at: grant.expires_at,
                note: grant.note.clone(),
                created_at: now,
            })?;

        Ok(true)
    }

    /// Stack `days * 86_400` seconds onto active expiry (or `now + days * 86_400` if expired/free).
    #[allow(clippy::too_many_arguments)]
    pub fn stack_duration_grant(
        &self,
        provider: &str,
        sku_code: &str,
        receipt_ref: &str,
        days: i64,
        event_id: Option<&str>,
        note: &str,
        now_unix: i64,
    ) -> rusqlite::Result<bool> {
        if let Some(eid) = event_id {
            if self.repository.has_entitlement_event(eid)? {
                return Ok(false);
            }
        }
        let existing_exp = self
            .repository
            .get_entitlement_value("expires_at")?
            .and_then(|v| v.parse::<i64>().ok());
        let new_exp = stack_duration_expiry(existing_exp, now_unix, days);
        let plan_code = normalize_pass_sku(sku_code);
        let product_id = default_product_id_for_plan(&plan_code)
            .unwrap_or(PRODUCT_ID_PASS_30D)
            .to_string();
        self.activate_grant(&PurchaseGrant {
            provider: provider.to_string(),
            plan_code,
            product_id,
            receipt_ref: receipt_ref.to_string(),
            purchased_at: now_unix,
            expires_at: Some(new_exp),
            event_id: event_id.map(str::to_string),
            note: note.to_string(),
        })
    }

    pub fn revoke_entitlement(
        &self,
        provider: &str,
        receipt_ref: &str,
        reason: &str,
        event_id: Option<&str>,
    ) -> rusqlite::Result<bool> {
        if let Some(eid) = event_id {
            if self.repository.has_entitlement_event(eid)? {
                return Ok(false);
            }
        }
        let current_provider = self
            .repository
            .get_entitlement_value("provider")?
            .unwrap_or_default();
        let current_receipt = self
            .repository
            .get_entitlement_value("receipt_ref")?
            .unwrap_or_default();
        if current_provider == provider
            || (!receipt_ref.trim().is_empty() && current_receipt == receipt_ref.trim())
        {
            self.repository
                .set_entitlement_value("active_tier", PlanTier::Free.as_str())?;
            self.repository
                .set_entitlement_value("active_status", "revoked")?;
        }
        let plan_code = self
            .repository
            .get_entitlement_value("plan_code")?
            .unwrap_or_else(|| SKU_PASS_30D.to_string());
        let product_id = self
            .repository
            .get_entitlement_value("product_id")?
            .unwrap_or_default();
        self.repository
            .record_entitlement_transaction(&EntitlementTransaction {
                id: String::new(),
                event_id: event_id.map(str::to_string),
                provider: provider.trim().to_string(),
                plan_code,
                product_id,
                action: "revoke".to_string(),
                receipt_ref: receipt_ref.trim().to_string(),
                purchased_at: unix_time(),
                expires_at: None,
                note: reason.to_string(),
                created_at: unix_time(),
            })?;
        Ok(true)
    }

    pub fn clear_local_entitlement(&self) -> rusqlite::Result<()> {
        self.repository
            .clear_entitlement_keys(ALL_ENTITLEMENT_STATE_KEYS)
    }

    pub fn set_preview_tier(&self, tier: PlanTier) -> rusqlite::Result<()> {
        self.repository
            .set_entitlement_value("preview_tier", tier.as_str())
    }

    pub fn clear_preview_tier(&self) -> rusqlite::Result<()> {
        self.repository.clear_entitlement_value("preview_tier")
    }

    pub fn recent_transactions(&self, limit: usize) -> Vec<EntitlementTransaction> {
        self.repository
            .list_entitlement_transactions(limit)
            .unwrap_or_default()
    }
}

impl EntitlementProvider for LocalEntitlementProvider {
    fn snapshot(&self) -> EntitlementSnapshot {
        self.snapshot_at(unix_time())
    }
}

pub fn stack_duration_expiry(current_expires_at: Option<i64>, now_unix: i64, days: i64) -> i64 {
    let base = current_expires_at
        .filter(|&ts| ts > now_unix)
        .unwrap_or(now_unix);
    base + days.max(1) * 86_400
}

pub fn subtract_duration_expiry(
    current_expires_at: Option<i64>,
    now_unix: i64,
    days: i64,
) -> Option<i64> {
    let exp = current_expires_at?;
    let reduced = exp - days.max(1) * 86_400;
    if reduced <= now_unix {
        Some(now_unix)
    } else {
        Some(reduced)
    }
}

pub fn remaining_days_ceil(expires_at: i64, now_unix: i64) -> i64 {
    if expires_at <= now_unix {
        0
    } else {
        (expires_at - now_unix + 86_399) / 86_400
    }
}

pub fn normalize_pass_sku(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "pass_30d" | "30d" | "month" | "monthly" | PRODUCT_ID_PASS_30D => SKU_PASS_30D.to_string(),
        "pass_365d" | "365d" | "year" | "yearly" | PRODUCT_ID_PASS_365D => {
            SKU_PASS_365D.to_string()
        }
        _ => SKU_PASS_30D.to_string(),
    }
}

pub fn is_valid_pass_sku(raw: &str) -> bool {
    matches!(raw.trim(), SKU_PASS_30D | SKU_PASS_365D)
}

pub fn duration_days_for_sku(sku: &str) -> Option<i64> {
    match sku.trim() {
        SKU_PASS_30D => Some(DAYS_PASS_30D),
        SKU_PASS_365D => Some(DAYS_PASS_365D),
        _ => None,
    }
}

pub fn amount_fen_for_sku(sku: &str, quantity: i64) -> Option<i64> {
    let unit = match sku.trim() {
        SKU_PASS_30D => PRICE_FEN_PASS_30D,
        SKU_PASS_365D => PRICE_FEN_PASS_365D,
        _ => return None,
    };
    let qty = quantity.clamp(1, 12);
    Some(unit * qty)
}

pub fn default_product_id_for_plan(plan_code: &str) -> Option<&'static str> {
    match plan_code.trim() {
        SKU_PASS_30D => Some(PRODUCT_ID_PASS_30D),
        SKU_PASS_365D => Some(PRODUCT_ID_PASS_365D),
        _ => None,
    }
}

pub fn sku_for_product_id(product_id: &str) -> Option<&'static str> {
    match product_id.trim() {
        PRODUCT_ID_PASS_30D => Some(SKU_PASS_30D),
        PRODUCT_ID_PASS_365D => Some(SKU_PASS_365D),
        _ => None,
    }
}

pub fn plan_label(plan_code: &str) -> &'static str {
    match plan_code.trim() {
        SKU_PASS_30D => "Pro 30 天使用权",
        SKU_PASS_365D => "Pro 365 天使用权",
        "license" | "pass_custom" => "Pro 使用权兑换码",
        _ => "免费体验版",
    }
}

pub fn provider_label(provider: &str) -> &'static str {
    match provider.trim() {
        "alipay" | "alipay_page" | "alipay_wap" | "alipay_app" => "支付宝支付",
        "wechat" | "wechat_native" | "wechat_h5" | "wechat_jsapi" | "wechat_app" => "微信支付",
        "appstore" | "apple_iap" => "App Store 非续期购买",
        "license-key" | "license_code" => "兑换码激活",
        "sandbox" => "沙箱模拟支付",
        "cloud-account" => "云端账号同步",
        "preview-switch" => "本地预览开关",
        _ => "免费体验",
    }
}

pub fn mask_receipt_ref(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "—".to_string();
    }
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() <= 8 {
        return trimmed.to_string();
    }
    let head: String = chars.iter().take(4).collect();
    let tail: String = chars.iter().skip(chars.len() - 4).collect();
    format!("{head}••••{tail}")
}

/// Normalize a Chinese mainland or international E.164 phone number.
pub fn normalize_phone_e164(raw: &str) -> Option<String> {
    let cleaned: String = raw
        .trim()
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '+')
        .collect();
    if cleaned.is_empty() {
        return None;
    }
    if let Some(rest) = cleaned.strip_prefix("+86") {
        let digits: String = rest.chars().filter(|c| c.is_ascii_digit()).collect();
        if digits.len() == 11 && digits.starts_with('1') {
            return Some(format!("+86{digits}"));
        }
        return None;
    }
    if let Some(rest) = cleaned.strip_prefix('+') {
        let digits: String = rest.chars().filter(|c| c.is_ascii_digit()).collect();
        if (7..=15).contains(&digits.len()) {
            return Some(format!("+{digits}"));
        }
        return None;
    }
    let digits: String = cleaned.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() == 11 && digits.starts_with('1') {
        Some(format!("+86{digits}"))
    } else if digits.len() == 13 && digits.starts_with("861") {
        Some(format!("+{digits}"))
    } else {
        None
    }
}

pub fn mask_phone_display(phone_e164: &str) -> String {
    let local = phone_e164.strip_prefix("+86").unwrap_or(phone_e164);
    let chars: Vec<char> = local.chars().collect();
    if chars.len() >= 11 {
        let head: String = chars.iter().take(3).collect();
        let tail: String = chars.iter().skip(chars.len() - 4).collect();
        format!("{head}****{tail}")
    } else if chars.len() > 4 {
        let head: String = chars.iter().take(2).collect();
        let tail: String = chars.iter().skip(chars.len() - 2).collect();
        format!("{head}****{tail}")
    } else {
        phone_e164.to_string()
    }
}

pub fn normalize_email(raw: &str) -> Option<String> {
    let lower = raw.trim().to_ascii_lowercase();
    let (local, domain) = lower.split_once('@')?;
    if local.is_empty()
        || local.len() > 64
        || domain.len() < 3
        || domain.len() > 120
        || !domain.contains('.')
        || domain.starts_with('.')
        || domain.ends_with('.')
        || lower.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return None;
    }
    Some(lower)
}

pub fn format_unix_date(ts: i64) -> String {
    if ts <= 0 {
        return "—".to_string();
    }
    let days = (ts + 8 * 3600).div_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    (year, m as u32, d as u32)
}

#[derive(Clone, Copy, Debug)]
pub struct CommercialPlan {
    pub code: &'static str,
    pub product_id: Option<&'static str>,
    pub badge: &'static str,
    pub name: &'static str,
    pub price_display: &'static str,
    pub duration_days: i64,
    pub amount_fen: i64,
    pub billing_note: &'static str,
    pub summary: &'static str,
    pub highlights: &'static [&'static str],
}

pub fn commercial_plans() -> [CommercialPlan; 3] {
    [
        CommercialPlan {
            code: "free",
            product_id: None,
            badge: "免费起步",
            name: "免费体验版",
            price_display: "¥0",
            duration_days: 0,
            amount_fen: 0,
            billing_note: "永久免费",
            summary: "快速完成 40 题基础测评，认识 16 型人格百科与关系基础分",
            highlights: &[
                "40 题核心探索测评与基础四维比例",
                "4 项核心行为子维度预览与 16 型总览",
                "96 个领域专栏每篇前 2 节精简导读",
                "84+ 细分职业列表检索与个人匹配概括",
                "256 组关系协调度评级、五项基础分与双型对比",
                "最多保存 2 位亲友关系簿、1 个本地档案与全量 JSON 备份",
            ],
        },
        CommercialPlan {
            code: SKU_PASS_30D,
            product_id: Some(PRODUCT_ID_PASS_30D),
            badge: "灵活体验",
            name: "Pro 30 天使用权",
            price_display: "¥9.9",
            duration_days: DAYS_PASS_30D,
            amount_fen: PRICE_FEN_PASS_30D,
            billing_note: "/ 30 天 · 单次购买不自动续费 · 可叠加时长",
            summary: "适合当月深度测评、求职准备或关系集中复盘，全端账号即时同步",
            highlights: &[
                "80 / 120 / 200 题四层递进与 10 万+ 无限持续探索",
                "全 20 项 Step-II 行为子维度（含反偏好亮点）",
                "荣格八维雷达、5–8 阴影功能与 Loop/Grip 脱困方案",
                "96 个逐型深度专栏全量 576 节与 84+ 职业求职攻略",
                "256 组双向沟通、职场配合与五场景完整相处手册",
                "无限亲友关系簿 + 2–8 人团队分析仪 + 90 天成长打卡",
                "多角色独立档案 + 22 章 PDF/Word 报告与高清名片导出",
            ],
        },
        CommercialPlan {
            code: SKU_PASS_365D,
            product_id: Some(PRODUCT_ID_PASS_365D),
            badge: "超值推荐",
            name: "Pro 365 天使用权",
            price_display: "¥39.9",
            duration_days: DAYS_PASS_365D,
            amount_fen: PRICE_FEN_PASS_365D,
            billing_note: "/ 365 天 · 单次购买不自动续费 · 可叠加延长",
            summary: "折合每天不到 ¥0.11，全年畅享全端云同步与完整 Pro 深度工具",
            highlights: &[
                "包含 Pro 30 天使用权全部深度功能与全端云同步权益",
                "绑定手机号账号后在 Web、Android、iOS、平板、电脑全端通用",
                "支持一次买多份或随时续购，新购天数直接叠加到当前到期时间",
                "到期后不自动扣费，已保存测评记录、关系簿与日记永久保留",
            ],
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    #[test]
    fn plan_tier_parsing_and_commercial_catalog_invariants() {
        assert_eq!(PlanTier::parse("PRO"), Some(PlanTier::Pro));
        assert_eq!(PlanTier::parse(" free "), Some(PlanTier::Free));
        assert_eq!(PlanTier::parse("enterprise"), None);

        let plans = commercial_plans();
        assert_eq!(plans.len(), 3);
        assert!(plans.iter().all(|p| !p.highlights.is_empty()));
        assert_eq!(plans[1].code, SKU_PASS_30D);
        assert_eq!(plans[1].amount_fen, 990);
        assert_eq!(plans[1].duration_days, 30);
        assert_eq!(plans[1].product_id, Some(PRODUCT_ID_PASS_30D));
        assert_eq!(plans[2].code, SKU_PASS_365D);
        assert_eq!(plans[2].amount_fen, 3990);
        assert_eq!(plans[2].duration_days, 365);
        assert_eq!(plans[2].product_id, Some(PRODUCT_ID_PASS_365D));
    }

    #[test]
    fn phone_normalization_and_duration_stacking_invariants() {
        assert_eq!(
            normalize_phone_e164("13800138000"),
            Some("+8613800138000".into())
        );
        assert_eq!(
            normalize_phone_e164(" +86 138-0013-8000 "),
            Some("+8613800138000".into())
        );
        assert_eq!(normalize_phone_e164("12345"), None);
        assert_eq!(mask_phone_display("+8613800138000"), "138****8000");
        assert_eq!(
            normalize_email(" User@Example.COM "),
            Some("user@example.com".into())
        );
        assert_eq!(normalize_email("bad-email"), None);

        let now = 1_750_000_000;
        let first = stack_duration_expiry(None, now, 30);
        assert_eq!(first, now + 30 * 86_400);
        let stacked = stack_duration_expiry(Some(first), now + 86_400, 365);
        assert_eq!(stacked, first + 365 * 86_400);
    }

    #[test]
    fn snapshot_boundary_masking_and_duration_grant() {
        assert_eq!(mask_receipt_ref(""), "—");
        assert_eq!(mask_receipt_ref("ORD-1234"), "ORD-1234");
        assert_eq!(mask_receipt_ref("ORD-1234567890"), "ORD-••••7890");

        static NEXT_ID: AtomicU64 = AtomicU64::new(1);
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("mbti-ent-unit-{id}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let repo = SqliteAccountRepository::new(dir.join("mbti.sqlite3"));
        repo.initialize().unwrap();
        let provider = LocalEntitlementProvider::with_config(repo, CommercialConfig::default());

        let now = 1_750_000_000;
        assert!(provider
            .stack_duration_grant(
                "alipay",
                SKU_PASS_30D,
                "ORD-1",
                30,
                Some("ev_1"),
                "Pro 30d",
                now
            )
            .unwrap());
        // Replay blocked
        assert!(!provider
            .stack_duration_grant(
                "alipay",
                SKU_PASS_30D,
                "ORD-1",
                30,
                Some("ev_1"),
                "Pro 30d",
                now
            )
            .unwrap());
        let exp = now + 30 * 86_400;
        let before = provider.snapshot_at(exp - 1);
        assert_eq!(before.tier, PlanTier::Pro);
        assert_eq!(before.status, EntitlementStatus::Active);

        let exact = provider.snapshot_at(exp);
        assert_eq!(exact.tier, PlanTier::Free);
        assert_eq!(exact.status, EntitlementStatus::Expired);

        let _ = std::fs::remove_dir_all(dir);
    }
}
