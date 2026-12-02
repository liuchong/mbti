use crate::account_store::TeamMember;
use crate::content::compatibility::{analyze_pair, HarmonyTier};
use crate::content::types_data::profile_for;

#[derive(Clone, Debug)]
pub struct AxisDistribution {
    pub left_char: char,
    pub right_char: char,
    pub left_label: &'static str,
    pub right_label: &'static str,
    pub left_count: usize,
    pub right_count: usize,
    pub left_percent: u8,
    pub right_percent: u8,
}

#[derive(Clone, Debug)]
pub struct RoleShare {
    pub slug: &'static str,
    pub label: &'static str,
    pub count: usize,
    pub percent: u8,
}

#[derive(Clone, Debug)]
pub struct FunctionCoverage {
    pub code: &'static str,
    pub label: &'static str,
    pub count: usize,
    pub carriers: Vec<String>,
    pub status: &'static str,
}

#[derive(Clone, Debug)]
pub struct TeamPairHighlight {
    pub left_name: String,
    pub left_kind: String,
    pub right_name: String,
    pub right_kind: String,
    pub score: u8,
    pub tier: HarmonyTier,
    pub relation_label: &'static str,
    pub tip: String,
}

#[derive(Clone, Debug)]
pub struct TeamAnalysis {
    pub member_count: usize,
    pub axes: [AxisDistribution; 4],
    pub roles: [RoleShare; 4],
    pub functions: [FunctionCoverage; 8],
    pub blindspots: Vec<String>,
    pub strengths: Vec<String>,
    pub best_pairs: Vec<TeamPairHighlight>,
    pub tension_pairs: Vec<TeamPairHighlight>,
    pub meeting_advice: String,
    pub decision_advice: String,
    pub division_advice: Vec<String>,
}

const FUNC_META: [(&str, &str); 8] = [
    ("Te", "效率统筹与落地"),
    ("Ti", "底层逻辑与原理校验"),
    ("Fe", "团队共识与人际润滑"),
    ("Fi", "价值底线与真诚共情"),
    ("Ni", "长期愿景与战略收敛"),
    ("Ne", "发散破局与跨界创意"),
    ("Si", "经验复盘与稳定秩序"),
    ("Se", "当下执行与临场应变"),
];

fn top_two_functions(kind: &str) -> [&'static str; 2] {
    match kind {
        "INTJ" => ["Ni", "Te"],
        "INTP" => ["Ti", "Ne"],
        "ENTJ" => ["Te", "Ni"],
        "ENTP" => ["Ne", "Ti"],
        "INFJ" => ["Ni", "Fe"],
        "INFP" => ["Fi", "Ne"],
        "ENFJ" => ["Fe", "Ni"],
        "ENFP" => ["Ne", "Fi"],
        "ISTJ" => ["Si", "Te"],
        "ISFJ" => ["Si", "Fe"],
        "ESTJ" => ["Te", "Si"],
        "ESFJ" => ["Fe", "Si"],
        "ISTP" => ["Ti", "Se"],
        "ISFP" => ["Fi", "Se"],
        "ESTP" => ["Se", "Ti"],
        "ESFP" => ["Se", "Fi"],
        _ => ["Ti", "Ne"],
    }
}

pub fn analyze_team(members: &[TeamMember]) -> TeamAnalysis {
    let valid_members: Vec<TeamMember> = members
        .iter()
        .filter(|m| crate::content::valid_kind(&m.kind.trim().to_ascii_uppercase()))
        .take(8)
        .map(|m| TeamMember {
            name: if m.name.trim().is_empty() {
                m.kind.trim().to_ascii_uppercase()
            } else {
                m.name.trim().to_string()
            },
            role: m.role.trim().to_string(),
            kind: m.kind.trim().to_ascii_uppercase(),
        })
        .collect();
    let total = valid_members.len().max(1);

    let axis_specs = [
        ('E', 'I', "外向 E（外化讨论）", "内向 I（深度静思）"),
        ('S', 'N', "实感 S（事实落地）", "直觉 N（趋势构想）"),
        ('T', 'F', "思考 T（逻辑效率）", "情感 F（共识体验）"),
        ('J', 'P', "判断 J（计划收口）", "知觉 P（弹性探索）"),
    ];

    let axes = std::array::from_fn(|idx| {
        let (lc, rc, ll, rl) = axis_specs[idx];
        let left_count = valid_members
            .iter()
            .filter(|m| m.kind.chars().nth(idx) == Some(lc))
            .count();
        let right_count = valid_members.len().saturating_sub(left_count);
        let left_percent = ((left_count * 100) / total) as u8;
        let right_percent = 100_u8.saturating_sub(left_percent);
        AxisDistribution {
            left_char: lc,
            right_char: rc,
            left_label: ll,
            right_label: rl,
            left_count,
            right_count,
            left_percent,
            right_percent,
        }
    });

    let role_specs = [
        ("analysts", "分析家 NT（战略与架构）"),
        ("diplomats", "外交家 NF（愿景与共识）"),
        ("sentinels", "守卫者 SJ（秩序与交付）"),
        ("explorers", "探险家 SP（机动与体验）"),
    ];

    let roles = std::array::from_fn(|idx| {
        let (slug, label) = role_specs[idx];
        let count = valid_members
            .iter()
            .filter(|m| profile_for(&m.kind).role_slug == slug)
            .count();
        RoleShare {
            slug,
            label,
            count,
            percent: ((count * 100) / total) as u8,
        }
    });

    let functions = std::array::from_fn(|idx| {
        let (code, label) = FUNC_META[idx];
        let mut carriers = Vec::new();
        for member in &valid_members {
            let top2 = top_two_functions(&member.kind);
            if top2.contains(&code) {
                carriers.push(format!("{}({})", member.name, member.kind));
            }
        }
        let count = carriers.len();
        let status = if count == 0 {
            "缺失盲区"
        } else if count == 1 {
            "单点覆盖"
        } else {
            "稳健覆盖"
        };
        FunctionCoverage {
            code,
            label,
            count,
            carriers,
            status,
        }
    });

    let mut blindspots = Vec::new();
    let mut strengths = Vec::new();

    if axes[0].left_percent >= 75 {
        blindspots.push("团队高度偏外向（E ≥ 75%）：讨论节奏快、声音大，容易在未深思透彻前匆忙拍板，忽略少数沉默成员的优质观察。建议实行「会前书面思考 5 分钟」规则。".to_string());
    } else if axes[0].right_percent >= 75 {
        blindspots.push("团队高度偏内向（I ≥ 75%）：深度攻坚能力极强，但对外发声、跨部门拉通和及时暴露卡点偏弱。建议明确一名对外同步接口人并固定每周简短对齐。".to_string());
    } else {
        strengths.push(
            "E/I 能量结构均衡：兼具深度钻研与外部沟通声量，既沉得下去又推得出去。".to_string(),
        );
    }

    if axes[1].left_percent >= 75 {
        blindspots.push("团队高度偏实感（S ≥ 75%）：执行落地极其可靠，但面对行业范式跃迁容易过于依赖历史经验。建议每季度引入外部前沿视野做一次「反共识红队评审」。".to_string());
    } else if axes[1].right_percent >= 75 {
        blindspots.push("团队高度偏直觉（N ≥ 75%）：战略构想与创意丰沛，但容易高估执行速度、低估琐碎细节和验收成本。建议强制为每个项目绑定清晰验收清单与真实用户走查。".to_string());
    } else {
        strengths.push(
            "S/N 视野与落地兼备：既有看清趋势的望远镜，也有核查事实细节的显微镜。".to_string(),
        );
    }

    if axes[2].left_percent >= 75 {
        blindspots.push("团队高度偏思考（T ≥ 75%）：决策冷峻高效，但长期容易忽略成员疲惫、客户情绪体验和组织归属感。建议在评审中显式增设「用户情绪与团队负荷」检查项。".to_string());
    } else if axes[2].right_percent >= 75 {
        blindspots.push("团队高度偏情感（F ≥ 75%）：凝聚力与同理心极佳，但在需要淘汰低效方案、划分硬性绩效边界时容易因顾及情面拖延决断。建议引入客观数据指标做公正裁判。".to_string());
    } else {
        strengths.push(
            "T/F 理性与温度平衡：既能坚持原则做客观取舍，又懂得照顾团队人心与用户体验。"
                .to_string(),
        );
    }

    if axes[3].left_percent >= 75 {
        blindspots.push("团队高度偏判断（J ≥ 75%）：排期严谨、准点率极高，但突发变化时容易紧绷抗拒调整，甚至过早锁死探索空间。建议为创新任务明留 15% 弹性试错窗口。".to_string());
    } else if axes[3].right_percent >= 75 {
        blindspots.push("团队高度偏知觉（P ≥ 75%）：创意与应变极强，但缺少强硬收口力量，容易出现「80% 完成度无限打磨、临近死线集体熬夜」的风险。建议设立不可妥协的阶段冻结日。".to_string());
    } else {
        strengths.push(
            "J/P 规划与弹性互补：既有稳步收口里程碑，又有临场敏捷转向的回旋余地。".to_string(),
        );
    }

    // Add missing cognitive function warnings
    let missing_funcs: Vec<&str> = functions
        .iter()
        .filter(|f| f.count == 0)
        .map(|f| f.code)
        .collect();
    if !missing_funcs.is_empty() {
        blindspots.push(format!(
            "八维主辅功能覆盖盲区（无成员前两功能承载）：{}。在涉及这些环节的评审中，应刻意指定临时「角色扮演校验官」或使用标准化检查单补齐。",
            missing_funcs.join(" / ")
        ));
    }
    if strengths.is_empty() {
        strengths.push("团队成员在局部维度高度聚焦，短期攻坚共识成本低，只要补齐上述盲区防线即可释放极高爆发力。".to_string());
    }

    let mut all_pairs = Vec::new();
    for i in 0..valid_members.len() {
        for j in (i + 1)..valid_members.len() {
            let a = &valid_members[i];
            let b = &valid_members[j];
            let pair = analyze_pair(&a.kind, &b.kind);
            all_pairs.push(TeamPairHighlight {
                left_name: a.name.clone(),
                left_kind: a.kind.clone(),
                right_name: b.name.clone(),
                right_kind: b.kind.clone(),
                score: pair.scores.overall,
                tier: pair.harmony_tier,
                relation_label: pair.relation_kind.label(),
                tip: pair.left_first_step,
            });
        }
    }

    let mut best_pairs = all_pairs.clone();
    best_pairs.sort_by_key(|a| std::cmp::Reverse(a.score));
    best_pairs.truncate(3);

    let mut tension_pairs = all_pairs;
    tension_pairs.sort_by_key(|a| a.score);
    tension_pairs.retain(|p| {
        matches!(
            p.tier,
            HarmonyTier::HighTensionGrowth
                | HarmonyTier::DifferentNeedsRules
                | HarmonyTier::ComplementaryTranslate
        )
    });
    tension_pairs.truncate(3);

    let meeting_advice = if axes[0].left_percent >= 60 {
        "会议建议（偏 E 团队）：会前 2 小时发出 1 页核心议题，前 5 分钟静默阅读并写下个人意见，避免声音最大的两人主导全场，最后 5 分钟落纸明确责任人与截止日。".to_string()
    } else {
        "会议建议（偏 I/均衡团队）：优先用异步文档完成 80% 背景对齐，会议只聚焦 2–3 个需要现场拍板的分歧点，主持人主动点名邀请内敛专家优先发表观察。".to_string()
    };

    let decision_advice = if axes[2].left_percent >= 60 {
        "决策建议：在严谨 ROI 与逻辑评审之外，强制增设一轮「真实用户体验与一线团队负荷评估」，避免决策纸面最优却在落地时引发隐性抵触。".to_string()
    } else {
        "决策建议：在充分照顾各方共识之后，明确一名最终拍板人并引入客观可验证的数据底线，避免因为追求人人满意而错过窗口期。".to_string()
    };

    let division_advice = valid_members
        .iter()
        .map(|member| {
            let p = profile_for(&member.kind);
            let role_tag = if member.role.is_empty() {
                "团队成员".to_string()
            } else {
                member.role.clone()
            };
            format!(
                "{}（{} · {}）：建议主担「{}」与「{}」，发挥{}；协作中注意防范「{}」。",
                member.name,
                member.kind,
                role_tag,
                p.strengths[0].title,
                p.strengths[1].title,
                p.workplace_role,
                p.blindspots[0].title
            )
        })
        .collect();

    TeamAnalysis {
        member_count: valid_members.len(),
        axes,
        roles,
        functions,
        blindspots,
        strengths,
        best_pairs,
        tension_pairs,
        meeting_advice,
        decision_advice,
        division_advice,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_empty_invalid_and_max_team_boundaries() {
        let empty = analyze_team(&[]);
        assert_eq!(empty.member_count, 0);
        assert_eq!(empty.functions.len(), 8);

        let mixed = vec![
            TeamMember {
                name: "Bad".into(),
                role: "?".into(),
                kind: "XXXX".into(),
            },
            TeamMember {
                name: "One".into(),
                role: "PM".into(),
                kind: "ENFJ".into(),
            },
            TeamMember {
                name: "Two".into(),
                role: "Dev".into(),
                kind: "ISTP".into(),
            },
        ];
        let res = analyze_team(&mixed);
        assert_eq!(res.member_count, 2);
        assert!(!res.best_pairs.is_empty());
    }
}
