use crate::account_store::SqliteAccountRepository;
use std::env;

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
pub enum FeatureGate {
    DeepAssessment,
    FacetsAndCognitive,
    FullTopicGuides,
    CareerExplorer,
    FullPairPlaybook,
    CircleAndTeamTools,
    GrowthJournal,
    ReportExportsAndCard,
}

impl FeatureGate {
    pub fn title(self) -> &'static str {
        match self {
            Self::DeepAssessment => "深度递进测评与无限持续探索",
            Self::FacetsAndCognitive => "20 项子维度剖面与荣格八维动力学",
            Self::FullTopicGuides => "96 个全领域逐型深度专栏",
            Self::CareerExplorer => "80+ 细分职业探索库与求职实战",
            Self::FullPairPlaybook => "256 组双向沟通、职场配合与五场景相处手册",
            Self::CircleAndTeamTools => "无限亲友关系簿与团队动力学分析仪",
            Self::GrowthJournal => "30/90 天成长打卡与自我观察日记",
            Self::ReportExportsAndCard => "22 章专业 PDF / Word 报告与高清名片海报",
        }
    }

    pub fn summary(self) -> &'static str {
        match self {
            Self::DeepAssessment => {
                "解锁 80 / 120 / 200 题四层完整校准与 200 题后无限持续情境探索，随时复用历史答案无损升级。"
            }
            Self::FacetsAndCognitive => {
                "查看 20 项行为子维度（含反偏好亮点）、荣格八维主栈与阴影功能、Loop 内耗与 Grip 高压脱困方案。"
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
                "启用按人格定制的 30/90 天微实验勾选清单与每日高能/消耗观察日记，形成长期可回看的个人成长证据。"
            }
            Self::ReportExportsAndCard => {
                "一键生成 22 章杂志级完整 PDF 与 Word（DOCX）专业档案以及 1080×1920 高清原创化身分享名片。"
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntitlementSnapshot {
    pub tier: PlanTier,
    pub source: String,
    pub provider: String,
    pub receipt_ref: Option<String>,
    pub expires_at: Option<i64>,
    pub is_preview_override: bool,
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
}

impl LocalEntitlementProvider {
    pub fn new(repository: SqliteAccountRepository) -> Self {
        Self { repository }
    }

    /// Standard purchase activation hook for StoreKit 2, Google Play Billing,
    /// or a verified web checkout callback.
    #[allow(dead_code)]
    pub fn activate_purchase(
        &self,
        provider: &str,
        receipt_ref: &str,
        expires_at: Option<i64>,
    ) -> rusqlite::Result<()> {
        self.repository
            .set_entitlement_value("active_tier", PlanTier::Pro.as_str())?;
        self.repository
            .set_entitlement_value("provider", provider)?;
        self.repository
            .set_entitlement_value("receipt_ref", receipt_ref)?;
        if let Some(ts) = expires_at {
            self.repository
                .set_entitlement_value("expires_at", &ts.to_string())?;
        } else {
            self.repository.clear_entitlement_value("expires_at")?;
        }
        self.repository.clear_entitlement_value("preview_tier")?;
        Ok(())
    }

    pub fn set_preview_tier(&self, tier: PlanTier) -> rusqlite::Result<()> {
        self.repository
            .set_entitlement_value("preview_tier", tier.as_str())
    }

    pub fn clear_preview_tier(&self) -> rusqlite::Result<()> {
        self.repository.clear_entitlement_value("preview_tier")
    }

    fn env_default_tier() -> PlanTier {
        env::var("MBTI_DEFAULT_TIER")
            .ok()
            .and_then(|value| PlanTier::parse(&value))
            .unwrap_or(PlanTier::Pro)
    }
}

impl EntitlementProvider for LocalEntitlementProvider {
    fn snapshot(&self) -> EntitlementSnapshot {
        let preview = self
            .repository
            .get_entitlement_value("preview_tier")
            .ok()
            .flatten()
            .and_then(|raw| PlanTier::parse(&raw));
        let stored_tier = self
            .repository
            .get_entitlement_value("active_tier")
            .ok()
            .flatten()
            .and_then(|raw| PlanTier::parse(&raw));
        let provider = self
            .repository
            .get_entitlement_value("provider")
            .ok()
            .flatten()
            .unwrap_or_else(|| "local-entitlement".to_string());
        let receipt_ref = self
            .repository
            .get_entitlement_value("receipt_ref")
            .ok()
            .flatten();
        let expires_at = self
            .repository
            .get_entitlement_value("expires_at")
            .ok()
            .flatten()
            .and_then(|raw| raw.parse::<i64>().ok());

        if let Some(tier) = preview {
            return EntitlementSnapshot {
                tier,
                source: "本地预览视角切换".to_string(),
                provider: "preview-switch".to_string(),
                receipt_ref,
                expires_at,
                is_preview_override: true,
            };
        }

        if let Some(tier) = stored_tier {
            return EntitlementSnapshot {
                tier,
                source: "已验证购买权益".to_string(),
                provider,
                receipt_ref,
                expires_at,
                is_preview_override: false,
            };
        }

        let default_tier = Self::env_default_tier();
        EntitlementSnapshot {
            tier: default_tier,
            source: if default_tier == PlanTier::Pro {
                "本地完整体验默认配置".to_string()
            } else {
                "公开售卖免费体验层".to_string()
            },
            provider,
            receipt_ref,
            expires_at,
            is_preview_override: false,
        }
    }
}

pub const FREE_CIRCLE_LIMIT: usize = 2;

#[derive(Clone, Copy, Debug)]
pub struct CommercialPlan {
    pub code: &'static str,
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
            badge: "免费起步",
            name: "免费体验版",
            price_display: "¥0",
            billing_note: "永久免费",
            summary: "快速认识基础偏好与 16 型图鉴",
            highlights: &[
                "40 题核心探索测评与基础四维比例",
                "16 型人格总览、原创化身与基础特征",
                "每型 6 大专题精简导读（前 2 节）",
                "256 组关系协调度评级与五项基础分",
                "最多保存 2 位亲友/同事关系簿",
                "本地 SQLite 离线保存与理论百科",
            ],
        },
        CommercialPlan {
            code: "pro_annual",
            badge: "年度畅享",
            name: "Pro 年度会员",
            price_display: "¥98",
            billing_note: "/ 年",
            summary: "适合持续自我观察、求职进阶与关系经营",
            highlights: &[
                "80 / 120 / 200 题四层递进与无限持续探索",
                "20 项 Step-II 风格子维度（含反偏好亮点）",
                "荣格八维雷达、5–8 阴影功能与 Loop/Grip 脱困",
                "96 个逐型定制深度专栏全量 576 节与实操话术",
                "80+ 细分职业探索库、避坑岗位与面试/转行手册",
                "256 组全深度双向沟通、职场配合、五场景与冲突脚本",
                "无限亲友关系簿 + 2–8 人团队动力学分析仪 + 成长打卡日记",
                "22 章专业 PDF / Word 报告、高清名片海报与全量 JSON 备份",
            ],
        },
        CommercialPlan {
            code: "pro_lifetime",
            badge: "推荐买断",
            name: "Pro 终身买断版",
            price_display: "¥198",
            billing_note: "一次性买断",
            summary: "一次买断永久解锁本地全量专业权益",
            highlights: &[
                "包含 Pro 年度会员全部专业测评、内容、工具与导出能力",
                "全部数据永久离线归你所有，支持任意导出与备份迁移",
                "支持多档案家庭/工作/伴侣独立管理与持续题库无限更新",
                "面向 App Store / Google Play 一次性买断与内购恢复标准接口",
            ],
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_tier_parsing_and_commercial_catalog_invariants() {
        assert_eq!(PlanTier::parse("PRO"), Some(PlanTier::Pro));
        assert_eq!(PlanTier::parse(" free "), Some(PlanTier::Free));
        assert_eq!(PlanTier::parse("enterprise"), None);

        let plans = commercial_plans();
        assert_eq!(plans.len(), 3);
        assert!(plans.iter().all(|p| !p.highlights.is_empty()));
    }
}
