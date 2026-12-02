mod analysts;
mod diplomats;
mod explorers;
mod sentinels;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TopicDomain {
    Career,
    Learning,
    Love,
    Life,
    Friendship,
    Growth,
}

impl TopicDomain {
    pub const ALL: [Self; 6] = [
        Self::Career,
        Self::Learning,
        Self::Love,
        Self::Life,
        Self::Friendship,
        Self::Growth,
    ];

    pub fn parse(slug: &str) -> Option<Self> {
        match slug {
            "career" => Some(Self::Career),
            "learning" => Some(Self::Learning),
            "love" => Some(Self::Love),
            "life" => Some(Self::Life),
            "friendship" => Some(Self::Friendship),
            "growth" => Some(Self::Growth),
            _ => None,
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            Self::Career => "career",
            Self::Learning => "learning",
            Self::Love => "love",
            Self::Life => "life",
            Self::Friendship => "friendship",
            Self::Growth => "growth",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Career => "职业与工作",
            Self::Learning => "学习与知识",
            Self::Love => "爱情与亲密",
            Self::Life => "生活与恢复",
            Self::Friendship => "交友与社交",
            Self::Growth => "个人成长与突破",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Career => "职业",
            Self::Learning => "学习",
            Self::Love => "爱情",
            Self::Life => "生活",
            Self::Friendship => "交友",
            Self::Growth => "成长",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Career => "◉",
            Self::Learning => "◈",
            Self::Love => "♡",
            Self::Life => "☼",
            Self::Friendship => "◌",
            Self::Growth => "△",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TopicSection {
    pub title: &'static str,
    pub analysis: &'static str,
    pub actions: &'static [&'static str],
}

#[derive(Clone, Copy, Debug)]
pub struct TopicPageContent {
    pub domain: TopicDomain,
    pub lead: &'static str,
    pub sections: &'static [TopicSection; 6],
}

#[derive(Clone, Copy, Debug)]
pub struct GrowthTask {
    pub task_id: &'static str,
    pub horizon: &'static str,
    pub phase_label: &'static str,
    pub title: &'static str,
    pub detail: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct TypeTopicBundle {
    pub kind: &'static str,
    pub career: TopicPageContent,
    pub learning: TopicPageContent,
    pub love: TopicPageContent,
    pub life: TopicPageContent,
    pub friendship: TopicPageContent,
    pub growth: TopicPageContent,
    pub growth_tasks: &'static [GrowthTask; 15],
}

pub fn bundle_for(kind: &str) -> &'static TypeTopicBundle {
    match kind {
        "INTJ" => &analysts::INTJ_TOPICS,
        "INTP" => &analysts::INTP_TOPICS,
        "ENTJ" => &analysts::ENTJ_TOPICS,
        "ENTP" => &analysts::ENTP_TOPICS,
        "INFJ" => &diplomats::INFJ_TOPICS,
        "INFP" => &diplomats::INFP_TOPICS,
        "ENFJ" => &diplomats::ENFJ_TOPICS,
        "ENFP" => &diplomats::ENFP_TOPICS,
        "ISTJ" => &sentinels::ISTJ_TOPICS,
        "ISFJ" => &sentinels::ISFJ_TOPICS,
        "ESTJ" => &sentinels::ESTJ_TOPICS,
        "ESFJ" => &sentinels::ESFJ_TOPICS,
        "ISTP" => &explorers::ISTP_TOPICS,
        "ISFP" => &explorers::ISFP_TOPICS,
        "ESTP" => &explorers::ESTP_TOPICS,
        "ESFP" => &explorers::ESFP_TOPICS,
        _ => &analysts::INTP_TOPICS,
    }
}

pub fn topic_content(kind: &str, domain: TopicDomain) -> &'static TopicPageContent {
    let bundle = bundle_for(kind);
    match domain {
        TopicDomain::Career => &bundle.career,
        TopicDomain::Learning => &bundle.learning,
        TopicDomain::Love => &bundle.love,
        TopicDomain::Life => &bundle.life,
        TopicDomain::Friendship => &bundle.friendship,
        TopicDomain::Growth => &bundle.growth,
    }
}

pub fn growth_tasks_for(kind: &str) -> &'static [GrowthTask; 15] {
    bundle_for(kind).growth_tasks
}
