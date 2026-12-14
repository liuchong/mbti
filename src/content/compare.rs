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

    let left_tf = left.kind.chars().nth(2).unwrap_or('T');
    let right_tf = right.kind.chars().nth(2).unwrap_or('T');
    let left_sn = left.kind.chars().nth(1).unwrap_or('N');
    let right_sn = right.kind.chars().nth(1).unwrap_or('N');
    let left_jp = left.kind.chars().nth(3).unwrap_or('P');
    let right_jp = right.kind.chars().nth(3).unwrap_or('P');
    let left_ei = left.kind.chars().next().unwrap_or('I');
    let right_ei = right.kind.chars().next().unwrap_or('E');

    let same_prompt = left.kind == right.kind;
    let self_checks = if same_prompt {
        [
            SelfCheckPrompt {
                scene: "1. 周末自由且无人打扰时，你最自然的充能节奏是？",
                left_signal: format!(
                    "确认是 {}：深度投入「{}」带来的心流或个人探索中。",
                    left.kind, left.strengths[0].title
                ),
                right_signal: "或许有偏差：其实我必须靠外出见人、即时变化或外部规则才不焦躁。"
                    .to_string(),
            },
            SelfCheckPrompt {
                scene: "2. 做完一次重要选择后，你内心最容易反复校验的是？",
                left_signal: format!(
                    "确认是 {}：逻辑/价值观是否契合「{}」。",
                    left.kind, left.inner_motivation
                ),
                right_signal: "或许有偏差：我更在意有没有按传统稳妥经验或外部一致意见办事。"
                    .to_string(),
            },
            SelfCheckPrompt {
                scene: "3. 团队陷入僵局时，你下意识最想扮演哪个角色？",
                left_signal: format!("确认是 {}：{}", left.kind, left.workplace_role),
                right_signal: "或许有偏差：更习惯退后观望气氛或直接按他人排好的分工执行。"
                    .to_string(),
            },
            SelfCheckPrompt {
                scene: "4. 出现突发变故打乱原有节奏时，你的第一反应？",
                left_signal: format!(
                    "确认是 {}：借主导「{}」快速重新锚定局面。",
                    left.kind, left.functions_conscious[0]
                ),
                right_signal: "或许有偏差：感到彻底不知所措，只能依赖熟悉流程硬扛。".to_string(),
            },
            SelfCheckPrompt {
                scene: "5. 连续几周透支疲劳后，你最常滑向哪种失衡警告？",
                left_signal: format!(
                    "确认是 {}：容易踩进「{}」对应的消耗模式。",
                    left.kind, left.blindspots[0].title
                ),
                right_signal: "或许有偏差：试着用上面的「高混淆类型」切换一个相邻类型对照看看。"
                    .to_string(),
            },
        ]
    } else {
        [
            SelfCheckPrompt {
                scene: "1. 刚拿到一个跨领域、信息杂乱的新任务时，你第一反应先干嘛？",
                left_signal: format!(
                    "更偏 {}：先抓「{}」（{}），把「{}」当作第一个切入口。",
                    left.kind,
                    left.functions_conscious[0],
                    if left_sn == 'N' {
                        "先找背后趋势或底层框架"
                    } else {
                        "先看已有真实样本与边界条件"
                    },
                    left.strengths[0].title
                ),
                right_signal: format!(
                    "更偏 {}：先调动「{}」（{}），围绕「{}」立刻打开局面。",
                    right.kind,
                    right.functions_conscious[0],
                    if right_sn == 'N' {
                        "先发散重构方向与全局图景"
                    } else {
                        "先从眼下可落地的具体抓手推进"
                    },
                    right.strengths[0].title
                ),
            },
            SelfCheckPrompt {
                scene: "2. 当两个方案看起来都能完成任务，你内心真正的淘汰标准是？",
                left_signal: format!(
                    "更偏 {}：只要「{}」过关就行——{}。",
                    left.kind,
                    if left_tf == 'T' {
                        "逻辑因果或投入产出"
                    } else {
                        "内在真实感受与人际质感"
                    },
                    if left_tf == 'T' {
                        "就算大家一开始不习惯，也选结构更硬核的那套"
                    } else {
                        "如果大家做着别扭或违背我心底在意，效率再高也不舒服"
                    }
                ),
                right_signal: format!(
                    "更偏 {}：优先守护「{}」——{}。",
                    right.kind,
                    if right_tf == 'T' {
                        "客观标准与可验证效果"
                    } else {
                        "价值认同与关系温度"
                    },
                    if right_tf == 'T' {
                        "习惯先挑漏洞校准对错，再安抚情绪细节"
                    } else {
                        "更看重方案是否真心合理、参与者能否彼此信任"
                    }
                ),
            },
            SelfCheckPrompt {
                scene: "3. 面对一周未完事项与突发新机会，你的日程开关倾向哪边？",
                left_signal: format!(
                    "更偏 {}：{}",
                    left.kind,
                    if left_jp == 'J' {
                        "事情没落地心里就不踏实，哪怕提前压缩选项也要早点定盘收口"
                    } else {
                        "不喜欢被早早锁死路径，保留弹性让我随时吸收新线索调整出更优解"
                    }
                ),
                right_signal: format!(
                    "更偏 {}：{}",
                    right.kind,
                    if right_jp == 'J' {
                        "有清晰时间表、截止线和定稿节点时才最从容，临时乱变最耗精力"
                    } else {
                        "在自由探索和临时应变时最有活力，过早写死细则反而容易卡住手脚"
                    }
                ),
            },
            SelfCheckPrompt {
                scene: "4. 刚结束连续 3 小时陌生社交或高密度讨论后，你在想什么？",
                left_signal: format!(
                    "更偏 {}：{}",
                    left.kind,
                    if left_ei == 'I' {
                        "哪怕刚才聊得不错，回家路上也必须彻底安静独处回血，脑子才重新转起来"
                    } else {
                        "状态反而热起来了，还想把刚才迸出的点子找人继续撞一撞或趁热推进"
                    }
                ),
                right_signal: format!(
                    "更偏 {}：{}",
                    right.kind,
                    if right_ei == 'I' {
                        "觉得电量掉得很快，需要关掉聊天窗口、先消化完刚刚记下的信息碎片"
                    } else {
                        "越和有想法的人对话越来劲，一个人闷头闭门太久反而容易思路变窄"
                    }
                ),
            },
            SelfCheckPrompt {
                scene: "5. 哪一句平时来自伴侣或同事的评价，最容易瞬间戳中你的盲区？",
                left_signal: format!(
                    "更偏 {}：别人总提醒我容易「{}」，平时没在意但疲惫时确实明显。",
                    left.kind, left.blindspots[0].title
                ),
                right_signal: format!(
                    "更偏 {}：别人常反馈我在压力下容易「{}」，越急越管不住这股惯性。",
                    right.kind, right.blindspots[0].title
                ),
            },
        ]
    };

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confusing_presets_self_checks_are_distinct_and_non_redundant() {
        for preset in CONFUSING_PRESETS {
            let cmp = compare_types(preset.left, preset.right);
            for (idx, item) in cmp.self_checks.iter().enumerate() {
                assert!(!item.scene.is_empty());
                assert_ne!(
                    item.left_signal, item.right_signal,
                    "{} vs {} check {idx} should not duplicate signals",
                    preset.left, preset.right
                );
                assert!(
                    item.left_signal.contains(preset.left)
                        && item.right_signal.contains(preset.right),
                    "self-check should name both compared types cleanly"
                );
                // Ensure we do not verbatim-repeat the decision_mechanism table row
                assert!(
                    !item.left_signal.contains(cmp.left.decision_mechanism),
                    "self-check should offer scenario choices rather than verbatim table text"
                );
            }
        }
        let same = compare_types("INFJ", "INFJ");
        assert_eq!(same.self_checks.len(), 5);
        assert_ne!(
            same.self_checks[0].left_signal,
            same.self_checks[0].right_signal
        );
    }
}
