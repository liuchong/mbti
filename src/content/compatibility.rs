use crate::content::types_data::{profile_for, PersonalityProfile};

pub const PERSONALITY_KINDS_ORDER: [&str; 16] = [
    "INTJ", "INTP", "ENTJ", "ENTP", "INFJ", "INFP", "ENFJ", "ENFP", "ISTJ", "ISFJ", "ESTJ", "ESFJ",
    "ISTP", "ISFP", "ESTP", "ESFP",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IntertypeRelation {
    Identical,
    Mirror,
    GoldenShadow,
    Illusionary,
    Kindred,
    QuasiIdentical,
    Dual,
    Business,
    Activity,
    Benefactor,
    Beneficiary,
    SemiDual,
    SuperEgo,
    Supervisor,
    Supervisee,
    Conflict,
}

impl IntertypeRelation {
    pub fn label(self) -> &'static str {
        match self {
            Self::Identical => "同频共振（同型）",
            Self::Mirror => "镜像深化（同轴互映）",
            Self::GoldenShadow => "黄金认知共振（影子互补）",
            Self::Illusionary => "高引力互补（灵感吸引）",
            Self::Kindred => "同族共鸣（同主导）",
            Self::QuasiIdentical => "准同类对照（同气不同径）",
            Self::Dual => "对偶全互补（功能互托）",
            Self::Business => "务实协作（同辅助）",
            Self::Activity => "激活激励（能量催化）",
            Self::Benefactor => "启发赋能（对方易点醒你）",
            Self::Beneficiary => "启发赋能（你易点醒对方）",
            Self::SemiDual => "半对偶磨合（局部互补）",
            Self::SuperEgo => "超我对照（敬而易错位）",
            Self::Supervisor => "审视张力（你易无意施压）",
            Self::Supervisee => "审视张力（易感被挑剔）",
            Self::Conflict => "对立碰撞（认知栈全错位）",
        }
    }

    pub fn is_asymmetric(self) -> bool {
        matches!(
            self,
            Self::Benefactor | Self::Beneficiary | Self::Supervisor | Self::Supervisee
        )
    }

    pub fn principle(self) -> &'static str {
        match self {
            Self::Identical => "双方拥有完全一致的主导与辅助认知功能，天然秒懂彼此意图，但也容易把同一套盲区双倍放大。",
            Self::Mirror => "双方共享前四认知功能且主辅互换，像同一套系统的内外双面，沟通几乎无损且能彼此补强短板。",
            Self::GoldenShadow => "双方共享核心信息与决策倾向，但四项功能内外倾完全互补，既聊得投机又能持续刷新彼此边界。",
            Self::Illusionary => "彼此的核心世界观高度吸引，一方的轻松自如恰好照亮另一方的内隐渴望，日常相处轻松有趣。",
            Self::Kindred => "双方拥有完全相同的主导功能，看世界的第一反应高度同频，但在辅助判断或行动标准上各有侧重。",
            Self::QuasiIdentical => "表面偏好高度相似、话题密度极高，但底层功能轴内外倾错开，深入协作时需要对齐判断依据。",
            Self::Dual => "一方最省力的主导与辅助恰好是另一方最吃力的劣势与第三功能，前期节奏差异明显，一旦互信则是顶级终身拼图。",
            Self::Business => "双方共享同一辅助功能，在具体工作交付与任务协作上格外顺手，但在深层动机与生活节奏上保持自然距离。",
            Self::Activity => "一方主导激活另一方第三功能，初次相识火花强烈、容易互相鼓舞，但高强度相处久了需要定期降温留白。",
            Self::Benefactor => "对方的主导能力精准落在你的辅助成长区，相处中你常被对方视野启发，但也要守住平等对话、别一味仰视。",
            Self::Beneficiary => "你的主导优势天然贴合对方的成长区，你随口一点就能帮对方解惑，但注意克制单向指导感、多给平等空间。",
            Self::SemiDual => "一方主导能温柔安抚另一方劣势，带来很强吸引力，但中间判断轴不同，深聊分歧时容易觉得「说不到一块」。",
            Self::SuperEgo => "双方彼此敬重对方的体面与能力，却因为核心信息入口与价值排序相反，靠默契猜心极易频频错位。",
            Self::Supervisor => "你的主导功能正好照见对方的弱项，你的自然纠偏在对方听来可能像严厉审视，沟通务必多加一层肯定与留白。",
            Self::Supervisee => "对方最熟练的思考或行动方式恰好踩在你的薄弱敏感区，容易让你莫名紧张防御，明确边界与分工就能化压力为借力。",
            Self::Conflict => "一方最引以为傲的主导功能恰是另一方的劣势功能，默认语言几乎完全相反；不是不能相处，但绝不能靠「自然默契」，必须靠清晰规则与尊重差异。",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HarmonyTier {
    HighlyHarmonious,
    NaturallySmooth,
    ComplementaryTranslate,
    DifferentNeedsRules,
    HighTensionGrowth,
}

impl HarmonyTier {
    pub fn badge(self) -> &'static str {
        match self {
            Self::HighlyHarmonious => "高度协调 · 天作互补",
            Self::NaturallySmooth => "自然顺畅 · 协作默契",
            Self::ComplementaryTranslate => "优势互补 · 需主动翻译",
            Self::DifferentNeedsRules => "差异磨合 · 规则先行",
            Self::HighTensionGrowth => "高张力碰撞 · 敬而借力",
        }
    }

    pub fn css_class(self) -> &'static str {
        match self {
            Self::HighlyHarmonious => "tier-high",
            Self::NaturallySmooth => "tier-smooth",
            Self::ComplementaryTranslate => "tier-translate",
            Self::DifferentNeedsRules => "tier-rules",
            Self::HighTensionGrowth => "tier-tension",
        }
    }

    pub fn verdict(self) -> &'static str {
        match self {
            Self::HighlyHarmonious => "整体高度协调：默认理解成本低、核心认知互相托举，只要守住共同盲区就能形成极高信任闭环。",
            Self::NaturallySmooth => "整体自然顺畅：聊得投机或协作顺手，彼此容易达成目标一致，只需针对局部差异提前对齐预期。",
            Self::ComplementaryTranslate => "整体属于互补协调型：能力拼图非常完整，但表达习惯或节奏不同，把潜台词翻译成大白话就会越处越顺。",
            Self::DifferentNeedsRules => "整体偏差异磨合：双方并非敌对，只是默认语言与优先级顺序不同；少靠猜心、多立清晰规则反而非常互补。",
            Self::HighTensionGrowth => "默认协调度偏低、张力明显：双方最强项正好踩中对方最敏感的薄弱区；不适合靠情绪默契硬融，但明确边界与分工后能成为最硬核的成长镜子与专业互补。",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompatibilityScores {
    pub conversation: u8,
    pub values: u8,
    pub daily: u8,
    pub complement: u8,
    pub repair: u8,
    pub overall: u8,
}

#[derive(Clone, Debug)]
pub struct CommPlaybook {
    pub speaker: &'static str,
    pub listener: &'static str,
    pub effective: String,
    pub avoid: String,
    pub sample_line: String,
}

#[derive(Clone, Debug)]
pub struct MisunderstandingRow {
    pub actor_intent: String,
    pub misread_as: String,
    pub translation: String,
}

#[derive(Clone, Debug)]
pub struct CollaborationPlaybook {
    pub division_of_labor: String,
    pub meeting_rules: String,
    pub left_boss_right_report: String,
    pub peer_and_cofounder: String,
}

#[derive(Clone, Debug)]
pub struct ScenarioDeepGuide {
    pub slug: &'static str,
    pub label: &'static str,
    pub score: u8,
    pub spark: String,
    pub trap: String,
    pub rules: [String; 3],
}

#[derive(Clone, Debug)]
pub struct PairAnalysis {
    pub left: &'static str,
    pub right: &'static str,
    pub relation_kind: IntertypeRelation,
    pub harmony_tier: HarmonyTier,
    pub scores: CompatibilityScores,
    pub summary: String,
    pub cognitive_bridge: String,
    pub why_harmonious: [String; 3],
    pub why_friction: [String; 3],
    pub left_to_right_comm: CommPlaybook,
    pub right_to_left_comm: CommPlaybook,
    pub misunderstanding_pairs: [MisunderstandingRow; 3],
    pub collaboration_guide: CollaborationPlaybook,
    pub scenarios: [ScenarioDeepGuide; 5],
    pub conflict_triggers: [String; 3],
    pub repair_protocol: [String; 4],
    pub left_first_step: String,
    pub right_first_step: String,
}

#[derive(Clone, Debug)]
pub struct RankedPartnerSummary {
    pub partner_kind: &'static str,
    pub partner_name: &'static str,
    pub relation_label: &'static str,
    pub harmony_tier: HarmonyTier,
    pub overall_score: u8,
    pub one_liner: String,
}

#[derive(Clone, Debug)]
pub struct RankedCompatibilityGroup {
    pub title: &'static str,
    pub subtitle: &'static str,
    pub items: Vec<RankedPartnerSummary>,
}

fn cognitive_stack(kind: &str) -> [&'static str; 4] {
    match kind {
        "INTJ" => ["Ni", "Te", "Fi", "Se"],
        "INTP" => ["Ti", "Ne", "Si", "Fe"],
        "ENTJ" => ["Te", "Ni", "Se", "Fi"],
        "ENTP" => ["Ne", "Ti", "Fe", "Si"],
        "INFJ" => ["Ni", "Fe", "Ti", "Se"],
        "INFP" => ["Fi", "Ne", "Si", "Te"],
        "ENFJ" => ["Fe", "Ni", "Se", "Ti"],
        "ENFP" => ["Ne", "Fi", "Te", "Si"],
        "ISTJ" => ["Si", "Te", "Fi", "Ne"],
        "ISFJ" => ["Si", "Fe", "Ti", "Ne"],
        "ESTJ" => ["Te", "Si", "Ne", "Fi"],
        "ESFJ" => ["Fe", "Si", "Ne", "Ti"],
        "ISTP" => ["Ti", "Se", "Ni", "Fe"],
        "ISFP" => ["Fi", "Se", "Ni", "Te"],
        "ESTP" => ["Se", "Ti", "Fe", "Ni"],
        "ESFP" => ["Se", "Fi", "Te", "Ni"],
        _ => ["Ti", "Ne", "Si", "Fe"],
    }
}

fn flip_attitude(func: &str) -> &'static str {
    match func {
        "Ni" => "Ne",
        "Ne" => "Ni",
        "Si" => "Se",
        "Se" => "Si",
        "Ti" => "Te",
        "Te" => "Ti",
        "Fi" => "Fe",
        "Fe" => "Fi",
        _ => "Ti",
    }
}

fn func_cn(code: &str) -> &'static str {
    match code {
        "Ni" => "内倾直觉（宏观终局推演）",
        "Ne" => "外倾直觉（发散连接可能）",
        "Si" => "内倾实感（经验细节秩序）",
        "Se" => "外倾实感（当下现场行动）",
        "Ti" => "内倾思考（底层原理逻辑）",
        "Te" => "外倾思考（效率结构落地）",
        "Fi" => "内倾情感（真诚内在价值）",
        "Fe" => "外倾情感（人际共鸣和谐）",
        _ => "核心认知功能",
    }
}

pub fn classify_intertype(left: &str, right: &str) -> IntertypeRelation {
    let l = cognitive_stack(left);
    let r = cognitive_stack(right);
    let (l1, l2, l3, l4) = (l[0], l[1], l[2], l[3]);
    let (r1, r2) = (r[0], r[1]);

    if r1 == l1 && r2 == l2 {
        IntertypeRelation::Identical
    } else if r1 == l2 && r2 == l1 {
        IntertypeRelation::Mirror
    } else if r1 == l4 && r2 == l3 {
        IntertypeRelation::Dual
    } else if r1 == l3 && r2 == l4 {
        IntertypeRelation::Activity
    } else if r1 == flip_attitude(l1) && r2 == flip_attitude(l2) {
        IntertypeRelation::GoldenShadow
    } else if r1 == flip_attitude(l2) && r2 == flip_attitude(l1) {
        IntertypeRelation::QuasiIdentical
    } else if r1 == flip_attitude(l4) && r2 == flip_attitude(l3) {
        IntertypeRelation::SuperEgo
    } else if r1 == flip_attitude(l3) && r2 == flip_attitude(l4) {
        IntertypeRelation::Conflict
    } else if r1 == l1 && r2 == flip_attitude(l3) {
        IntertypeRelation::Kindred
    } else if r1 == flip_attitude(l4) && r2 == l2 {
        IntertypeRelation::Business
    } else if r1 == l4 && r2 == flip_attitude(l2) {
        IntertypeRelation::SemiDual
    } else if r1 == flip_attitude(l1) && r2 == l3 {
        IntertypeRelation::Illusionary
    } else if r1 == l2 && r2 == flip_attitude(l4) {
        IntertypeRelation::Benefactor
    } else if r1 == flip_attitude(l3) && r2 == l1 {
        IntertypeRelation::Beneficiary
    } else if r1 == l3 && r2 == flip_attitude(l1) {
        IntertypeRelation::Supervisee
    } else {
        IntertypeRelation::Supervisor
    }
}

pub fn harmony_tier_for(relation: IntertypeRelation) -> HarmonyTier {
    match relation {
        IntertypeRelation::GoldenShadow
        | IntertypeRelation::Mirror
        | IntertypeRelation::Identical
        | IntertypeRelation::Illusionary => HarmonyTier::HighlyHarmonious,
        IntertypeRelation::Kindred
        | IntertypeRelation::QuasiIdentical
        | IntertypeRelation::Dual
        | IntertypeRelation::Business => HarmonyTier::NaturallySmooth,
        IntertypeRelation::Activity
        | IntertypeRelation::Benefactor
        | IntertypeRelation::Beneficiary => HarmonyTier::ComplementaryTranslate,
        IntertypeRelation::SemiDual | IntertypeRelation::SuperEgo => {
            HarmonyTier::DifferentNeedsRules
        }
        IntertypeRelation::Conflict
        | IntertypeRelation::Supervisor
        | IntertypeRelation::Supervisee => HarmonyTier::HighTensionGrowth,
    }
}

fn relation_symmetry_key(relation: IntertypeRelation) -> IntertypeRelation {
    match relation {
        IntertypeRelation::Benefactor | IntertypeRelation::Beneficiary => {
            IntertypeRelation::Benefactor
        }
        IntertypeRelation::Supervisor | IntertypeRelation::Supervisee => {
            IntertypeRelation::Supervisor
        }
        other => other,
    }
}

fn scores_for_pair(left: &str, right: &str, relation: IntertypeRelation) -> CompatibilityScores {
    let l: Vec<char> = left.chars().collect();
    let r: Vec<char> = right.chars().collect();
    let same_ei = l.first() == r.first();
    let same_sn = l.get(1) == r.get(1);
    let same_tf = l.get(2) == r.get(2);
    let same_jp = l.get(3) == r.get(3);

    let (base_conv, base_val, base_daily, base_comp, base_rep): (i32, i32, i32, i32, i32) =
        match relation_symmetry_key(relation) {
            IntertypeRelation::GoldenShadow => (93, 89, 83, 95, 86),
            IntertypeRelation::Mirror => (92, 91, 86, 88, 88),
            IntertypeRelation::Identical => (95, 93, 90, 74, 85),
            IntertypeRelation::Illusionary => (88, 86, 81, 91, 84),
            IntertypeRelation::Kindred => (89, 83, 84, 79, 82),
            IntertypeRelation::QuasiIdentical => (86, 84, 79, 84, 80),
            IntertypeRelation::Dual => (77, 82, 76, 96, 81),
            IntertypeRelation::Business => (82, 79, 86, 82, 82),
            IntertypeRelation::Activity => (78, 79, 73, 86, 75),
            IntertypeRelation::Benefactor => (76, 75, 74, 82, 74),
            IntertypeRelation::SemiDual => (69, 71, 67, 81, 69),
            IntertypeRelation::SuperEgo => (66, 68, 70, 76, 67),
            IntertypeRelation::Supervisor => (61, 62, 61, 72, 62),
            IntertypeRelation::Conflict => (56, 58, 55, 74, 57),
            IntertypeRelation::Beneficiary | IntertypeRelation::Supervisee => unreachable!(),
        };

    // Symmetric small adjustments based on shared/complementary letters
    let conv = (base_conv + if same_sn { 3 } else { -2 } + if same_tf { 1 } else { -1 })
        .clamp(48, 97) as u8;
    let values = (base_val + if same_tf { 3 } else { -2 } + if same_sn { 1 } else { -1 })
        .clamp(48, 97) as u8;
    let daily = (base_daily + if same_jp { 4 } else { -3 } + if same_ei { 2 } else { -1 })
        .clamp(46, 96) as u8;
    let complement = (base_comp + if !same_ei { 2 } else { -2 } + if !same_jp { 2 } else { -1 })
        .clamp(55, 98) as u8;
    let repair = (base_rep
        + if l.get(2) == Some(&'F') || r.get(2) == Some(&'F') {
            2
        } else {
            0
        }
        + if same_sn { 1 } else { -1 })
    .clamp(48, 95) as u8;

    let overall = ((conv as u16 * 24
        + values as u16 * 22
        + daily as u16 * 18
        + complement as u16 * 20
        + repair as u16 * 16)
        / 100) as u8;

    CompatibilityScores {
        conversation: conv,
        values,
        daily,
        complement,
        repair,
        overall,
    }
}

fn axis_char(kind: &str, idx: usize) -> char {
    kind.chars().nth(idx).unwrap_or('I')
}

fn comm_playbook(
    speaker: &'static PersonalityProfile,
    listener: &'static PersonalityProfile,
    relation: IntertypeRelation,
) -> CommPlaybook {
    let listener_stack = cognitive_stack(listener.kind);
    let speaker_stack = cognitive_stack(speaker.kind);
    let asym_note = match relation {
        IntertypeRelation::Supervisor => format!(
            "尤其留意：你的主导 {} 容易让 {} 感到被挑刺审视，先肯定对方的用心再提具体建议。",
            speaker_stack[0], listener.kind
        ),
        IntertypeRelation::Supervisee => format!(
            "尤其留意：面对 {} 的 {} 风格时别急着自我防卫，把对方的直白当成信息校对而非人身否定。",
            listener.kind, listener_stack[0]
        ),
        IntertypeRelation::Beneficiary => format!(
            "你的主导 {} 常能瞬间点醒 {}，记得用平等商量的语气而不是单向说教。",
            speaker_stack[0], listener.kind
        ),
        IntertypeRelation::Benefactor => format!(
            "{} 的主导 {} 往往能给你关键启发，吸收灵感的同时也要坦诚亮出自己的节奏底线。",
            listener.kind, listener_stack[0]
        ),
        _ => String::new(),
    };

    let effective = if asym_note.is_empty() {
        format!(
            "{}（{}）跟 {}（{}）沟通时，最有效的方式是顺着对方最受用的入口切入：{}。同时把你的核心观点用对方主导的{}语境讲清楚。",
            speaker.kind,
            speaker.name,
            listener.kind,
            listener.name,
            listener.communication.resonates,
            func_cn(listener_stack[0])
        )
    } else {
        format!(
            "{} 跟 {} 沟通最有效的方法：{}。{}",
            speaker.kind, listener.kind, listener.communication.resonates, asym_note
        )
    };

    let avoid = format!(
        "千万避开 {} 的高频沟通雷区：{}；也别不加解释地把你习惯的「{}」直接强加给对方。",
        listener.kind, listener.communication.dislikes, speaker.communication.style
    );

    let sample_line = if axis_char(listener.kind, 2) == 'T' {
        format!(
            "「我非常看重你对这件事的判断（针对 {}）。我把目标和现状压缩成了两页事实：核心卡点在 X，我建议走方案 A，如果你看到逻辑或执行漏洞请直接指出来，我们一起定夺。」",
            listener.kind
        )
    } else {
        format!(
            "「我知道你在这件事上花了很多心思（针对 {}），我也很在意你此刻的感受。我有个补充想法，想先听听你觉得怎么安排会让你既安心又顺手？」",
            listener.kind
        )
    };

    CommPlaybook {
        speaker: speaker.kind,
        listener: listener.kind,
        effective,
        avoid,
        sample_line,
    }
}

fn build_misunderstandings(
    lp: &'static PersonalityProfile,
    rp: &'static PersonalityProfile,
) -> [MisunderstandingRow; 3] {
    let mut rows: Vec<MisunderstandingRow> = Vec::new();
    let (le, ls, lt, lj) = (
        axis_char(lp.kind, 0),
        axis_char(lp.kind, 1),
        axis_char(lp.kind, 2),
        axis_char(lp.kind, 3),
    );
    let (re, rs, rt, rj) = (
        axis_char(rp.kind, 0),
        axis_char(rp.kind, 1),
        axis_char(rp.kind, 2),
        axis_char(rp.kind, 3),
    );

    if ls != rs {
        let (s_kind, n_kind) = if ls == 'S' {
            (lp.kind, rp.kind)
        } else {
            (rp.kind, lp.kind)
        };
        rows.push(MisunderstandingRow {
            actor_intent: format!("{n_kind} 先聊趋势假设与整体框架，想先确认大方向值不值得投入。"),
            misread_as: format!("{s_kind} 容易觉得 {n_kind} 飘在空中画大饼、逃避眼前具体执行细节。"),
            translation: "翻译句：「我先说 2 分钟大方向确保不走偏，接着立刻落到 3 个可核验的具体步骤，请你帮我把关落地细节。」".to_string(),
        });
    }

    if lt != rt {
        let (t_kind, f_kind) = if lt == 'T' {
            (lp.kind, rp.kind)
        } else {
            (rp.kind, lp.kind)
        };
        rows.push(MisunderstandingRow {
            actor_intent: format!("{t_kind} 直奔问题挑出逻辑漏洞，本意是高效帮两人避坑把事办成。"),
            misread_as: format!("{f_kind} 容易听成冷漠苛责、完全不体谅付出与情绪感受。"),
            translation: "翻译句：「你前面投入的心血我都看在眼里（先认可人）；为了不让你辛苦白费，我想指出 X 这一个技术/流程隐患（再讨论事）。」".to_string(),
        });
    }

    if lj != rj {
        let (j_kind, p_kind) = if lj == 'J' {
            (lp.kind, rp.kind)
        } else {
            (rp.kind, lp.kind)
        };
        rows.push(MisunderstandingRow {
            actor_intent: format!("{j_kind} 提前追问时间表与确定结论，本意是消除不确定焦虑、让彼此更安心。"),
            misread_as: format!("{p_kind} 容易感到被过早锁死自由、催逼压迫，反而激发拖延或逆反。"),
            translation: "翻译句：「我们只需先锁死最终截止日和 1 个底线节点，中间怎么探索和调整节奏完全交给你灵活发挥。」".to_string(),
        });
    }

    if le != re && rows.len() < 3 {
        let (e_kind, i_kind) = if le == 'E' {
            (lp.kind, rp.kind)
        } else {
            (rp.kind, lp.kind)
        };
        rows.push(MisunderstandingRow {
            actor_intent: format!("{e_kind} 边说边理清思路、密集抛出想法；{i_kind} 沉默停顿是在认真深度消化。"),
            misread_as: format!("{i_kind} 觉得被话语轰炸插不上嘴；{e_kind} 误以为 {i_kind} 冷漠敷衍或暗藏不满。"),
            translation: "翻译句：「我刚才是在出声理思路不是下最终结论；给你半小时消化一下，等你整理好想法我认真听你说。」".to_string(),
        });
    }

    // Pad up to 3 with profile-specific cognitive blindspot misunderstandings if same or near-same types
    if rows.len() < 3 {
        rows.push(MisunderstandingRow {
            actor_intent: format!("{} 依照自身盲区前兆「{}」作出本能反应。", lp.kind, lp.blindspots[0].title),
            misread_as: format!("{} 容易把这种压力习惯解读成缺乏诚意或固执对抗。", rp.kind),
            translation: format!("翻译句：「我一紧张就容易掉进『{}』的惯性里，如果我语气或节奏不对，请直接提醒我暂停一下。」", lp.blindspots[0].title),
        });
    }
    if rows.len() < 3 {
        rows.push(MisunderstandingRow {
            actor_intent: format!("{} 在面对压力或分歧时触发「{}」的自然防御。", rp.kind, rp.blindspots[0].title),
            misread_as: format!("{} 误以为对方在否定彼此共识或故意冷处理。", lp.kind),
            translation: format!("翻译句：「我刚才启动了『{}』的自保模式，其实我依然站在你这边，我们换个更缓和的方式拆解。」", rp.blindspots[0].title),
        });
    }
    if rows.len() < 3 {
        rows.push(MisunderstandingRow {
            actor_intent: "双方都默认「这么显而易见的事不需要明说」，彼此依靠默契行动。".to_string(),
            misread_as: "一旦微小前提不同，两人都惊讶「你怎么会连这个都没意识到」。".to_string(),
            translation: "翻译句：「虽然我们俩平时很默契，但这次涉及关键决定，我们花 3 分钟把各自默认的前提对齐一遍吧。」".to_string(),
        });
    }

    [rows.remove(0), rows.remove(0), rows.remove(0)]
}

fn build_collaboration(
    lp: &'static PersonalityProfile,
    rp: &'static PersonalityProfile,
    relation: IntertypeRelation,
) -> CollaborationPlaybook {
    let l_stack = cognitive_stack(lp.kind);
    let r_stack = cognitive_stack(rp.kind);
    let division_of_labor = format!(
        "最佳分工：让 {}（{}）主担「{}」与「{}」环节，借主导 {} 发挥最大杠杆；让 {}（{}）主担「{}」与「{}」环节，借主导 {} 守住另一侧高地。",
        lp.kind,
        lp.name,
        lp.strengths[0].title,
        lp.strengths[1].title,
        l_stack[0],
        rp.kind,
        rp.name,
        rp.strengths[0].title,
        rp.strengths[1].title,
        r_stack[0]
    );

    let meeting_rules = format!(
        "会议与同步纪律：会前提前 4 小时同步 1 页议程与事实背景（兼顾 {} 的「{}」与 {} 的「{}」）；讨论期先给发散/思考留白，收尾最后 5 分钟必须书面写明唯一责任人、交付标准与复核时间。",
        lp.kind, lp.communication.motto, rp.kind, rp.communication.motto
    );

    let left_boss_right_report = format!(
        "当 {} 为上级、{} 为下属：{} 应讲清目标边界与验收标准后充分放权，避免踩中 {}「{}」的逆鳞；{} 向上汇报时要提前用 {} 最认可的「{}」呈现核心进展与风险预案。",
        lp.kind,
        rp.kind,
        lp.kind,
        rp.kind,
        rp.communication.dislikes,
        rp.kind,
        lp.kind,
        lp.communication.resonates
    );

    let peer_and_cofounder = format!(
        "平级同事与合伙人建议：在「{}」格局下，平级协作要把接口交付物写清而非靠口头模糊默契；若联合创业或核心合伙，务必提前约定双方各自的一票决定领域（{} 管「{}」相关决策，{} 管「{}」相关决策），重大分歧引入客观第三方数据仲裁。",
        relation.label(),
        lp.kind,
        lp.workplace_role.chars().take(28).collect::<String>(),
        rp.kind,
        rp.workplace_role.chars().take(28).collect::<String>()
    );

    CollaborationPlaybook {
        division_of_labor,
        meeting_rules,
        left_boss_right_report,
        peer_and_cofounder,
    }
}

fn build_scenarios(
    lp: &'static PersonalityProfile,
    rp: &'static PersonalityProfile,
    scores: CompatibilityScores,
    relation: IntertypeRelation,
) -> [ScenarioDeepGuide; 5] {
    let same_jp = axis_char(lp.kind, 3) == axis_char(rp.kind, 3);
    let same_tf = axis_char(lp.kind, 2) == axis_char(rp.kind, 2);
    let same_sn = axis_char(lp.kind, 1) == axis_char(rp.kind, 1);

    let love_score = ((scores.overall as i32 + scores.values as i32) / 2
        + if matches!(
            relation,
            IntertypeRelation::GoldenShadow
                | IntertypeRelation::Dual
                | IntertypeRelation::Illusionary
                | IntertypeRelation::Mirror
        ) {
            3
        } else {
            0
        })
    .clamp(50, 96) as u8;

    let friend_score =
        ((scores.conversation as i32 + scores.complement as i32) / 2 + 2).clamp(54, 97) as u8;

    let work_score = ((scores.complement as i32 * 55 + scores.daily as i32 * 45) / 100
        + if matches!(
            relation,
            IntertypeRelation::Business
                | IntertypeRelation::Mirror
                | IntertypeRelation::GoldenShadow
        ) {
            4
        } else {
            0
        })
    .clamp(52, 97) as u8;

    let study_score = ((scores.conversation as i32 * 50 + scores.complement as i32 * 50) / 100
        + if same_sn { 3 } else { 0 })
    .clamp(52, 96) as u8;

    let living_score = ((scores.daily as i32 * 60 + scores.repair as i32 * 40) / 100
        + if same_jp { 4 } else { -2 })
    .clamp(48, 96) as u8;

    [
        ScenarioDeepGuide {
            slug: "love",
            label: "爱情与亲密关系",
            score: love_score,
            spark: format!(
                "{} 的「{}」与 {} 的「{}」互相照亮，能带来难得的灵魂张力与互补安全感。",
                lp.kind, lp.strengths[0].title, rp.kind, rp.strengths[0].title
            ),
            trap: if same_tf {
                "双方判断方式相近，容易共同忽视另一侧需求——要么过于讲道理少温柔仪式，要么情绪叠情绪陷入猜心内耗。".to_string()
            } else {
                "一方用事实方案表爱、另一方渴望先被温柔接住情绪，吵架时极易陷入「你冷血 vs 你不讲理」的错频伤人。".to_string()
            },
            rules: [
                format!("建立专属爱意翻译约定：{} 学会读懂 {} 习惯的表达方式，同时每周各用一次对方最受用的爱语。", lp.kind, rp.kind),
                format!("遇到压力时互相识别对方的失衡信号（{} 的 {} / {} 的 {}），先安抚降温绝不趁火打劫。", lp.kind, lp.grip_pattern.name, rp.kind, rp.grip_pattern.name),
                "把每周 1 次放下手机的高质量二人时刻写进固定日程，既守住个人独处边界又保持亲密升温。".to_string(),
            ],
        },
        ScenarioDeepGuide {
            slug: "friendship",
            label: "挚友与社交相处",
            score: friend_score,
            spark: format!(
                "{} 与 {} 结伴往往能互相打开平时看不见的盲区视角，聊天和玩乐都自带「{}」的新鲜默契。",
                lp.kind, rp.kind, relation.label()
            ),
            trap: format!(
                "联系频率预期不同或玩笑边界不一致：{} 忌讳「{}」，而 {} 忌讳「{}」。",
                lp.kind, lp.communication.dislikes, rp.kind, rp.communication.dislikes
            ),
            rules: [
                "提前对齐彼此最舒服的社交节奏（见面时长、提前预约还是随时即兴），绝不用回复快慢衡量交情深浅。".to_string(),
                format!("朋友遇困倾诉时，{} 和 {} 都要先问一句「今天想先吐槽缓口气，还是直接一起想办法？」。", lp.kind, rp.kind),
                "尊重彼此截然不同的消费观与生活方式，少替对方操心怎么活才正确，多一起共享共同热爱的小事。".to_string(),
            ],
        },
        ScenarioDeepGuide {
            slug: "work",
            label: "职场同事与项目合作",
            score: work_score,
            spark: format!(
                "{} 擅长「{}」，{} 擅长「{}」，在复杂项目里一攻一守、互查盲区，产出上限远超单一类型团队。",
                lp.kind, lp.strengths[1].title, rp.kind, rp.strengths[1].title
            ),
            trap: "若在前期未明确接口文档与决策拍板权，极易在截止日前因为节奏错位或标准不一爆发急躁指责。".to_string(),
            rules: [
                "开工前用 10 分钟书面锁定目标定义、最终验收标准与各自独立负责区间，减少中途反复拉扯。".to_string(),
                format!("评审方案时禁止情绪定性，{} 负责补足「{}」视角，{} 负责校验「{}」视角。", lp.kind, lp.strengths[0].title, rp.kind, rp.strengths[0].title),
                "阶段交付完成后做 5 分钟对事不对人的客观复盘，把磨合经验固化成下次更丝滑的协作模板。".to_string(),
            ],
        },
        ScenarioDeepGuide {
            slug: "study",
            label: "共同学习与成长搭档",
            score: study_score,
            spark: format!(
                "两人一个带来 {} 的认知切角，一个提供 {} 的互补校验，互相讲题与互审作品能让理解深度翻倍。",
                cognitive_stack(lp.kind)[0],
                cognitive_stack(rp.kind)[0]
            ),
            trap: "若强迫两人使用完全一致的笔记格式、背诵节奏或作息时间表，很快会产生互相拖累与隐性烦躁。".to_string(),
            rules: [
                "采用「独立按各自最爽方法学 + 每周固定 20 分钟费曼互讲与互挑漏洞」的松耦合共学模式。".to_string(),
                format!("{} 重点帮 {} 检视盲区「{}」，{} 重点帮 {} 检视盲区「{}」。", lp.kind, rp.kind, rp.blindspots[0].title, rp.kind, lp.kind, lp.blindspots[0].title),
                "用可见产出（文章、代码、模拟成绩或作品）而非单纯坐班时长作为共同庆祝里程碑。".to_string(),
            ],
        },
        ScenarioDeepGuide {
            slug: "living",
            label: "共同生活与室友/家庭",
            score: living_score,
            spark: format!(
                "长期同住能让 {} 的生活气质与 {} 的日常长处融合成兼顾安稳与鲜活的家。",
                lp.kind, rp.kind
            ),
            trap: if same_jp {
                "生活节奏虽近，但如果都是高标准规划型容易在谁的规矩更对上较劲；若都是随性流动型则容易共同拖延账单与家务扫尾。".to_string()
            } else {
                "J/P 节奏差是同居最大摩擦源：整洁归位时间、周末提前规划还是睡醒再说、突发改计划最容易引爆日常小火苗。".to_string()
            },
            rules: [
                "清晰划分「公共区 3 条共同底线（如餐厨隔夜清、静音时间、共同账单透明）+ 个人空间互不干涉区」。".to_string(),
                "用家电自动化（洗碗机/扫拖机）和固定轮值分工替代「谁看不下去谁闷头干最后委屈爆发」。".to_string(),
                "每天互相尊重至少 30 分钟独立独处或自由社交窗口，呼吸感是共同生活长治久安的秘密武器。".to_string(),
            ],
        },
    ]
}

pub fn analyze_pair(left: &str, right: &str) -> PairAnalysis {
    let lp = profile_for(left);
    let rp = profile_for(right);
    let relation = classify_intertype(lp.kind, rp.kind);
    let tier = harmony_tier_for(relation);
    let scores = scores_for_pair(lp.kind, rp.kind, relation);

    let l_stack = cognitive_stack(lp.kind);
    let r_stack = cognitive_stack(rp.kind);

    let summary = format!(
        "{}（{}）与 {}（{}）构成「{}」，属于「{}」（综合协调度 {} 分）。{}",
        lp.kind,
        lp.name,
        rp.kind,
        rp.name,
        relation.label(),
        tier.badge(),
        scores.overall,
        tier.verdict()
    );

    let cognitive_bridge = format!(
        "{} 以 {} 为主导、{} 为辅助；{} 以 {} 为主导、{} 为辅助。{}",
        lp.kind,
        func_cn(l_stack[0]),
        func_cn(l_stack[1]),
        rp.kind,
        func_cn(r_stack[0]),
        func_cn(r_stack[1]),
        relation.principle()
    );

    let why_harmonious = [
        format!(
            "核心动力共振：{} 的「{}」与 {} 的「{}」在面对复杂生活和目标时能够彼此呼应、互相借力。",
            lp.kind, lp.strengths[0].title, rp.kind, rp.strengths[0].title
        ),
        format!(
            "视角拼图互补：{} 带来「{}」的高光产出，{} 补上「{}」的独特眼光，在一起比单打独斗看得更全。",
            lp.kind, lp.strengths[2].title, rp.kind, rp.strengths[2].title
        ),
        format!(
            "成长彼此照见：{} 遵循「{}」，{} 秉持「{}」，只要放下预设评判就能从对方身上学到最稀缺的另一半智慧。",
            lp.kind, lp.communication.motto, rp.kind, rp.communication.motto
        ),
    ];

    let why_friction = [
        format!(
            "沟通底线易撞车：{} 最反感「{}」，而 {} 在焦急或压力下恰恰容易呈现类似表达姿态。",
            lp.kind, lp.communication.dislikes, rp.kind
        ),
        format!(
            "反向敏感点互踩：{} 最介意「{}」，如果 {} 未加说明直接按惯性推进，很容易让对方瞬间筑墙。",
            rp.kind, rp.communication.dislikes, lp.kind
        ),
        format!(
            "盲区叠加或错频：当 {} 陷入「{}」而 {} 同时陷入「{}」时，双方会各自委屈却越解释越远。",
            lp.kind, lp.blindspots[0].title, rp.kind, rp.blindspots[0].title
        ),
    ];

    let left_to_right_comm = comm_playbook(lp, rp, relation);
    let right_to_left_comm = comm_playbook(rp, lp, classify_intertype(rp.kind, lp.kind));
    let misunderstanding_pairs = build_misunderstandings(lp, rp);
    let collaboration_guide = build_collaboration(lp, rp, relation);
    let scenarios = build_scenarios(lp, rp, scores, relation);

    let conflict_triggers = [
        format!(
            "在高压紧迫节点，{} 陷入 {} 压力反应，下意识用强硬或抽离方式自保，直接击中 {} 的敏感区。",
            lp.kind, lp.grip_pattern.name, rp.kind
        ),
        format!(
            "当 {} 出现「{}」时，{} 未先核实动机便用自身标尺定性对方不配合或不在乎。",
            rp.kind, rp.blindspots[1].title, lp.kind
        ),
        "双方把「处理具体一件事的方式不同」升级为「你根本不尊重我/我们三观不合」的身份指责。".to_string(),
    ];

    let repair_protocol = [
        "第 1 步 · 暂停降温（15–30 分钟）：任一方察觉心跳加速或语气变冲时喊停，并给出明确回归时间——「我们站在同一边，我先冷静 20 分钟，回来一定好好谈。」".to_string(),
        format!(
            "第 2 步 · 复述验证意图：{} 先用自己的话复述 {} 刚才真正在乎的核心顾虑，确认「我听懂的是……对吗？」，绝不急着辩驳。",
            lp.kind, rp.kind
        ),
        format!(
            "第 3 步 · 翻译底层需要：{} 说出「我刚才那样做，其实是想保护/达成……（基于 {}）」；{} 说出「我刚才紧绷，是因为我需要……（基于 {}）」。",
            lp.kind, l_stack[0], rp.kind, r_stack[0]
        ),
        "第 4 步 · 立 1 条具体小协议：不要求对方彻底改性格，只针对这次导火索约定 1 个双方下次都能做到的极简小动作（如提前告知、先共情 1 分钟、书面确认截止日），拥抱或握手翻篇。".to_string(),
    ];

    let left_first_step = format!(
        "给 {} 的第一步：下次与 {} 产生分歧或推进要事时，先主动避开「{}」，并用一句话顺着对方喜好的「{}」开场，你会立刻看见对方防备卸下一大半。",
        lp.kind, rp.kind, rp.communication.dislikes, rp.communication.resonates
    );

    let right_first_step = format!(
        "给 {} 的第一步：面对 {} 时，别急着用自己的默认标尺解读对方沉默或直白；主动对齐一句「{}」，并把你真实需求坦白说出，摩擦会骤减一半。",
        rp.kind, lp.kind, lp.communication.motto
    );

    PairAnalysis {
        left: lp.kind,
        right: rp.kind,
        relation_kind: relation,
        harmony_tier: tier,
        scores,
        summary,
        cognitive_bridge,
        why_harmonious,
        why_friction,
        left_to_right_comm,
        right_to_left_comm,
        misunderstanding_pairs,
        collaboration_guide,
        scenarios,
        conflict_triggers,
        repair_protocol,
        left_first_step,
        right_first_step,
    }
}

pub fn ranked_compatibility_groups(kind: &str) -> Vec<RankedCompatibilityGroup> {
    let mut high = Vec::new();
    let mut smooth = Vec::new();
    let mut translate = Vec::new();
    let mut tension = Vec::new();

    for partner in PERSONALITY_KINDS_ORDER {
        let pair = analyze_pair(kind, partner);
        let p = profile_for(partner);
        let item = RankedPartnerSummary {
            partner_kind: p.kind,
            partner_name: p.name,
            relation_label: pair.relation_kind.label(),
            harmony_tier: pair.harmony_tier,
            overall_score: pair.scores.overall,
            one_liner: format!(
                "{} · {}（对话 {} / 互补 {}）",
                pair.harmony_tier.badge(),
                pair.relation_kind.label(),
                pair.scores.conversation,
                pair.scores.complement
            ),
        };
        match pair.harmony_tier {
            HarmonyTier::HighlyHarmonious => high.push(item),
            HarmonyTier::NaturallySmooth => smooth.push(item),
            HarmonyTier::ComplementaryTranslate | HarmonyTier::DifferentNeedsRules => {
                translate.push(item)
            }
            HarmonyTier::HighTensionGrowth => tension.push(item),
        }
    }

    for bucket in [&mut high, &mut smooth, &mut translate, &mut tension] {
        bucket.sort_by(|a, b| {
            b.overall_score
                .cmp(&a.overall_score)
                .then_with(|| a.partner_kind.cmp(b.partner_kind))
        });
    }

    vec![
        RankedCompatibilityGroup {
            title: "黄金协调搭档",
            subtitle: "认知共鸣强或主辅天然互映，默认理解成本低，极易建立深层信任。",
            items: high,
        },
        RankedCompatibilityGroup {
            title: "自然顺畅与高效协作",
            subtitle: "聊得来或配合顺手，具备很强的互补价值，稍作沟通对齐即可长久同行。",
            items: smooth,
        },
        RankedCompatibilityGroup {
            title: "需要主动翻译的磨合互补型",
            subtitle: "能力拼图差异大，靠默契猜心容易错位，但把预期和规则说明白后非常互补。",
            items: translate,
        },
        RankedCompatibilityGroup {
            title: "高张力成长镜子",
            subtitle: "默认语言相反、强项易踩中彼此敏感区；不适合强融，但守住边界与分工能互相照出最大盲区。",
            items: tension,
        },
    ]
}
