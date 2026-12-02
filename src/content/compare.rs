use crate::content::compatibility::{analyze_pair, HarmonyTier};
use crate::content::types_data::{profile_for, PersonalityProfile};

#[derive(Clone, Copy, Debug)]
pub struct ConfusingPreset {
    pub left: &'static str,
    pub right: &'static str,
    pub title: &'static str,
    pub hook: &'static str,
}

pub const CONFUSING_PRESETS: [ConfusingPreset; 12] = [
    ConfusingPreset {
        left: "INTP",
        right: "INTJ",
        title: "INTP vs INTJ",
        hook: "同样冷静理性、爱独立思考，为何一个不断拆解原理可能性，一个直奔终局架构落地？",
    },
    ConfusingPreset {
        left: "INFP",
        right: "INFJ",
        title: "INFP vs INFJ",
        hook: "同样细腻敏感、富有理想主义，一个是忠于内在真实感受（Fi），一个是洞察人际与趋势暗流（Ni-Fe）。",
    },
    ConfusingPreset {
        left: "ENFP",
        right: "ENTP",
        title: "ENFP vs ENTP",
        hook: "同样思维跳跃、爱跨界破局，遇到关键决定时一个靠内心价值共鸣（Fi），一个靠冷峻逻辑拆解（Ti）。",
    },
    ConfusingPreset {
        left: "ISTJ",
        right: "INTJ",
        title: "ISTJ vs INTJ",
        hook: "同样严谨克制、靠谱守信，一个深信经得起检验的历史实证（Si），一个押注穿透表象的未来推演（Ni）。",
    },
    ConfusingPreset {
        left: "ISFJ",
        right: "INFJ",
        title: "ISFJ vs INFJ",
        hook: "同样温和体贴、善解人意，一个精准记住眼前每个人的真实生活细节（Si），一个洞见潜藏趋势与深层心理（Ni）。",
    },
    ConfusingPreset {
        left: "ESTJ",
        right: "ENTJ",
        title: "ESTJ vs ENTJ",
        hook: "同样雷厉风行、强结果导向，一个擅长把既有秩序打磨到零差错（Te-Si），一个热衷重塑战略终局与颠覆规则（Te-Ni）。",
    },
    ConfusingPreset {
        left: "ISTP",
        right: "INTP",
        title: "ISTP vs INTP",
        hook: "同样主导内倾思考（Ti）、酷爱独立拆解，一个用双手和现场实感验证真理（Se），一个在抽象理论和多重可能里漫游（Ne）。",
    },
    ConfusingPreset {
        left: "ISFP",
        right: "INFP",
        title: "ISFP vs INFP",
        hook: "同样主导内倾情感（Fi）、珍视真诚与美，一个活在色彩质感与当下手感（Se），一个活在象征隐喻与精神世界（Ne）。",
    },
    ConfusingPreset {
        left: "ESTP",
        right: "ENTP",
        title: "ESTP vs ENTP",
        hook: "同样机敏大胆、爱挑战规则，一个靠极致现场嗅觉即时搏杀（Se），一个靠概念重构与奇思妙想破局（Ne）。",
    },
    ConfusingPreset {
        left: "ESFP",
        right: "ENFP",
        title: "ESFP vs ENFP",
        hook: "同样明媚有感染力、人缘极佳，一个点燃感官现场与当下快乐（Se），一个点燃跨界想象与灵魂共鸣（Ne）。",
    },
    ConfusingPreset {
        left: "ENFJ",
        right: "ESFJ",
        title: "ENFJ vs ESFJ",
        hook: "同样热情贴心、擅长凝聚团队（Fe），一个聚焦长远潜能与意义愿景（Ni），一个聚焦踏实周到的现实照料与传统秩序（Si）。",
    },
    ConfusingPreset {
        left: "ISTJ",
        right: "ESTJ",
        title: "ISTJ vs ESTJ",
        hook: "同样重规则重交付，一个偏好安静独立把事情做到零失误（Si 主导），一个偏好主动统筹调度全局推着走（Te 主导）。",
    },
];

#[derive(Clone, Debug)]
pub struct CompareRow {
    pub dimension: &'static str,
    pub left_text: String,
    pub right_text: String,
}

#[derive(Clone, Debug)]
pub struct SelfCheckPrompt {
    pub scene: &'static str,
    pub left_signal: String,
    pub right_signal: String,
}

#[derive(Clone, Debug)]
pub struct CompareAnalysis {
    pub left: &'static PersonalityProfile,
    pub right: &'static PersonalityProfile,
    pub shared_axes: Vec<&'static str>,
    pub diff_axes: Vec<&'static str>,
    pub harmony_tier: HarmonyTier,
    pub pair_score: u8,
    pub headline: String,
    pub rows: Vec<CompareRow>,
    pub self_checks: [SelfCheckPrompt; 5],
}

pub fn compare_types(left_kind: &str, right_kind: &str) -> CompareAnalysis {
    let left = profile_for(left_kind);
    let right = profile_for(right_kind);
    let pair = analyze_pair(left.kind, right.kind);

    let axis_names = ["E/I 能量", "S/N 信息", "T/F 决策", "J/P 节奏"];
    let mut shared_axes = Vec::new();
    let mut diff_axes = Vec::new();
    for (idx, name) in axis_names.iter().enumerate() {
        if left.kind.chars().nth(idx) == right.kind.chars().nth(idx) {
            shared_axes.push(*name);
        } else {
            diff_axes.push(*name);
        }
    }

    let headline = if left.kind == right.kind {
        format!(
            "你当前选择的是同一类型 {}（{}）；你可以换选另一个易混类型，查看逐维底层功能与生活自检差异。",
            left.kind, left.name
        )
    } else {
        format!(
            "{}（{}）与 {}（{}）在 {} 个维度相同、{} 个维度分叉（差异在 {}）；两者的本质区别不在外在标签，而在主导认知功能与高压反应机制。",
            left.kind,
            left.name,
            right.kind,
            right.name,
            shared_axes.len(),
            diff_axes.len(),
            diff_axes.join("、")
        )
    };

    let rows = vec![
        CompareRow {
            dimension: "核心驱动力",
            left_text: left.inner_motivation.to_string(),
            right_text: right.inner_motivation.to_string(),
        },
        CompareRow {
            dimension: "主导与辅助认知功能",
            left_text: format!(
                "{} → {}",
                left.functions_conscious[0], left.functions_conscious[1]
            ),
            right_text: format!(
                "{} → {}",
                right.functions_conscious[0], right.functions_conscious[1]
            ),
        },
        CompareRow {
            dimension: "信息处理与决策链",
            left_text: left.decision_mechanism.to_string(),
            right_text: right.decision_mechanism.to_string(),
        },
        CompareRow {
            dimension: "别人眼中 vs 真实的你",
            left_text: format!(
                "外在：{} / 内在：{}",
                left.public_vs_private.0, left.public_vs_private.1
            ),
            right_text: format!(
                "外在：{} / 内在：{}",
                right.public_vs_private.0, right.public_vs_private.1
            ),
        },
        CompareRow {
            dimension: "内耗循环（Loop）",
            left_text: format!("{}：{}", left.loop_pattern.name, left.loop_pattern.symptoms),
            right_text: format!(
                "{}：{}",
                right.loop_pattern.name, right.loop_pattern.symptoms
            ),
        },
        CompareRow {
            dimension: "高压失衡（Grip）",
            left_text: format!("{}：{}", left.grip_pattern.name, left.grip_pattern.symptoms),
            right_text: format!(
                "{}：{}",
                right.grip_pattern.name, right.grip_pattern.symptoms
            ),
        },
        CompareRow {
            dimension: "沟通风格与雷区",
            left_text: format!(
                "{}；反感：{}",
                left.communication.style, left.communication.dislikes
            ),
            right_text: format!(
                "{}；反感：{}",
                right.communication.style, right.communication.dislikes
            ),
        },
        CompareRow {
            dimension: "团队天然定位",
            left_text: left.workplace_role.to_string(),
            right_text: right.workplace_role.to_string(),
        },
    ];

    let self_checks = [
        SelfCheckPrompt {
            scene: "1. 刚拿到一项完全陌生的新任务时，你的第一直觉动作是？",
            left_signal: format!(
                "更偏 {}：先启动「{}」，围绕「{}」来打开局面。",
                left.kind, left.functions_conscious[0], left.strengths[0].title
            ),
            right_signal: format!(
                "更偏 {}：先启动「{}」，围绕「{}」来打开局面。",
                right.kind, right.functions_conscious[0], right.strengths[0].title
            ),
        },
        SelfCheckPrompt {
            scene: "2. 当重要方案遭到质疑或陷入僵局时，你内心最先冒出的判断标准是？",
            left_signal: format!("更偏 {}：{}", left.kind, left.decision_mechanism),
            right_signal: format!("更偏 {}：{}", right.kind, right.decision_mechanism),
        },
        SelfCheckPrompt {
            scene: "3. 连续高强度疲惫且压力爆表时，你更容易呈现哪种失衡状态？",
            left_signal: format!(
                "更偏 {}（{}）：{}",
                left.kind, left.grip_pattern.name, left.grip_pattern.symptoms
            ),
            right_signal: format!(
                "更偏 {}（{}）：{}",
                right.kind, right.grip_pattern.name, right.grip_pattern.symptoms
            ),
        },
        SelfCheckPrompt {
            scene: "4. 哪种外界对待方式会让你最快感到烦躁或想立刻抽离？",
            left_signal: format!("更偏 {}：{}", left.kind, left.communication.dislikes),
            right_signal: format!("更偏 {}：{}", right.kind, right.communication.dislikes),
        },
        SelfCheckPrompt {
            scene: "5. 抛开社会期待，完成哪类事情后你会获得最深沉的满足感？",
            left_signal: format!("更偏 {}：{}", left.kind, left.inner_motivation),
            right_signal: format!("更偏 {}：{}", right.kind, right.inner_motivation),
        },
    ];

    CompareAnalysis {
        left,
        right,
        shared_axes,
        diff_axes,
        harmony_tier: pair.harmony_tier,
        pair_score: pair.scores.overall,
        headline,
        rows,
        self_checks,
    }
}
