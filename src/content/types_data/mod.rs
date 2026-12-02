mod analysts;
mod diplomats;
mod explorers;
mod sentinels;

#[derive(Clone, Copy, Debug)]
pub struct TraitDetail {
    pub title: &'static str,
    pub scene: &'static str,
    pub guidance: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct LoopGripGuide {
    pub name: &'static str,
    pub symptoms: &'static str,
    pub triggers: &'static str,
    pub recovery: &'static [&'static str],
}

#[derive(Clone, Copy, Debug)]
pub struct CommunicationGuide {
    pub style: &'static str,
    pub resonates: &'static str,
    pub dislikes: &'static str,
    pub motto: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct FamousFigure {
    pub name: &'static str,
    pub domain: &'static str,
    pub analysis: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct PersonalityProfile {
    pub kind: &'static str,
    pub name: &'static str,
    pub role: &'static str,
    pub role_slug: &'static str,
    pub avatar_name: &'static str,
    pub avatar_story: &'static str,
    pub tagline: &'static str,
    pub core_summary: &'static str,
    pub inner_motivation: &'static str,
    pub public_vs_private: (&'static str, &'static str),
    pub decision_mechanism: &'static str,
    pub strengths: &'static [TraitDetail],
    pub blindspots: &'static [TraitDetail],
    pub functions_conscious: [&'static str; 4],
    pub functions_shadow: [&'static str; 4],
    pub shadow_summary: &'static str,
    pub loop_pattern: LoopGripGuide,
    pub grip_pattern: LoopGripGuide,
    pub communication: CommunicationGuide,
    pub workplace_role: &'static str,
    pub relationship_core: &'static [&'static str],
    pub growth_core: &'static [&'static str],
    pub famous_figures: &'static [FamousFigure],
}

pub fn profile_for(kind: &str) -> &'static PersonalityProfile {
    match kind {
        "INTJ" => &analysts::INTJ,
        "INTP" => &analysts::INTP,
        "ENTJ" => &analysts::ENTJ,
        "ENTP" => &analysts::ENTP,
        "INFJ" => &diplomats::INFJ,
        "INFP" => &diplomats::INFP,
        "ENFJ" => &diplomats::ENFJ,
        "ENFP" => &diplomats::ENFP,
        "ISTJ" => &sentinels::ISTJ,
        "ISFJ" => &sentinels::ISFJ,
        "ESTJ" => &sentinels::ESTJ,
        "ESFJ" => &sentinels::ESFJ,
        "ISTP" => &explorers::ISTP,
        "ISFP" => &explorers::ISFP,
        "ESTP" => &explorers::ESTP,
        "ESFP" => &explorers::ESFP,
        _ => &analysts::INTP,
    }
}

pub fn all_profiles() -> [&'static PersonalityProfile; 16] {
    [
        &analysts::INTJ,
        &analysts::INTP,
        &analysts::ENTJ,
        &analysts::ENTP,
        &diplomats::INFJ,
        &diplomats::INFP,
        &diplomats::ENFJ,
        &diplomats::ENFP,
        &sentinels::ISTJ,
        &sentinels::ISFJ,
        &sentinels::ESTJ,
        &sentinels::ESFJ,
        &explorers::ISTP,
        &explorers::ISFP,
        &explorers::ESTP,
        &explorers::ESFP,
    ]
}
