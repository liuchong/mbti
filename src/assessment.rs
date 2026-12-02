use crate::content::types_data::{profile_for, PersonalityProfile};
use std::collections::{hash_map::DefaultHasher, HashMap};
use std::hash::{Hash, Hasher};

#[path = "assessment_bank.rs"]
mod bank;

pub use bank::{all_questions, continuous_question, pair_index};

#[derive(Clone, Copy)]
pub struct Question {
    pub id: &'static str,
    pub left: char,
    pub right: char,
    pub scene: &'static str,
    pub prompt: &'static str,
    pub left_label: &'static str,
    pub right_label: &'static str,
}

#[derive(Clone, Debug)]
pub struct TestQuestion {
    pub id: String,
    pub left: char,
    pub right: char,
    pub scene: String,
    pub prompt: String,
    pub left_label: String,
    pub right_label: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pair {
    EI,
    SN,
    TF,
    JP,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestionStage {
    Core,
    Context,
    Contrast,
    Calibration,
    Continuous,
}

impl QuestionStage {
    pub fn slug(self) -> &'static str {
        match self {
            Self::Core => "core",
            Self::Context => "context",
            Self::Contrast => "contrast",
            Self::Calibration => "calibration",
            Self::Continuous => "continuous",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Core => "核心偏好",
            Self::Context => "跨场景稳定性",
            Self::Contrast => "相近倾向辨析",
            Self::Calibration => "压力与反向校准",
            Self::Continuous => "持续探索",
        }
    }

    pub fn summary(self) -> &'static str {
        match self {
            Self::Core => "识别四个维度中最自然、最稳定的基础偏好。",
            Self::Context => "把同一偏好放进学习、工作、关系与独处等不同情境复核。",
            Self::Contrast => "用更接近、更难二选一的行为对照，辨别边界与弱偏好。",
            Self::Calibration => "加入压力状态、反向表述和低频场景，降低迎合式作答的影响。",
            Self::Continuous => "从完整基线继续采样新的生活情境；每完成一组，立即更新人格画像。",
        }
    }
}

#[derive(Clone, Debug)]
pub struct StagedQuestion {
    pub question: TestQuestion,
    pub stage: QuestionStage,
}

pub const QUESTION_COUNT_OPTIONS: [usize; 4] = [40, 80, 120, 200];
pub const DEFAULT_QUESTION_COUNT: usize = 80;
pub const CONTINUOUS_BASE_COUNT: usize = 200;
pub const CONTINUOUS_BATCH_SIZE: usize = 20;

pub const CORE_ORDINALS: &[usize] = &[0, 1, 2, 4, 6, 8, 10, 12, 16, 18];
pub const CONTEXT_ORDINALS: &[usize] = &[3, 5, 7, 9, 11, 13, 17, 19, 20, 22];
pub const CONTRAST_ORDINALS: &[usize] = &[14, 15, 21, 23, 24, 25, 26, 27, 28, 29];
pub const CALIBRATION_ORDINALS: &[usize] = &[
    30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49,
];

#[derive(Clone, Copy, Debug)]
pub struct DimensionResult {
    pub left: char,
    pub right: char,
    pub left_score: f32,
    pub right_score: f32,
    pub winner: char,
    pub percent: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct FacetMeta {
    pub id: &'static str,
    pub axis_index: usize,
    pub left_char: char,
    pub right_char: char,
    pub name: &'static str,
    pub left_label: &'static str,
    pub right_label: &'static str,
    pub summary: &'static str,
}

pub const FACET_METAS: [FacetMeta; 20] = [
    // E / I (0..5)
    FacetMeta {
        id: "ei_initiate",
        axis_index: 0,
        left_char: 'E',
        right_char: 'I',
        name: "社交启动方式",
        left_label: "主动发起",
        right_label: "谨慎观察",
        summary: "进入陌生场合时，更习惯先破冰建立接触，还是先观察氛围与规则。",
    },
    FacetMeta {
        id: "ei_express",
        axis_index: 0,
        left_char: 'E',
        right_char: 'I',
        name: "思维与情绪出口",
        left_label: "边说边想",
        right_label: "先思后言",
        summary: "想法刚冒头时，更靠说出来厘清结构，还是在内部推演成熟后再表达。",
    },
    FacetMeta {
        id: "ei_breadth",
        axis_index: 0,
        left_char: 'E',
        right_char: 'I',
        name: "人际连接半径",
        left_label: "广泛连接",
        right_label: "少数深交",
        summary: "更喜欢保持宽广开放的人脉与群聊流动，还是把精力集中在极少数深交关系。",
    },
    FacetMeta {
        id: "ei_energy",
        axis_index: 0,
        left_char: 'E',
        right_char: 'I',
        name: "能量恢复来源",
        left_label: "互动充能",
        right_label: "独处恢复",
        summary: "疲惫或高强度工作后，通过热闹交流恢复活力，还是靠安静独处重新回血。",
    },
    FacetMeta {
        id: "ei_collab",
        axis_index: 0,
        left_char: 'E',
        right_char: 'I',
        name: "任务协作节奏",
        left_label: "公开协作",
        right_label: "独立深耕",
        summary: "推进工作时更偏好边同步边讨论，还是先低打扰独立产出完整方案。",
    },
    // S / N (5..10)
    FacetMeta {
        id: "sn_grounding",
        axis_index: 1,
        left_char: 'S',
        right_char: 'N',
        name: "信息优先入口",
        left_label: "事实证据",
        right_label: "模式趋势",
        summary: "面对新议题时，首先核对可观察事实与历史数据，还是先抽取隐含规律与走势。",
    },
    FacetMeta {
        id: "sn_detail",
        axis_index: 1,
        left_char: 'S',
        right_char: 'N',
        name: "观察粒度与表达",
        left_label: "具体细节",
        right_label: "抽象框架",
        summary: "阐述观点时自然使用案例、参数与步骤，还是概念模型、比喻与底层结构。",
    },
    FacetMeta {
        id: "sn_method",
        axis_index: 1,
        left_char: 'S',
        right_char: 'N',
        name: "方案与学习路径",
        left_label: "成熟路径",
        right_label: "创新假设",
        summary: "更信赖经实践检验的可靠流程，还是先提出跨界假设与新玩法再验证。",
    },
    FacetMeta {
        id: "sn_present",
        axis_index: 1,
        left_char: 'S',
        right_char: 'N',
        name: "时间注意力视野",
        left_label: "当下落地",
        right_label: "未来可能",
        summary: "更关注眼前可交付的真实成果与约束，还是着眼未来数年的演化空间。",
    },
    FacetMeta {
        id: "sn_memory",
        axis_index: 1,
        left_char: 'S',
        right_char: 'N',
        name: "记忆与洞察方式",
        left_label: "经验复盘",
        right_label: "意义联想",
        summary: "回看往事时记得清具体经过与顺序，还是更记住背后的隐喻与象征意义。",
    },
    // T / F (10..15)
    FacetMeta {
        id: "tf_logic",
        axis_index: 2,
        left_char: 'T',
        right_char: 'F',
        name: "核心决策标尺",
        left_label: "逻辑原则",
        right_label: "价值处境",
        summary: "做关键取舍时，先检验因果链与效率标准，还是先评估人的处境与核心价值。",
    },
    FacetMeta {
        id: "tf_feedback",
        axis_index: 2,
        left_char: 'T',
        right_char: 'F',
        name: "沟通反馈方式",
        left_label: "直白修正",
        right_label: "温和照顾",
        summary: "指出问题时倾向直接切中要害，还是先照顾对方情绪与接受度再温和建议。",
    },
    FacetMeta {
        id: "tf_fairness",
        axis_index: 2,
        left_char: 'T',
        right_char: 'F',
        name: "公平观与取舍",
        left_label: "规则公平",
        right_label: "个体体谅",
        summary: "更认可统一透明、一视同仁的规则，还是结合个人特殊处境做人性化斟酌。",
    },
    FacetMeta {
        id: "tf_conflict",
        axis_index: 2,
        left_char: 'T',
        right_char: 'F',
        name: "冲突处理策略",
        left_label: "辩证对事",
        right_label: "关系护航",
        summary: "出现分歧时愿为结论清晰承受张力，还是优先修复信任氛围再推进共识。",
    },
    FacetMeta {
        id: "tf_persuasion",
        axis_index: 2,
        left_char: 'T',
        right_char: 'F',
        name: "说服与激励机制",
        left_label: "论据驱动",
        right_label: "共鸣驱动",
        summary: "更容易被严密推导与数据打动，还是被真实故事、使命感与人与人的连接打动。",
    },
    // J / P (15..20)
    FacetMeta {
        id: "jp_planning",
        axis_index: 3,
        left_char: 'J',
        right_char: 'P',
        name: "计划与启动方式",
        left_label: "前置规划",
        right_label: "动态探索",
        summary: "动手前先定好里程碑与路径，还是边干边根据现场反馈演化方向。",
    },
    FacetMeta {
        id: "jp_closure",
        axis_index: 3,
        left_char: 'J',
        right_char: 'P',
        name: "决策收束倾向",
        left_label: "及早定案",
        right_label: "保留弹性",
        summary: "快速敲定方案关闭悬念更安心，还是保留调整空间等待更优信息更有活力。",
    },
    FacetMeta {
        id: "jp_rhythm",
        axis_index: 3,
        left_char: 'J',
        right_char: 'P',
        name: "截止与执行节奏",
        left_label: "稳步推进",
        right_label: "冲刺应变",
        summary: "习惯早早按计划匀速交付，还是在后段高压灵感窗口集中爆发收尾。",
    },
    FacetMeta {
        id: "jp_order",
        axis_index: 3,
        left_char: 'J',
        right_char: 'P',
        name: "环境与日常结构",
        left_label: "空间秩序",
        right_label: "自由流动",
        summary: "习惯物品归位与稳定日程结构，还是随当前兴趣与项目随时重排环境。",
    },
    FacetMeta {
        id: "jp_change",
        axis_index: 3,
        left_char: 'J',
        right_char: 'P',
        name: "应对变化方式",
        left_label: "守诺可控",
        right_label: "拥抱变化",
        summary: "遇到计划被打乱时先重建可控秩序，还是顺势抓住意外产生的新机会。",
    },
];

/// Each axis owns 50 base questions (local ordinals 0..50).
/// Every facet receives 2 questions from each of the 4 stages (Core/Context/Contrast/Calibration)
/// plus 2 extra Calibration items (10 total at 200Q, 2 total even at 40Q).
const FACET_ORDINALS: [[usize; 10]; 5] = [
    [0, 2, 3, 7, 14, 21, 30, 35, 40, 45],
    [1, 6, 5, 11, 15, 23, 31, 36, 41, 46],
    [4, 8, 9, 13, 24, 25, 32, 37, 42, 47],
    [10, 12, 17, 19, 26, 27, 33, 38, 43, 48],
    [16, 18, 20, 22, 28, 29, 34, 39, 44, 49],
];

fn facet_offset_for_local_ordinal(local_ordinal: usize) -> usize {
    for (facet_offset, ordinals) in FACET_ORDINALS.iter().enumerate() {
        if ordinals.contains(&local_ordinal) {
            return facet_offset;
        }
    }
    local_ordinal % 5
}

#[derive(Clone, Debug)]
pub struct FacetResult {
    pub meta: FacetMeta,
    pub left_score: f32,
    pub right_score: f32,
    pub winner: char,
    pub percent: u8,
    pub answered_items: usize,
    pub is_out_of_preference: bool,
    pub note: String,
}

impl FacetResult {
    pub fn winner_label(&self) -> &'static str {
        if self.winner == self.meta.left_char {
            self.meta.left_label
        } else {
            self.meta.right_label
        }
    }
}

#[derive(Clone, Debug)]
pub struct CognitiveScore {
    pub code: &'static str,
    pub label: &'static str,
    pub role_in_stack: &'static str,
    pub is_conscious: bool,
    pub score: u8,
    pub description: &'static str,
}

#[derive(Clone, Debug)]
pub struct CloseTypeCandidate {
    pub kind: String,
    pub flipped_axis: &'static str,
    pub reason: String,
}

#[derive(Clone, Debug)]
pub struct ResultModel {
    pub kind: String,
    pub stability_code: char,
    pub stability_score: u8,
    pub confidence: u8,
    pub answered_count: usize,
    pub dimensions: [DimensionResult; 4],
    pub facets: Vec<FacetResult>,
    pub cognitive_scores: Vec<CognitiveScore>,
    pub borderline_axes: Vec<char>,
    pub close_types: Vec<CloseTypeCandidate>,
    pub profile: &'static PersonalityProfile,
}

impl ResultModel {
    pub fn type_with_stability(&self) -> String {
        format!("{}-{}", self.kind, self.stability_code)
    }

    pub fn stability_label(&self) -> &'static str {
        if self.stability_code == 'A' {
            "A 稳态笃定（跨场景作答高度一致）"
        } else {
            "T 情境敏锐（会随任务与环境弹性调整）"
        }
    }
}

pub fn continuous_questions(start: usize) -> Vec<StagedQuestion> {
    (start + 1..=start + CONTINUOUS_BATCH_SIZE)
        .filter_map(|number| {
            Some(StagedQuestion {
                question: continuous_question(number)?,
                stage: QuestionStage::Continuous,
            })
        })
        .collect()
}

pub fn normalize_question_count(requested: Option<usize>) -> usize {
    requested
        .filter(|count| QUESTION_COUNT_OPTIONS.contains(count))
        .unwrap_or(DEFAULT_QUESTION_COUNT)
}

pub fn question_count_from_query(query: &str) -> usize {
    let requested = query.split('&').find_map(|part| {
        let (key, value) = part.split_once('=')?;
        (key == "questions")
            .then(|| value.parse::<usize>().ok())
            .flatten()
    });
    normalize_question_count(requested)
}

pub fn stage_blueprint() -> [(QuestionStage, &'static [usize]); 4] {
    [
        (QuestionStage::Core, CORE_ORDINALS),
        (QuestionStage::Context, CONTEXT_ORDINALS),
        (QuestionStage::Contrast, CONTRAST_ORDINALS),
        (QuestionStage::Calibration, CALIBRATION_ORDINALS),
    ]
}

pub fn stage_count_for_questionnaire(count: usize) -> usize {
    match normalize_question_count(Some(count)) {
        40 => 1,
        80 => 2,
        120 => 3,
        _ => 4,
    }
}

pub fn staged_questions_for_count(requested: usize) -> Vec<StagedQuestion> {
    let count = normalize_question_count(Some(requested));
    let mut buckets: [Vec<TestQuestion>; 4] = std::array::from_fn(|_| Vec::new());
    for question in all_questions() {
        buckets[pair_index(&question)].push(question);
    }

    let mut selected = Vec::with_capacity(count);
    for (stage, ordinals) in stage_blueprint()
        .into_iter()
        .take(stage_count_for_questionnaire(count))
    {
        for ordinal in ordinals {
            for bucket in &buckets {
                if let Some(question) = bucket.get(*ordinal) {
                    let mut question = question.clone();
                    if stage == QuestionStage::Calibration && ordinal % 2 == 0 {
                        std::mem::swap(&mut question.left, &mut question.right);
                        std::mem::swap(&mut question.left_label, &mut question.right_label);
                    }
                    selected.push(StagedQuestion { question, stage });
                }
            }
        }
    }
    selected
}

pub fn questions_for_count(requested: usize) -> Vec<TestQuestion> {
    staged_questions_for_count(requested)
        .into_iter()
        .map(|item| item.question)
        .collect()
}

pub fn submitted_scale_value(question: &TestQuestion, display_value: i32) -> i32 {
    if matches!(question.left, 'I' | 'N' | 'F' | 'P') {
        -display_value
    } else {
        display_value
    }
}

pub fn parse_answers(body: &str) -> HashMap<String, i32> {
    let mut answers = HashMap::new();
    for pair in body.split('&') {
        let Some((key, value)) = pair.split_once('=') else {
            continue;
        };
        if !key.starts_with('q') {
            continue;
        }
        if let Ok(parsed) = value.parse::<i32>() {
            answers.insert(key.to_string(), parsed.clamp(-3, 3));
        }
    }
    answers
}

pub fn serialize_report_answers(answers: &HashMap<String, i32>) -> String {
    let mut serialized = String::new();
    for question in all_questions() {
        if let Some(value) = answers.get(&question.id) {
            serialized.push_str(&format!("{}={}\n", question.id, (*value).clamp(-3, 3)));
        }
    }
    let mut continuous_entries = answers
        .iter()
        .filter_map(|(key, value)| {
            let number = key
                .strip_prefix("qx")
                .and_then(|digits| digits.parse::<usize>().ok())?;
            (number > CONTINUOUS_BASE_COUNT).then_some((number, key, *value))
        })
        .collect::<Vec<_>>();
    continuous_entries.sort_by_key(|(number, _, _)| *number);
    for (_, key, value) in continuous_entries {
        serialized.push_str(&format!("{key}={}\n", value.clamp(-3, 3)));
    }
    serialized
}

pub fn create_report_id(answers: &HashMap<String, i32>, kind: &str) -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};
    static REPORT_SEQ: AtomicU64 = AtomicU64::new(1);

    let mut pairs: Vec<(&String, &i32)> = answers.iter().collect();
    pairs.sort_by(|a, b| a.0.cmp(b.0));
    let mut hasher = DefaultHasher::new();
    kind.hash(&mut hasher);
    for (key, value) in pairs {
        key.hash(&mut hasher);
        value.hash(&mut hasher);
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    now.hash(&mut hasher);
    REPORT_SEQ.fetch_add(1, Ordering::Relaxed).hash(&mut hasher);
    format!("{}-{:016x}", kind.to_lowercase(), hasher.finish())
}

pub fn valid_report_id(report_id: &str) -> bool {
    (8..=80).contains(&report_id.len())
        && report_id
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
}

pub fn score(answers: &HashMap<String, i32>) -> ResultModel {
    let mut e = 0.0_f32;
    let mut i = 0.0_f32;
    let mut s = 0.0_f32;
    let mut n = 0.0_f32;
    let mut t = 0.0_f32;
    let mut f = 0.0_f32;
    let mut j = 0.0_f32;
    let mut p = 0.0_f32;

    // Build canonical lookup with (TestQuestion, axis_index, facet_index)
    let mut axis_ordinals = [0_usize; 4];
    let mut canonical_lookup: HashMap<String, (TestQuestion, usize, usize)> = HashMap::new();
    for question in all_questions() {
        let axis = pair_index(&question);
        let local_ord = axis_ordinals[axis];
        axis_ordinals[axis] += 1;
        let facet_idx = axis * 5 + facet_offset_for_local_ordinal(local_ord);
        canonical_lookup.insert(question.id.clone(), (question, axis, facet_idx));
    }

    let mut facet_left = [0.0_f32; 20];
    let mut facet_right = [0.0_f32; 20];
    let mut facet_counts = [0_usize; 20];
    let mut axis_left_votes = [0_usize; 4];
    let mut axis_right_votes = [0_usize; 4];
    let mut axis_non_zero = [0_usize; 4];
    let mut answered_count = 0_usize;

    for (question_id, answer) in answers {
        let generated;
        let (question, axis, facet_idx) =
            if let Some((q, axis, f_idx)) = canonical_lookup.get(question_id) {
                (q, *axis, *f_idx)
            } else {
                let Some(number) = question_id
                    .strip_prefix("qx")
                    .and_then(|value| value.parse::<usize>().ok())
                else {
                    continue;
                };
                let Some(q) = continuous_question(number) else {
                    continue;
                };
                let serial = number - CONTINUOUS_BASE_COUNT - 1;
                let axis = serial % 4;
                let round = serial / 4;
                let facet_offset = (round % 10) / 2;
                let f_idx = axis * 5 + facet_offset;
                generated = q;
                (&generated, axis, f_idx)
            };

        answered_count += 1;
        let answer = (*answer).clamp(-3, 3);
        let left_score = if answer < 0 {
            answer.abs() as f32
        } else if answer == 0 {
            0.5
        } else {
            0.0
        };
        let right_score = if answer > 0 {
            answer as f32
        } else if answer == 0 {
            0.5
        } else {
            0.0
        };

        if answer < 0 {
            axis_left_votes[axis] += 1;
            axis_non_zero[axis] += 1;
        } else if answer > 0 {
            axis_right_votes[axis] += 1;
            axis_non_zero[axis] += 1;
        }

        facet_left[facet_idx] += left_score;
        facet_right[facet_idx] += right_score;
        facet_counts[facet_idx] += 1;

        add_score(
            question.left,
            left_score,
            &mut e,
            &mut i,
            &mut s,
            &mut n,
            &mut t,
            &mut f,
            &mut j,
            &mut p,
        );
        add_score(
            question.right,
            right_score,
            &mut e,
            &mut i,
            &mut s,
            &mut n,
            &mut t,
            &mut f,
            &mut j,
            &mut p,
        );
    }

    let dimensions = [
        dim('E', 'I', e, i),
        dim('S', 'N', s, n),
        dim('T', 'F', t, f),
        dim('J', 'P', j, p),
    ];
    let kind = dimensions.iter().map(|d| d.winner).collect::<String>();
    let confidence = (dimensions
        .iter()
        .map(|d| {
            ((d.left_score - d.right_score).abs() / (d.left_score + d.right_score).max(1.0)) * 100.0
        })
        .sum::<f32>()
        / 4.0)
        .round() as u8;

    // Cross-scene stability score (0..=100)
    let consistency_sum: f32 = (0..4)
        .map(|ax| {
            let nz = axis_non_zero[ax];
            if nz == 0 {
                0.5
            } else {
                axis_left_votes[ax].max(axis_right_votes[ax]) as f32 / nz as f32
            }
        })
        .sum();
    let consistency_pct = (consistency_sum / 4.0) * 100.0;
    let stability_score = (consistency_pct * 0.65 + confidence as f32 * 0.35)
        .round()
        .clamp(0.0, 100.0) as u8;
    let stability_code = if stability_score >= 68 { 'A' } else { 'T' };

    // 20 Step-II style facets
    let mut facets = Vec::with_capacity(20);
    for (idx, meta) in FACET_METAS.iter().copied().enumerate() {
        let ls = facet_left[idx];
        let rs = facet_right[idx];
        let total = (ls + rs).max(1.0);
        let axis_winner = dimensions[meta.axis_index].winner;
        let (winner, high) = if ls > rs {
            (meta.left_char, ls)
        } else if rs > ls {
            (meta.right_char, rs)
        } else {
            (axis_winner, ls.max(rs))
        };
        let percent = if ls + rs <= 0.0 {
            50
        } else {
            ((high / total) * 100.0).round().clamp(50.0, 100.0) as u8
        };
        let is_out_of_preference = winner != axis_winner && percent >= 56;
        let winner_label = if winner == meta.left_char {
            meta.left_label
        } else {
            meta.right_label
        };
        let note = if is_out_of_preference {
            format!(
                "反偏好亮点：你的主维度偏 {axis_winner}，但在「{}」上更偏向「{winner_label}」({percent}%)，这正是你比刻板标签更立体的地方。",
                meta.name
            )
        } else if percent <= 56 {
            format!(
                "情境弹性区：在「{}」上两端较均衡，能够根据环境与对象灵活切换。",
                meta.name
            )
        } else {
            format!(
                "稳定倾向：在「{}」上自然偏向「{winner_label}」({percent}%)，与主维度方向一致。",
                meta.name
            )
        };
        facets.push(FacetResult {
            meta,
            left_score: ls,
            right_score: rs,
            winner,
            percent,
            answered_items: facet_counts[idx],
            is_out_of_preference,
            note,
        });
    }

    let profile = profile_for(&kind);
    let cognitive_scores = compute_cognitive_scores(&dimensions, &facets, profile);

    let borderline_axes = dimensions
        .iter()
        .filter(|d| d.percent <= 58)
        .map(|d| d.winner)
        .collect::<Vec<_>>();
    let close_types = compute_close_types(&kind, &dimensions);

    ResultModel {
        kind,
        stability_code,
        stability_score,
        confidence,
        answered_count,
        dimensions,
        facets,
        cognitive_scores,
        borderline_axes,
        close_types,
        profile,
    }
}

fn axis_share(dim: DimensionResult, target: char) -> f32 {
    let total = (dim.left_score + dim.right_score).max(1.0);
    if target == dim.left {
        dim.left_score / total
    } else {
        dim.right_score / total
    }
}

fn facet_share(facets: &[FacetResult], id: &str, target: char) -> f32 {
    facets
        .iter()
        .find(|f| f.meta.id == id)
        .map(|f| {
            let total = (f.left_score + f.right_score).max(1.0);
            if target == f.meta.left_char {
                f.left_score / total
            } else {
                f.right_score / total
            }
        })
        .unwrap_or(0.5)
}

fn compute_cognitive_scores(
    dims: &[DimensionResult; 4],
    facets: &[FacetResult],
    profile: &'static PersonalityProfile,
) -> Vec<CognitiveScore> {
    let e_s = axis_share(dims[0], 'E');
    let i_s = axis_share(dims[0], 'I');
    let s_s = axis_share(dims[1], 'S');
    let n_s = axis_share(dims[1], 'N');
    let t_s = axis_share(dims[2], 'T');
    let f_s = axis_share(dims[2], 'F');
    let j_s = axis_share(dims[3], 'J');
    let p_s = axis_share(dims[3], 'P');

    let raw_scores: [(&str, f32); 8] = [
        (
            "Te",
            t_s * 0.45
                + j_s * 0.25
                + e_s * 0.15
                + facet_share(facets, "tf_logic", 'T') * 0.08
                + facet_share(facets, "jp_closure", 'J') * 0.07,
        ),
        (
            "Ti",
            t_s * 0.45
                + p_s * 0.25
                + i_s * 0.15
                + facet_share(facets, "tf_persuasion", 'T') * 0.08
                + facet_share(facets, "ei_express", 'I') * 0.07,
        ),
        (
            "Fe",
            f_s * 0.45
                + j_s * 0.25
                + e_s * 0.15
                + facet_share(facets, "tf_feedback", 'F') * 0.08
                + facet_share(facets, "ei_breadth", 'E') * 0.07,
        ),
        (
            "Fi",
            f_s * 0.45
                + p_s * 0.25
                + i_s * 0.15
                + facet_share(facets, "tf_fairness", 'F') * 0.08
                + facet_share(facets, "ei_energy", 'I') * 0.07,
        ),
        (
            "Ne",
            n_s * 0.45
                + p_s * 0.25
                + e_s * 0.15
                + facet_share(facets, "sn_method", 'N') * 0.08
                + facet_share(facets, "jp_change", 'P') * 0.07,
        ),
        (
            "Ni",
            n_s * 0.45
                + j_s * 0.25
                + i_s * 0.15
                + facet_share(facets, "sn_grounding", 'N') * 0.08
                + facet_share(facets, "sn_present", 'N') * 0.07,
        ),
        (
            "Se",
            s_s * 0.45
                + p_s * 0.25
                + e_s * 0.15
                + facet_share(facets, "sn_present", 'S') * 0.08
                + facet_share(facets, "jp_rhythm", 'P') * 0.07,
        ),
        (
            "Si",
            s_s * 0.45
                + j_s * 0.25
                + i_s * 0.15
                + facet_share(facets, "sn_memory", 'S') * 0.08
                + facet_share(facets, "jp_order", 'J') * 0.07,
        ),
    ];

    let stack_roles = [
        ("主导功能（第 1 栈）", true, 14.0_f32),
        ("辅助功能（第 2 栈）", true, 9.0_f32),
        ("第三功能（第 3 栈）", true, 3.0_f32),
        ("劣势功能（第 4 栈）", true, -4.0_f32),
        ("对立角色（阴影第 5）", false, -2.0_f32),
        ("批评父母（阴影第 6）", false, -4.0_f32),
        ("盲点骗子（阴影第 7）", false, -8.0_f32),
        ("魔鬼功能（阴影第 8）", false, -10.0_f32),
    ];

    let mut ordered_stack: Vec<&'static str> = Vec::with_capacity(8);
    ordered_stack.extend(profile.functions_conscious.iter().copied());
    ordered_stack.extend(profile.functions_shadow.iter().copied());

    ordered_stack
        .into_iter()
        .enumerate()
        .map(|(idx, func_entry)| {
            let code = func_entry.get(..2).unwrap_or("Ti");
            let base = raw_scores
                .iter()
                .find(|(c, _)| *c == code)
                .map(|(_, v)| *v * 100.0)
                .unwrap_or(50.0);
            let (role_in_stack, is_conscious, prior) = stack_roles[idx];
            let score = (base * 0.82 + 9.0 + prior).round().clamp(20.0, 96.0) as u8;
            CognitiveScore {
                code: canonical_fn_code(code),
                label: cognitive_function_label(code),
                role_in_stack,
                is_conscious,
                score,
                description: cognitive_function_description(code),
            }
        })
        .collect()
}

fn compute_close_types(kind: &str, dims: &[DimensionResult; 4]) -> Vec<CloseTypeCandidate> {
    let mut ranked = dims
        .iter()
        .enumerate()
        .map(|(idx, d)| (idx, d.percent, d.left, d.right, d.winner))
        .collect::<Vec<_>>();
    ranked.sort_by_key(|(_, pct, _, _, _)| *pct);

    let axis_names = [
        "能量维度 E/I",
        "信息维度 S/N",
        "决策维度 T/F",
        "行动维度 J/P",
    ];
    let base_chars: Vec<char> = kind.chars().collect();
    let mut out = Vec::new();
    for (idx, pct, left, right, winner) in ranked.into_iter().take(2) {
        let mut flipped = base_chars.clone();
        let other = if winner == left { right } else { left };
        flipped[idx] = other;
        let candidate: String = flipped.into_iter().collect();
        let reason = if pct <= 58 {
            format!(
                "你的{}偏向较温和（{} {}%），在特定场景下容易呈现 {} 的行为特征，建议并排对照辨析。",
                axis_names[idx], winner, pct, candidate
            )
        } else {
            format!(
                "若只调整{}（当前 {} {}%），最相邻的对照类型是 {}，适合对比确认边界。",
                axis_names[idx], winner, pct, candidate
            )
        };
        out.push(CloseTypeCandidate {
            kind: candidate,
            flipped_axis: axis_names[idx],
            reason,
        });
    }
    out
}

fn canonical_fn_code(code: &str) -> &'static str {
    match code {
        "Ne" => "Ne",
        "Ni" => "Ni",
        "Se" => "Se",
        "Si" => "Si",
        "Te" => "Te",
        "Ti" => "Ti",
        "Fe" => "Fe",
        "Fi" => "Fi",
        _ => "Ti",
    }
}

pub fn cognitive_function_label(function: &str) -> &'static str {
    match function.get(..2).unwrap_or("") {
        "Ne" => "Ne 外倾直觉",
        "Ni" => "Ni 内倾直觉",
        "Se" => "Se 外倾实感",
        "Si" => "Si 内倾实感",
        "Te" => "Te 外倾思考",
        "Ti" => "Ti 内倾思考",
        "Fe" => "Fe 外倾情感",
        "Fi" => "Fi 内倾情感",
        _ => "认知功能",
    }
}

pub fn cognitive_function_description(function: &str) -> &'static str {
    match function.get(..2).unwrap_or("") {
        "Ne" => "外倾直觉：从外部刺激中快速联想多种可能，擅长跨领域连接、发散创意与发现尚未成形的新机会。",
        "Ni" => "内倾直觉：在内在整合线索并收敛成单一趋势判断，擅长提炼主线、构建长期愿景与预判演变方向。",
        "Se" => "外倾实感：敏锐捕捉当下现场的感官与局势变化，擅长快速反应、临场行动与把握即时窗口。",
        "Si" => "内倾实感：用既有经验、细节记忆和可靠标准校准现实，擅长沉淀复盘、守住质量与维持秩序连续性。",
        "Te" => "外倾思考：用客观指标、效率与可测结果组织外部系统，擅长拆解目标、配置资源与强力推动交付。",
        "Ti" => "内倾思考：追求概念、定义与底层原理的内部自洽，擅长构建理论模型、识别逻辑漏洞与独立拆解复杂系统。",
        "Fe" => "外倾情感：敏锐感知群体情绪、关系期待与共同价值，擅长协调氛围、凝聚共识与提供有组织的关怀。",
        "Fi" => "内倾情感：依据个人真实价值观与深层内心共鸣做判断，擅长守住伦理底线、理解独特个体与真诚表达。",
        _ => "认知功能描述信息加工与决策的常用方向，不代表能力优劣。",
    }
}

pub fn dimension_title(left: char, right: char) -> &'static str {
    match (left, right) {
        ('E', 'I') => "能量来源 E/I",
        ('S', 'N') => "信息获取 S/N",
        ('T', 'F') => "决策依据 T/F",
        ('J', 'P') => "行动方式 J/P",
        _ => "偏好维度",
    }
}

pub fn dimension_interpretation(winner: char) -> &'static str {
    match winner {
        'E' => "你更容易通过互动、表达和外部反馈恢复状态，但仍需要留意高密社交后的过载。",
        'I' => "你更容易通过独处、安静和内在整理恢复状态，但仍需要主动同步关键想法与预期。",
        'S' => "你更信任事实、经验和具体细节，优势是可靠落地，挑战是别错过长期结构变化。",
        'N' => "你更信任模式、趋势和可能性，优势是洞察未来，挑战是别低估现实执行约束。",
        'T' => "你更习惯用逻辑和原则做判断，优势是清醒直接，挑战是让表达更容易被人接住。",
        'F' => "你更习惯把价值和人的处境纳入判断，优势是有温度，挑战是别把所有人的情绪都背起来。",
        'J' => "你更偏向计划、确定和闭环，优势是稳定推进，挑战是给突发变化留出缓冲余量。",
        'P' => "你更偏向开放、弹性和探索，优势是适应变化，挑战是为重要目标建立最低收尾结构。",
        _ => "",
    }
}

pub fn preference_clarity_copy(confidence: u8) -> &'static str {
    match confidence {
        0..=18 => "偏好接近中线，说明你会随场景灵活调用两端策略。建议重点结合 20 项子维度与相似类型辨析来阅读报告。",
        19..=39 => "偏好已有方向但仍保留明显弹性。工作角色、压力与人生阶段可能让你的外在表现出现明显切换。",
        40..=64 => "偏好相对清楚，通常会形成稳定的默认反应；成长重点是在关键场景有意识地补齐反向能力。",
        _ => "偏好十分鲜明，天然优势容易被看见，也更需要警惕单一策略被过度使用。高分代表选择一致，不等于能力绝对值。",
    }
}

#[allow(clippy::too_many_arguments)]
fn add_score(
    letter: char,
    value: f32,
    e: &mut f32,
    i: &mut f32,
    s: &mut f32,
    n: &mut f32,
    t: &mut f32,
    f: &mut f32,
    j: &mut f32,
    p: &mut f32,
) {
    match letter {
        'E' => *e += value,
        'I' => *i += value,
        'S' => *s += value,
        'N' => *n += value,
        'T' => *t += value,
        'F' => *f += value,
        'J' => *j += value,
        'P' => *p += value,
        _ => {}
    }
}

fn dim(left: char, right: char, left_score: f32, right_score: f32) -> DimensionResult {
    let total = (left_score + right_score).max(1.0);
    let (winner, high) = if left_score >= right_score {
        (left, left_score)
    } else {
        (right, right_score)
    };
    DimensionResult {
        left,
        right,
        left_score,
        right_score,
        winner,
        percent: ((high / total) * 100.0).round() as u8,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_unknown_answers_score_safely() {
        let mut answers = HashMap::new();
        answers.insert("unknown_q".to_string(), 999);
        answers.insert("qx1".to_string(), -999);
        let res = score(&answers);
        assert_eq!(res.answered_count, 0);
        assert_eq!(res.facets.len(), 20);
        assert_eq!(res.cognitive_scores.len(), 8);
    }

    #[test]
    fn clamps_extreme_answer_values_and_validates_report_ids() {
        let qs = all_questions();
        let mut raw = HashMap::new();
        raw.insert(qs[0].id.clone(), 99);
        raw.insert(qs[1].id.clone(), -42);
        let serialized = serialize_report_answers(&raw);
        assert!(serialized.contains(&format!("{}=3\n", qs[0].id)));
        assert!(serialized.contains(&format!("{}=-3\n", qs[1].id)));

        assert!(valid_report_id("intp-0123456789abcdef"));
        assert!(!valid_report_id("../etc/passwd"));
        assert!(!valid_report_id("INTP-UPPER"));
        assert!(!valid_report_id("short"));
    }

    #[test]
    fn calibration_reversal_preserves_canonical_scoring_direction() {
        let qs = staged_questions_for_count(200);
        let reversed = qs
            .iter()
            .find(|item| item.stage == QuestionStage::Calibration && item.question.left == 'I')
            .expect("reversed E/I calibration question exists");
        // User clicks left side (which displays 'I') -> display_value = -3
        // Canonical order is E (left) vs I (right), so submitted value must flip to +3!
        assert_eq!(submitted_scale_value(&reversed.question, -3), 3);
        assert_eq!(submitted_scale_value(&reversed.question, 2), -2);
    }
}
