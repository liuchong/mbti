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

pub const MIN_CHECKIN_PROOF_CHARS: usize = 8;

#[derive(Clone, Copy, Debug)]
pub struct GrowthStageGroup {
    pub index: usize,
    pub badge: &'static str,
    pub title: &'static str,
    pub window_label: &'static str,
    pub goal_hint: &'static str,
    pub range_start: usize,
    pub range_end: usize,
}

pub const GROWTH_STAGE_GROUPS: [GrowthStageGroup; 5] = [
    GrowthStageGroup {
        index: 0,
        badge: "第 1 周",
        title: "第 1 周 · 起步破冰",
        window_label: "第 1–7 天 · 选做 3 件小练习",
        goal_hint: "先把最核心的 3 个小动作做起来；完成至少 2 项后，自动解锁第 2 周。",
        range_start: 0,
        range_end: 3,
    },
    GrowthStageGroup {
        index: 1,
        badge: "第 2 周",
        title: "第 2 周 · 表达与协作",
        window_label: "第 8–14 天 · 3 件小练习",
        goal_hint: "把觉察带进真实对话与工作协作；完成至少 2 项后，解锁第 3 周。",
        range_start: 3,
        range_end: 6,
    },
    GrowthStageGroup {
        index: 2,
        badge: "第 3 周",
        title: "第 3 周 · 节律与能量管理",
        window_label: "第 15–21 天 · 3 件小练习",
        goal_hint: "照顾精力边界与压力恢复；完成至少 2 项后，解锁第 4 周。",
        range_start: 6,
        range_end: 9,
    },
    GrowthStageGroup {
        index: 3,
        badge: "第 4 周",
        title: "第 4 周 · 关系巩固与防崩盘",
        window_label: "第 22–30 天 · 3 件小练习",
        goal_hint: "把前 3 周有效做法固定成日常习惯，完成 30 天基础训练。",
        range_start: 9,
        range_end: 12,
    },
    GrowthStageGroup {
        index: 4,
        badge: "90 天里程碑",
        title: "第 1–3 个月 · 长期成果验收",
        window_label: "第 30 / 60 / 90 天 · 每月 1 个看得见的成果",
        goal_hint: "把每周小习惯沉淀成真正的长期能力与关系改变，随前 4 周进度逐月解锁。",
        range_start: 12,
        range_end: 15,
    },
];

pub fn growth_task_by_id(kind: &str, task_id: &str) -> Option<&'static GrowthTask> {
    growth_tasks_for(kind).iter().find(|t| t.task_id == task_id)
}

/// Returns `None` if the task is unlocked and ready for check-in,
/// or `Some(reason)` explaining exactly what must be completed first.
pub fn growth_task_lock_reason(
    kind: &str,
    task_id: &str,
    completed_ids: &std::collections::HashSet<String>,
) -> Option<String> {
    let tasks = growth_tasks_for(kind);
    let pos = tasks.iter().position(|t| t.task_id == task_id)?;
    let count_range = |start: usize, end: usize| -> usize {
        tasks[start..end]
            .iter()
            .filter(|t| completed_ids.contains(t.task_id))
            .count()
    };
    match pos {
        0..=2 => None, // Week 1 is always open
        3..=5 => {
            let done = count_range(0, 3);
            if done >= 2 {
                None
            } else {
                Some(format!("需先完成「第 1 周」至少 2 项（当前 {done}/2）"))
            }
        }
        6..=8 => {
            let done = count_range(3, 6);
            if done >= 2 {
                None
            } else {
                Some(format!("需先完成「第 2 周」至少 2 项（当前 {done}/2）"))
            }
        }
        9..=11 => {
            let done = count_range(6, 9);
            if done >= 2 {
                None
            } else {
                Some(format!("需先完成「第 3 周」至少 2 项（当前 {done}/2）"))
            }
        }
        12 => {
            // Month 1 milestone unlocks once user finishes at least 6 tasks across Weeks 1-4
            let done = count_range(0, 12);
            if done >= 6 {
                None
            } else {
                Some(format!("完成前 4 周至少 6 项后解锁（当前 {done}/6）"))
            }
        }
        13 => {
            // Month 2 milestone unlocks once Month 1 milestone is done and >= 8 tasks across Weeks 1-4
            let done = count_range(0, 12);
            if completed_ids.contains(tasks[12].task_id) && done >= 8 {
                None
            } else {
                Some(format!(
                    "完成「第 1 月里程碑」且前 4 周累计满 8 项后解锁（当前 {done}/8）"
                ))
            }
        }
        14 => {
            // Month 3 milestone unlocks after Month 2 milestone is done
            if completed_ids.contains(tasks[13].task_id) {
                None
            } else {
                Some("完成「第 2 月里程碑」后解锁".to_string())
            }
        }
        _ => None,
    }
}

pub fn growth_stage_lock_reason(
    kind: &str,
    stage_index: usize,
    completed_ids: &std::collections::HashSet<String>,
) -> Option<String> {
    let tasks = growth_tasks_for(kind);
    let group = GROWTH_STAGE_GROUPS.get(stage_index)?;
    growth_task_lock_reason(kind, tasks[group.range_start].task_id, completed_ids)
}

pub fn checkin_feeling_label(feeling: &str) -> &'static str {
    match feeling {
        "great" => "很有收获",
        "stretched" => "有点别扭但做到了",
        "retry" => "还想再练一次",
        _ => "已完成记录",
    }
}

/// Formats a Unix timestamp in Beijing time (UTC+8) as YYYY-MM-DD without extra dependencies.
pub fn format_cn_date(ts: i64) -> String {
    if ts <= 0 {
        return String::new();
    }
    let days = (ts + 8 * 3600).div_euclid(86_400);
    // Howard Hinnant's civil_from_days algorithm
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(m <= 2);
    format!("{year:04}-{m:02}-{d:02}")
}

pub fn plan_day_number(started_at: i64, now_ts: i64) -> i64 {
    if started_at <= 0 || now_ts <= started_at {
        1
    } else {
        let start_day = (started_at + 8 * 3600).div_euclid(86_400);
        let now_day = (now_ts + 8 * 3600).div_euclid(86_400);
        (now_day - start_day + 1).max(1)
    }
}
