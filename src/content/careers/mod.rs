mod catalog_a;
mod catalog_b;
mod strategies;

use crate::content::types_data::profile_for;

#[derive(Clone, Copy, Debug)]
pub struct CareerCategoryMeta {
    pub slug: &'static str,
    pub label: &'static str,
    pub summary: &'static str,
}

pub const CAREER_CATEGORIES: [CareerCategoryMeta; 10] = [
    CareerCategoryMeta {
        slug: "tech",
        label: "技术与数据",
        summary: "系统架构、工程研发、算法研究、数据建模与安全攻防。",
    },
    CareerCategoryMeta {
        slug: "product",
        label: "产品与战略",
        summary: "产品定义、商业策略、管理咨询、跨部门项目推进与行业研究。",
    },
    CareerCategoryMeta {
        slug: "finance",
        label: "商业与金融",
        summary: "量化研究、权益投资、风投并购、财务经营、审计风控与商事法律。",
    },
    CareerCategoryMeta {
        slug: "creative",
        label: "创意与内容",
        summary: "创意策划、深度写作、编剧叙事、游戏世界观、纪录片与独立艺术。",
    },
    CareerCategoryMeta {
        slug: "design",
        label: "设计体验",
        summary: "用户研究、交互产品设计、设计系统、建筑空间、工业与策展美学。",
    },
    CareerCategoryMeta {
        slug: "education",
        label: "教育与学术",
        summary: "科研教学、课程研发、企业教练、生涯咨询、科普传播与知识管理。",
    },
    CareerCategoryMeta {
        slug: "people",
        label: "心理与人力",
        summary: "心理咨询、组织发展、人才伙伴、高端猎头、社区生态与公关公益。",
    },
    CareerCategoryMeta {
        slug: "operations",
        label: "运营与供应链",
        summary: "业务运营、供应链采购、PMO 交付、客户成功、活动与现场应急调度。",
    },
    CareerCategoryMeta {
        slug: "healthcare",
        label: "医疗与照护",
        summary: "临床诊疗、急诊处置、临床药学、运动康复、护理协调与健康管理。",
    },
    CareerCategoryMeta {
        slug: "growth",
        label: "创业与市场销售",
        summary: "创业建队、商业增长、品牌整合营销、大客户销售、商务拓展与独立开发。",
    },
];

#[derive(Clone, Copy, Debug)]
pub struct CareerEntry {
    pub slug: &'static str,
    pub title: &'static str,
    pub category: &'static str,
    pub one_liner: &'static str,
    pub daily_reality: &'static str,
    pub cognitive_fit: &'static str,
    pub best_types: &'static [&'static str],
    pub secondary_types: &'static [&'static str],
    pub growth_tracks: &'static str,
    pub energy_drains: &'static str,
    pub entry_and_skills: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct PitfallCareer {
    pub title: &'static str,
    pub why_draining: &'static str,
    pub crafting_fix: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct WorkEnvironmentProfile {
    pub collaboration_density: &'static str,
    pub autonomy_need: &'static str,
    pub feedback_cycle: &'static str,
    pub hierarchy_tolerance: &'static str,
    pub change_cadence: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct TypeCareerProfile {
    pub kind: &'static str,
    pub mission_statement: &'static str,
    pub ideal_work_env: WorkEnvironmentProfile,
    pub recommended_career_slugs: &'static [&'static str],
    pub pitfall_careers: &'static [PitfallCareer],
    pub as_leader: &'static str,
    pub upward_management: &'static str,
    pub resume_and_interview: &'static str,
    pub negotiation_strategy: &'static str,
    pub career_pivot_experiments: &'static [&'static str],
}

#[derive(Clone, Debug)]
pub struct CareerFitAssessment {
    pub kind: String,
    pub level_label: &'static str,
    pub score: u8,
    pub summary: String,
    pub strengths_in_role: String,
    pub watchouts_in_role: String,
}

pub fn category_label(slug: &str) -> &'static str {
    CAREER_CATEGORIES
        .iter()
        .find(|item| item.slug == slug)
        .map(|item| item.label)
        .unwrap_or("综合领域")
}

pub fn all_careers() -> Vec<&'static CareerEntry> {
    let mut all = Vec::with_capacity(catalog_a::CAREERS_A.len() + catalog_b::CAREERS_B.len());
    all.extend(catalog_a::CAREERS_A.iter());
    all.extend(catalog_b::CAREERS_B.iter());
    all
}

pub fn career_by_slug(slug: &str) -> Option<&'static CareerEntry> {
    catalog_a::CAREERS_A
        .iter()
        .chain(catalog_b::CAREERS_B.iter())
        .find(|entry| entry.slug == slug)
}

pub fn filter_careers(
    category: Option<&str>,
    kind: Option<&str>,
    query: Option<&str>,
) -> Vec<&'static CareerEntry> {
    let category_filter = category
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "all");
    let kind_filter = kind
        .map(|s| s.trim().to_ascii_uppercase())
        .filter(|s| s.len() == 4);
    let query_filter = query
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty());

    all_careers()
        .into_iter()
        .filter(|entry| {
            if let Some(cat) = category_filter {
                if entry.category != cat {
                    return false;
                }
            }
            if let Some(ref k) = kind_filter {
                let in_best = entry.best_types.contains(&k.as_str());
                let in_sec = entry.secondary_types.contains(&k.as_str());
                if !in_best && !in_sec {
                    return false;
                }
            }
            if let Some(ref q) = query_filter {
                let hay = format!(
                    "{} {} {} {} {} {}",
                    entry.title,
                    entry.slug,
                    category_label(entry.category),
                    entry.one_liner,
                    entry.cognitive_fit,
                    entry.entry_and_skills
                )
                .to_ascii_lowercase();
                if !hay.contains(q.as_str()) {
                    return false;
                }
            }
            true
        })
        .collect()
}

pub fn career_profile_for(kind: &str) -> &'static TypeCareerProfile {
    strategies::career_profile_for(kind)
}

pub fn recommended_careers_for(kind: &str) -> Vec<&'static CareerEntry> {
    career_profile_for(kind)
        .recommended_career_slugs
        .iter()
        .filter_map(|slug| career_by_slug(slug))
        .collect()
}

pub fn career_fit_for_type(entry: &CareerEntry, kind: &str) -> CareerFitAssessment {
    let profile = profile_for(kind);
    let strategy = career_profile_for(kind);
    let is_recommended = strategy.recommended_career_slugs.contains(&entry.slug);
    let best_pos = entry.best_types.iter().position(|t| *t == kind);
    let sec_pos = entry.secondary_types.iter().position(|t| *t == kind);
    let is_best = best_pos.is_some();
    let is_secondary = sec_pos.is_some();

    let max_shared_best = entry
        .best_types
        .iter()
        .map(|candidate| {
            candidate
                .chars()
                .zip(kind.chars())
                .filter(|(a, b)| a == b)
                .count()
        })
        .max()
        .unwrap_or(1);
    let max_shared_sec = entry
        .secondary_types
        .iter()
        .map(|candidate| {
            candidate
                .chars()
                .zip(kind.chars())
                .filter(|(a, b)| a == b)
                .count()
        })
        .max()
        .unwrap_or(0);
    let role_affinity = entry
        .best_types
        .iter()
        .any(|t| profile_for(t).role_slug == profile.role_slug);

    if is_best || is_recommended {
        let score = if is_best && is_recommended {
            let rank_bonus = best_pos.map(|p| 3usize.saturating_sub(p)).unwrap_or(0) as u8;
            (91 + rank_bonus + u8::from(role_affinity)).clamp(90, 96)
        } else if is_best {
            let rank_bonus = best_pos.map(|p| 3usize.saturating_sub(p)).unwrap_or(0) as u8;
            (85 + rank_bonus).clamp(84, 89)
        } else {
            (83 + u8::from(is_secondary) * 3 + u8::from(role_affinity) * 2).clamp(82, 88)
        };
        CareerFitAssessment {
            kind: kind.to_string(),
            level_label: "核心高适配",
            score,
            summary: format!(
                "{}（{}）的核心工作节奏与 {} 高度契合，你的主导认知链 {} 可以在这类岗位高频产出结构性价值。",
                profile.kind,
                profile.name,
                entry.title,
                profile.functions_conscious[..2].join(" + ")
            ),
            strengths_in_role: format!(
                "你的优势「{}」「{}」与「{}」能直接对应此岗位核心诉求：{}；环境诉求上，建议重点对齐「{}」。",
                profile.strengths[0].title,
                profile.strengths[1].title,
                profile.strengths[2].title,
                entry.cognitive_fit,
                strategy.ideal_work_env.feedback_cycle
            ),
            watchouts_in_role: format!(
                "即使高适配，也需防范你的盲点「{}」与「{}」被该岗位消耗源放大：{}",
                profile.blindspots[0].title, profile.blindspots[1].title, entry.energy_drains
            ),
        }
    } else if is_secondary {
        let sec_bonus = sec_pos.map(|p| 3usize.saturating_sub(p)).unwrap_or(0) as u8;
        let score = (72 + sec_bonus + (max_shared_best.min(3) as u8) + u8::from(role_affinity))
            .clamp(71, 79);
        CareerFitAssessment {
            kind: kind.to_string(),
            level_label: "跨界潜力适配",
            score,
            summary: format!(
                "{}（{}）在 {} 中具备很强的差异化竞争力：虽然不是最刻板的默认人选，但往往能带入同行稀缺的视角。",
                profile.kind, profile.name, entry.title
            ),
            strengths_in_role: format!(
                "你可以用「{}」与「{}」作为切入武器，补强团队常规做法的盲区。",
                profile.strengths[0].title, profile.strengths[2].title
            ),
            watchouts_in_role: format!(
                "入场前建议重点评估该岗位日常中的高频要求：{}，并刻意防止「{}」在压力下暴露，提前设计搭档互补机制。",
                entry.energy_drains, profile.blindspots[0].title
            ),
        }
    } else if max_shared_best >= 3 {
        let score = (62 + max_shared_sec.min(4) as u8 + u8::from(role_affinity) * 2).clamp(61, 69);
        CareerFitAssessment {
            kind: kind.to_string(),
            level_label: "条件适配 · 需选对细分团队",
            score,
            summary: format!(
                "{} 通常更依赖 {} 等类型的自然偏好；{}（{}）与高适配阵营共享 {} 项核心倾向，选对细分子方向依然可以做得游刃有余。",
                entry.title,
                entry.best_types.join(" / "),
                profile.kind,
                profile.name,
                max_shared_best
            ),
            strengths_in_role: format!(
                "可优先把工作比重挪向发挥「{}」的模块，并确保团队符合「{}」。",
                profile.strengths[0].title, strategy.ideal_work_env.autonomy_need
            ),
            watchouts_in_role: format!(
                "警惕长期硬扛非偏好环节叠加「{}」导致的隐性耗竭：{}；必要时通过分工或接口重构减负。",
                profile.blindspots[0].title, entry.energy_drains
            ),
        }
    } else {
        let score = (44
            + (max_shared_best * 4) as u8
            + (max_shared_sec.min(3) * 2) as u8
            + u8::from(role_affinity) * 3)
            .clamp(42, 59);
        CareerFitAssessment {
            kind: kind.to_string(),
            level_label: "逆偏好挑战 · 需强任务重构",
            score,
            summary: format!(
                "{} 高度依赖 {} 的工作惯性，与 {}（{}）的自然能量流差异较大；若已身处该岗位，关键是改造任务重心而非长期硬憋。",
                entry.title,
                entry.best_types.join(" / "),
                profile.kind,
                profile.name
            ),
            strengths_in_role: format!(
                "用「{}」和「{}」切入该领域内的分析、策略或协作改进环节，不要同质化拼消耗。",
                profile.strengths[0].title, profile.strengths[1].title
            ),
            watchouts_in_role: format!(
                "该岗位常见的消耗源「{}」极易触发你的「{}」，建议同步评估斜杠微调或低风险转行实验。",
                entry.energy_drains, profile.blindspots[0].title
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::PERSONALITY_KINDS;
    use std::collections::HashSet;

    #[test]
    fn career_fit_scoring_preserves_bounds_ordering_and_differentiation() {
        let mut distinct_scores = HashSet::new();
        for &kind in &PERSONALITY_KINDS {
            let mut best_min = u8::MAX;
            let mut sec_max = 0u8;
            let mut rev_max = 0u8;
            for entry in all_careers() {
                let fit = career_fit_for_type(entry, kind);
                assert!(
                    (42..=96).contains(&fit.score),
                    "{kind} / {} score {} out of range",
                    entry.slug,
                    fit.score
                );
                distinct_scores.insert(fit.score);
                if entry.best_types.contains(&kind) {
                    best_min = best_min.min(fit.score);
                } else if !career_profile_for(kind)
                    .recommended_career_slugs
                    .contains(&entry.slug)
                {
                    if entry.secondary_types.contains(&kind) {
                        sec_max = sec_max.max(fit.score);
                    } else {
                        rev_max = rev_max.max(fit.score);
                    }
                }
            }
            assert!(
                best_min > sec_max && sec_max >= rev_max,
                "{kind} ordering violated: best_min={best_min}, sec_max={sec_max}, rev_max={rev_max}"
            );
        }
        assert!(
            distinct_scores.len() >= 10,
            "career scores should be nuanced rather than 4 flat constants, got {:?}",
            distinct_scores
        );
    }
}
