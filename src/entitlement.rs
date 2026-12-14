use crate::account_store::{unix_time, EntitlementTransaction, SqliteAccountRepository};
use std::env;

pub const PRODUCT_ID_PRO_ANNUAL: &str = "com.liuchong.mbti.pro.annual";
pub const PRODUCT_ID_PRO_LIFETIME: &str = "com.liuchong.mbti.pro.lifetime";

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
    "auto_renew",
];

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
            Self::Pro => "Pro 专业版",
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
    pub default_tier: PlanTier,
    pub preview_switch_enabled: bool,
    pub checkout_annual_url: Option<String>,
    pub checkout_lifetime_url: Option<String>,
    pub customer_portal_url: Option<String>,
    pub support_email: Option<String>,
    pub webhook_secret: Option<String>,
    pub license_pubkey_hex: Option<String>,
    pub license_signing_key_hex: Option<String>,
}

impl Default for CommercialConfig {
    fn default() -> Self {
        Self {
            default_tier: PlanTier::Free,
            preview_switch_enabled: false,
            checkout_annual_url: None,
            checkout_lifetime_url: None,
            customer_portal_url: None,
            support_email: None,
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
            default_tier,
            preview_switch_enabled,
            checkout_annual_url: safe_http_url(env_non_empty("MBTI_CHECKOUT_ANNUAL_URL")),
            checkout_lifetime_url: safe_http_url(env_non_empty("MBTI_CHECKOUT_LIFETIME_URL")),
            customer_portal_url: safe_http_url(env_non_empty("MBTI_CUSTOMER_PORTAL_URL")),
            support_email: env_non_empty("MBTI_SUPPORT_EMAIL"),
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
    candidate.filter(|url| url.starts_with("https://") || url.starts_with("http://"))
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
    pub auto_renew: bool,
    pub is_preview_override: bool,
    pub preview_switch_enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PurchaseGrant {
    pub provider: String,
    pub plan_code: String,
    pub product_id: String,
    pub receipt_ref: String,
    pub purchased_at: i64,
    pub expires_at: Option<i64>,
    pub auto_renew: bool,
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

        let stored_tier = self
            .repository
            .get_entitlement_value("active_tier")
            .ok()
            .flatten()
            .and_then(|raw| PlanTier::parse(&raw));
        let stored_status = self
            .repository
            .get_entitlement_value("active_status")
            .ok()
            .flatten();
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
        let auto_renew = self
            .repository
            .get_entitlement_value("auto_renew")
            .ok()
            .flatten()
            .map(|raw| raw == "1" || raw.eq_ignore_ascii_case("true"))
            .unwrap_or(false);

        if let Some(tier) = preview {
            return EntitlementSnapshot {
                tier,
                status: EntitlementStatus::Preview,
                plan_code: if tier == PlanTier::Pro {
                    "pro_preview".to_string()
                } else {
                    "free".to_string()
                },
                product_id,
                source: "开发预览视角".to_string(),
                provider: "preview-switch".to_string(),
                receipt_ref,
                purchased_at,
                expires_at,
                auto_renew: false,
                is_preview_override: true,
                preview_switch_enabled: self.config.preview_switch_enabled,
            };
        }

        if stored_status.as_deref() == Some("revoked") {
            return EntitlementSnapshot {
                tier: PlanTier::Free,
                status: EntitlementStatus::Revoked,
                plan_code: "free".to_string(),
                product_id,
                source: "原购买已退款或撤销，当前为免费体验层".to_string(),
                provider,
                receipt_ref,
                purchased_at,
                expires_at,
                auto_renew: false,
                is_preview_override: false,
                preview_switch_enabled: self.config.preview_switch_enabled,
            };
        }

        if stored_status.as_deref() == Some("expired") {
            return EntitlementSnapshot {
                tier: PlanTier::Free,
                status: EntitlementStatus::Expired,
                plan_code: "free".to_string(),
                product_id,
                source: "Pro 订阅已到期，历史记录完整保留，续费后恢复深度功能".to_string(),
                provider,
                receipt_ref,
                purchased_at,
                expires_at,
                auto_renew: false,
                is_preview_override: false,
                preview_switch_enabled: self.config.preview_switch_enabled,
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
                        source: "Pro 订阅已到期，历史记录完整保留，续费后恢复深度功能".to_string(),
                        provider,
                        receipt_ref,
                        purchased_at,
                        expires_at,
                        auto_renew: false,
                        is_preview_override: false,
                        preview_switch_enabled: self.config.preview_switch_enabled,
                    };
                }
            }
            let effective_plan = plan_code.unwrap_or_else(|| {
                if expires_at.is_some() {
                    "pro_annual".to_string()
                } else {
                    "pro_lifetime".to_string()
                }
            });
            let source = match expires_at {
                Some(exp) => format!(
                    "{}有效至 {}",
                    plan_label(&effective_plan),
                    format_unix_date(exp)
                ),
                None => format!("{}永久有效", plan_label(&effective_plan)),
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
                auto_renew,
                is_preview_override: false,
                preview_switch_enabled: self.config.preview_switch_enabled,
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
                "pro_lifetime".to_string()
            } else {
                "free".to_string()
            },
            product_id: None,
            source: if default_tier == PlanTier::Pro {
                "已默认开启完整专业版".to_string()
            } else {
                "当前使用免费体验层，升级 Pro 解锁全部深度能力".to_string()
            },
            provider,
            receipt_ref: None,
            purchased_at: None,
            expires_at: None,
            auto_renew: false,
            is_preview_override: false,
            preview_switch_enabled: self.config.preview_switch_enabled,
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
        let plan_code = normalize_plan_code(&grant.plan_code, grant.expires_at);
        let product_id = if grant.product_id.trim().is_empty() {
            default_product_id_for_plan(&plan_code).to_string()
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
        self.repository
            .set_entitlement_value("auto_renew", if grant.auto_renew { "1" } else { "0" })?;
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

    /// Standard purchase activation hook for StoreKit 2, Google Play Billing,
    /// or a verified web checkout callback.
    pub fn activate_purchase(
        &self,
        provider: &str,
        receipt_ref: &str,
        expires_at: Option<i64>,
    ) -> rusqlite::Result<()> {
        let plan_code = if expires_at.is_some() {
            "pro_annual"
        } else {
            "pro_lifetime"
        };
        let product_id = default_product_id_for_plan(plan_code);
        let _ = self.activate_grant(&PurchaseGrant {
            provider: provider.to_string(),
            plan_code: plan_code.to_string(),
            product_id: product_id.to_string(),
            receipt_ref: receipt_ref.to_string(),
            purchased_at: unix_time(),
            expires_at,
            auto_renew: expires_at.is_some(),
            event_id: None,
            note: "激活专业版权益".to_string(),
        })?;
        Ok(())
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
        let matches_active = current_provider == provider
            || (!receipt_ref.trim().is_empty() && current_receipt == receipt_ref.trim());
        if matches_active {
            self.repository
                .set_entitlement_value("active_tier", PlanTier::Free.as_str())?;
            self.repository
                .set_entitlement_value("active_status", "revoked")?;
            self.repository.set_entitlement_value("auto_renew", "0")?;
        }
        let plan_code = self
            .repository
            .get_entitlement_value("plan_code")?
            .unwrap_or_else(|| "pro_annual".to_string());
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

    pub fn mark_expired(
        &self,
        provider: &str,
        receipt_ref: &str,
        expires_at: Option<i64>,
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
                .set_entitlement_value("active_status", "expired")?;
            self.repository.set_entitlement_value("auto_renew", "0")?;
            if let Some(ts) = expires_at {
                self.repository
                    .set_entitlement_value("expires_at", &ts.to_string())?;
            }
        }
        let plan_code = self
            .repository
            .get_entitlement_value("plan_code")?
            .unwrap_or_else(|| "pro_annual".to_string());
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
                action: "expire".to_string(),
                receipt_ref: receipt_ref.trim().to_string(),
                purchased_at: unix_time(),
                expires_at,
                note: reason.to_string(),
                created_at: unix_time(),
            })?;
        Ok(true)
    }

    /// Reconciles native app store entitlements without clobbering offline
    /// license keys or unrelated provider grants.
    pub fn sync_store_entitlement(
        &self,
        provider: &str,
        grant: Option<&PurchaseGrant>,
        clear_reason: &str,
    ) -> rusqlite::Result<()> {
        if let Some(grant) = grant {
            let _ = self.activate_grant(grant)?;
            return Ok(());
        }
        let current_provider = self
            .repository
            .get_entitlement_value("provider")?
            .unwrap_or_default();
        if current_provider == provider {
            let current_receipt = self
                .repository
                .get_entitlement_value("receipt_ref")?
                .unwrap_or_default();
            let current_plan = self
                .repository
                .get_entitlement_value("plan_code")?
                .unwrap_or_else(|| "free".to_string());
            let current_product = self
                .repository
                .get_entitlement_value("product_id")?
                .unwrap_or_default();
            self.repository
                .clear_entitlement_keys(ALL_ENTITLEMENT_STATE_KEYS)?;
            let _ = self
                .repository
                .record_entitlement_transaction(&EntitlementTransaction {
                    id: String::new(),
                    event_id: None,
                    provider: provider.trim().to_string(),
                    plan_code: current_plan,
                    product_id: current_product,
                    action: "sync_clear".to_string(),
                    receipt_ref: current_receipt,
                    purchased_at: unix_time(),
                    expires_at: None,
                    note: clear_reason.to_string(),
                    created_at: unix_time(),
                });
        }
        Ok(())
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

pub fn normalize_plan_code(raw: &str, expires_at: Option<i64>) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "pro_annual" | "annual" | "yearly" => "pro_annual".to_string(),
        "pro_lifetime" | "lifetime" => "pro_lifetime".to_string(),
        _ if expires_at.is_some() => "pro_annual".to_string(),
        _ => "pro_lifetime".to_string(),
    }
}

pub fn default_product_id_for_plan(plan_code: &str) -> &'static str {
    match plan_code {
        "pro_annual" => PRODUCT_ID_PRO_ANNUAL,
        _ => PRODUCT_ID_PRO_LIFETIME,
    }
}

pub fn plan_label(plan_code: &str) -> &'static str {
    match plan_code {
        "pro_annual" => "Pro 年度会员",
        "pro_lifetime" => "Pro 终身买断版",
        "pro_preview" => "Pro 预览体验",
        _ => "免费体验版",
    }
}

pub fn provider_label(provider: &str) -> &'static str {
    match provider {
        "appstore" => "App Store 内购",
        "googleplay" => "Google Play 内购",
        "license-key" => "离线签名授权码",
        "web-webhook" => "Web 在线订单",
        "preview-switch" => "本地预览开关",
        _ => "未激活",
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
            billing_note: "永久免费",
            summary: "快速认识基础偏好、16 型图鉴与核心关系指标",
            highlights: &[
                "40 题核心探索测评与基础四维比例",
                "4 项核心行为子维度预览与 16 型总览/优势盲点",
                "96 个领域专栏每篇前 2 节精简导读",
                "84+ 细分职业列表检索与个人匹配概括",
                "256 组关系协调度评级、五项基础分与双型对比",
                "最多保存 2 位亲友关系簿、1 个本地档案与永久免费 JSON 备份",
            ],
        },
        CommercialPlan {
            code: "pro_annual",
            product_id: Some(PRODUCT_ID_PRO_ANNUAL),
            badge: "年度畅享",
            name: "Pro 年度会员",
            price_display: "¥98",
            billing_note: "/ 年（自动续订，随时取消）",
            summary: "适合持续自我观察、求职进阶与日常关系经营",
            highlights: &[
                "80 / 120 / 200 题四层递进与 10 万+ 无限持续探索",
                "全 20 项 Step-II 行为子维度（含反偏好独特亮点）",
                "荣格八维雷达、5–8 阴影功能与 Loop/Grip 高压脱困",
                "96 个逐型定制深度专栏全量 576 节与实操话术",
                "84+ 细分职业完整说明书、避坑岗位、简历面试与转行实验",
                "256 组全深度双向沟通、职场配合、五场景与冲突修复脚本",
                "无限亲友关系簿 + 2–8 人团队分析仪 + 90 天成长打卡日记",
                "多角色独立档案 + 22 章 PDF/Word 报告与高清名片海报",
            ],
        },
        CommercialPlan {
            code: "pro_lifetime",
            product_id: Some(PRODUCT_ID_PRO_LIFETIME),
            badge: "推荐买断",
            name: "Pro 终身买断版",
            price_display: "¥198",
            billing_note: "一次性买断 · 永久有效",
            summary: "一次付费永久解锁全部本地专业能力，无后续续费压力",
            highlights: &[
                "包含 Pro 年度会员全部深度测评、百科、工具与导出能力",
                "一次买断永久生效，支持跨设备恢复购买与离线授权码",
                "全部数据永久离线归你所有，支持任意导出与 JSON 备份迁移",
                "支持多档案家庭/工作/伴侣独立管理与后续题库持续更新",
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
        assert_eq!(plans[1].product_id, Some(PRODUCT_ID_PRO_ANNUAL));
        assert_eq!(plans[2].product_id, Some(PRODUCT_ID_PRO_LIFETIME));
    }

    #[test]
    fn snapshot_boundary_masking_and_store_sync_isolation() {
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
        let exp = now + 1000;
        provider
            .activate_grant(&PurchaseGrant {
                provider: "appstore".to_string(),
                plan_code: "pro_annual".to_string(),
                product_id: PRODUCT_ID_PRO_ANNUAL.to_string(),
                receipt_ref: "APP-001".to_string(),
                purchased_at: now,
                expires_at: Some(exp),
                auto_renew: true,
                event_id: None,
                note: "sub".to_string(),
            })
            .unwrap();
        let before = provider.snapshot_at(exp - 1);
        assert_eq!(before.tier, PlanTier::Pro);
        assert_eq!(before.status, EntitlementStatus::Active);

        let exact = provider.snapshot_at(exp);
        assert_eq!(exact.tier, PlanTier::Free);
        assert_eq!(exact.status, EntitlementStatus::Expired);

        // Clearing matching store clears state; unrelated store clear preserves license-key
        provider
            .sync_store_entitlement("appstore", None, "refunded")
            .unwrap();
        assert_eq!(provider.snapshot_at(now).tier, PlanTier::Free);

        provider
            .activate_grant(&PurchaseGrant {
                provider: "license-key".to_string(),
                plan_code: "pro_lifetime".to_string(),
                product_id: PRODUCT_ID_PRO_LIFETIME.to_string(),
                receipt_ref: "ORD-LIC-999".to_string(),
                purchased_at: now,
                expires_at: None,
                auto_renew: false,
                event_id: None,
                note: "offline".to_string(),
            })
            .unwrap();
        provider
            .sync_store_entitlement("googleplay", None, "no play")
            .unwrap();
        assert_eq!(provider.snapshot_at(now).tier, PlanTier::Pro);

        let _ = std::fs::remove_dir_all(dir);
    }
}
