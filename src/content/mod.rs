pub mod careers;
pub mod compare;
pub mod compatibility;
pub mod team;
pub mod topics;
pub mod types_data;

pub use careers::{
    all_careers, career_by_slug, career_fit_for_type, career_profile_for, category_label,
    filter_careers, recommended_careers_for, CareerCategoryMeta, CareerEntry, CareerFitAssessment,
    PitfallCareer, TypeCareerProfile, WorkEnvironmentProfile, CAREER_CATEGORIES,
};
pub use compare::{
    compare_types, CompareAnalysis, CompareRow, ConfusingPreset, SelfCheckPrompt, CONFUSING_PRESETS,
};
pub use compatibility::{
    analyze_pair, classify_intertype, harmony_tier_for, ranked_compatibility_groups,
    CollaborationPlaybook, CommPlaybook, CompatibilityScores, HarmonyTier, IntertypeRelation,
    MisunderstandingRow, PairAnalysis, RankedCompatibilityGroup, RankedPartnerSummary,
    ScenarioDeepGuide, PERSONALITY_KINDS_ORDER,
};
pub use team::{
    analyze_team, AxisDistribution, FunctionCoverage, RoleShare, TeamAnalysis, TeamPairHighlight,
};
pub use topics::{
    bundle_for, checkin_feeling_label, format_cn_date, growth_stage_lock_reason, growth_task_by_id,
    growth_task_lock_reason, growth_tasks_for, plan_day_number, topic_content, GrowthStageGroup,
    GrowthTask, TopicDomain, TopicPageContent, TopicSection, TypeTopicBundle, GROWTH_STAGE_GROUPS,
    MIN_CHECKIN_PROOF_CHARS,
};
pub use types_data::{
    all_profiles, profile_for, CommunicationGuide, FamousFigure, LoopGripGuide, PersonalityProfile,
    TraitDetail,
};

pub const PERSONALITY_KINDS: [&str; 16] = PERSONALITY_KINDS_ORDER;

pub const PERSONALITY_ATLAS: &[u8] = include_bytes!("../../assets/personality-atlas.png");
pub const MBTI_ICON_SVG: &str = include_str!("../../assets/mbti-icon.svg");
pub const MBTI_LOGO_SVG: &str = include_str!("../../assets/mbti-logo.svg");

pub fn valid_kind(kind: &str) -> bool {
    PERSONALITY_KINDS.contains(&kind)
}

pub fn valid_type_topic(topic: &str) -> bool {
    TopicDomain::parse(topic).is_some()
}

pub fn valid_service_topic(topic: &str) -> bool {
    matches!(
        topic,
        "career" | "learning" | "love" | "life" | "friendship" | "growth"
    )
}

pub fn topic_label(topic: &str) -> &'static str {
    TopicDomain::parse(topic)
        .map(TopicDomain::label)
        .unwrap_or("深度指南")
}

pub fn topic_short_label(topic: &str) -> &'static str {
    TopicDomain::parse(topic)
        .map(TopicDomain::short_label)
        .unwrap_or("指南")
}

pub fn topic_icon(topic: &str) -> &'static str {
    TopicDomain::parse(topic)
        .map(TopicDomain::icon)
        .unwrap_or("◦")
}

pub fn role_class(kind: &str) -> &'static str {
    profile_for(kind).role_slug
}

pub fn role_accent_hex(kind: &str) -> &'static str {
    match role_class(kind) {
        "analysts" => "#6d59a8",
        "diplomats" => "#2f8f83",
        "sentinels" => "#356e9c",
        _ => "#b87a24",
    }
}

pub fn relation_role_label(role: &str) -> &'static str {
    match role {
        "partner" => "伴侣",
        "friend" => "挚友",
        "colleague" => "同事",
        "manager" => "上级",
        "report" => "下属",
        "family" => "家人",
        "study" => "学习搭档",
        _ => "联系人",
    }
}

pub fn energy_level_label(level: &str) -> &'static str {
    match level {
        "high" => "高能充能",
        "drained" => "明显消耗",
        _ => "平稳如常",
    }
}

pub fn atlas_style(kind: &str) -> &'static str {
    match kind {
        "INTJ" => "--atlas-x:0%;--atlas-y:0%;",
        "INTP" => "--atlas-x:33.3333%;--atlas-y:0%;",
        "ENTJ" => "--atlas-x:66.6667%;--atlas-y:0%;",
        "ENTP" => "--atlas-x:100%;--atlas-y:0%;",
        "INFJ" => "--atlas-x:0%;--atlas-y:33.3333%;",
        "INFP" => "--atlas-x:33.3333%;--atlas-y:33.3333%;",
        "ENFJ" => "--atlas-x:66.6667%;--atlas-y:33.3333%;",
        "ENFP" => "--atlas-x:100%;--atlas-y:33.3333%;",
        "ISTJ" => "--atlas-x:0%;--atlas-y:66.6667%;",
        "ISFJ" => "--atlas-x:33.3333%;--atlas-y:66.6667%;",
        "ESTJ" => "--atlas-x:66.6667%;--atlas-y:66.6667%;",
        "ESFJ" => "--atlas-x:100%;--atlas-y:66.6667%;",
        "ISTP" => "--atlas-x:0%;--atlas-y:100%;",
        "ISFP" => "--atlas-x:33.3333%;--atlas-y:100%;",
        "ESTP" => "--atlas-x:66.6667%;--atlas-y:100%;",
        "ESFP" => "--atlas-x:100%;--atlas-y:100%;",
        _ => "--atlas-x:0%;--atlas-y:0%;",
    }
}

pub fn personality_avatar_asset(kind: &str) -> Option<&'static [u8]> {
    match kind.to_ascii_uppercase().as_str() {
        "INTJ" => Some(include_bytes!("../../assets/personality-avatars/intj.webp")),
        "INTP" => Some(include_bytes!("../../assets/personality-avatars/intp.webp")),
        "ENTJ" => Some(include_bytes!("../../assets/personality-avatars/entj.webp")),
        "ENTP" => Some(include_bytes!("../../assets/personality-avatars/entp.webp")),
        "INFJ" => Some(include_bytes!("../../assets/personality-avatars/infj.webp")),
        "INFP" => Some(include_bytes!("../../assets/personality-avatars/infp.webp")),
        "ENFJ" => Some(include_bytes!("../../assets/personality-avatars/enfj.webp")),
        "ENFP" => Some(include_bytes!("../../assets/personality-avatars/enfp.webp")),
        "ISTJ" => Some(include_bytes!("../../assets/personality-avatars/istj.webp")),
        "ISFJ" => Some(include_bytes!("../../assets/personality-avatars/isfj.webp")),
        "ESTJ" => Some(include_bytes!("../../assets/personality-avatars/estj.webp")),
        "ESFJ" => Some(include_bytes!("../../assets/personality-avatars/esfj.webp")),
        "ISTP" => Some(include_bytes!("../../assets/personality-avatars/istp.webp")),
        "ISFP" => Some(include_bytes!("../../assets/personality-avatars/isfp.webp")),
        "ESTP" => Some(include_bytes!("../../assets/personality-avatars/estp.webp")),
        "ESFP" => Some(include_bytes!("../../assets/personality-avatars/esfp.webp")),
        _ => None,
    }
}
