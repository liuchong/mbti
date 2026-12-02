use crate::assessment::{
    dimension_interpretation, dimension_title, preference_clarity_copy, ResultModel,
};
use crate::content::{
    analyze_pair, career_profile_for, compare_types, personality_avatar_asset, profile_for,
    recommended_careers_for, role_accent_hex, topic_content, TopicDomain, PERSONALITY_KINDS,
};
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::Path;

pub const BUNDLED_FONT_BYTES: &[u8] = include_bytes!("../assets/fonts/NotoSansSC-MBTI.ttf");

pub fn escape_html(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn escape_xml(input: &str) -> String {
    escape_html(input).replace('\'', "&apos;")
}

pub fn escape_js_string(input: &str) -> String {
    let mut escaped = String::with_capacity(input.len() + 2);
    escaped.push('"');
    for ch in input.chars() {
        match ch {
            '\\' => escaped.push_str("\\\\"),
            '"' => escaped.push_str("\\\""),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '<' => escaped.push_str("\\u003c"),
            '>' => escaped.push_str("\\u003e"),
            '&' => escaped.push_str("\\u0026"),
            other => escaped.push(other),
        }
    }
    escaped.push('"');
    escaped
}

pub fn content_digest(lines: &[String]) -> u64 {
    let mut hasher = DefaultHasher::new();
    for line in lines {
        line.hash(&mut hasher);
        0xffu8.hash(&mut hasher);
    }
    // Mix bundled font length so font updates automatically invalidate old export cache.
    BUNDLED_FONT_BYTES.len().hash(&mut hasher);
    hasher.finish()
}

pub fn report_lines(result: &ResultModel) -> Vec<String> {
    let profile = result.profile;
    let career_profile = career_profile_for(&result.kind);
    let rec_careers = recommended_careers_for(&result.kind);

    let mut lines = vec![
        "MBTI 深度专业人格报告".to_string(),
        format!(
            "类型：{} · {}（{}）",
            result.type_with_stability(),
            profile.name,
            profile.avatar_name
        ),
        format!(
            "阵营：{} · 题量 {} 题 · 倾向清晰度 {}%",
            profile.role, result.answered_count, result.confidence
        ),
        format!(
            "跨场景稳态：{}（一致度 {}%）",
            result.stability_label(),
            result.stability_score
        ),
        "".to_string(),
        "一、核心画像与内外在反差".to_string(),
        profile.core_summary.to_string(),
        format!("一句话定位：{}", profile.tagline),
        format!("化身隐喻（{}）：{}", profile.avatar_name, profile.avatar_story),
        format!("内在驱动力：{}", profile.inner_motivation),
        format!("别人眼中的你：{}", profile.public_vs_private.0),
        format!("真实的内在世界：{}", profile.public_vs_private.1),
        format!("信息获取与决策链：{}", profile.decision_mechanism),
        format!("如何理解清晰度：{}", preference_clarity_copy(result.confidence)),
        "重要提醒：类型描述的是更自然的心理偏好，不等同于能力、品格、成熟度、职业资格或关系命运。请结合你的成长经历、技能积累与现实情境共同理解。".to_string(),
        "".to_string(),
        "二、四维倾向得分解读".to_string(),
    ];

    for dim in result.dimensions {
        lines.push(format!(
            "• {}：{} {:.0} / {} {:.0}，{} 倾向 {}%。{}",
            dimension_title(dim.left, dim.right),
            dim.left,
            dim.left_score,
            dim.right,
            dim.right_score,
            dim.winner,
            dim.percent,
            dimension_interpretation(dim.winner)
        ));
    }
    if !result.borderline_axes.is_empty() {
        let joined = result
            .borderline_axes
            .iter()
            .map(|c| c.to_string())
            .collect::<Vec<_>>()
            .join("、");
        lines.push(format!(
            "阅读建议：你在 {} 维度上接近中线（50%-58%），具备较高情境弹性，建议重点结合第二十章相似类型辨析进一步核对。",
            joined
        ));
    }

    lines.extend([
        "".to_string(),
        "三、20 项行为子维度精细剖面".to_string(),
        "子维度剖面将四个主维度细拆为 20 项日常可观察行为习惯，帮助你看见同类型内部为何存在显著个体差异，并标出你的反偏好独特亮点。".to_string(),
    ]);
    for facet in &result.facets {
        let tag = if facet.is_out_of_preference {
            "【反偏好亮点】"
        } else {
            ""
        };
        lines.push(format!(
            "• {}（{} vs {}）：倾向「{}」{}%{}。{}",
            facet.meta.name,
            facet.meta.left_label,
            facet.meta.right_label,
            facet.winner_label(),
            facet.percent,
            tag,
            if facet.note.is_empty() {
                facet.meta.summary
            } else {
                &facet.note
            }
        ));
    }

    lines.extend([
        "".to_string(),
        "四、荣格八维认知功能全栈（主 4 + 阴影 4）".to_string(),
        format!("意识功能栈：{}", profile.functions_conscious.join(" → ")),
        format!("阴影功能栈：{}", profile.functions_shadow.join(" → ")),
        format!("阴影动力学综述：{}", profile.shadow_summary),
    ]);
    for cog in &result.cognitive_scores {
        let group = if cog.is_conscious {
            "意识主栈"
        } else {
            "阴影栈"
        };
        lines.push(format!(
            "• {}｜{}（{} · 活跃指数 {}）：{}",
            cog.role_in_stack, cog.label, group, cog.score, cog.description
        ));
    }

    lines.extend([
        "".to_string(),
        "五、Loop 内耗循环与 Grip 高压脱困手册".to_string(),
        format!("【内耗循环：{}】", profile.loop_pattern.name),
        format!("典型症状：{}", profile.loop_pattern.symptoms),
        format!("高频诱因：{}", profile.loop_pattern.triggers),
    ]);
    for step in profile.loop_pattern.recovery {
        lines.push(format!("• Loop 破局：{step}"));
    }
    lines.extend([
        format!("【高压抓握：{}】", profile.grip_pattern.name),
        format!("典型症状：{}", profile.grip_pattern.symptoms),
        format!("高频诱因：{}", profile.grip_pattern.triggers),
    ]);
    for step in profile.grip_pattern.recovery {
        lines.push(format!("• Grip 恢复：{step}"));
    }

    lines.extend(["".to_string(), "六、五大深度优势与高能场景".to_string()]);
    for item in profile.strengths {
        lines.push(format!(
            "• {}：典型场景——{} 价值贡献——{}",
            item.title, item.scene, item.guidance
        ));
    }

    lines.extend(["".to_string(), "七、五大常见盲点与修正动作".to_string()]);
    for item in profile.blindspots {
        lines.push(format!(
            "• {}：触发场景——{} 修正微动作——{}",
            item.title, item.scene, item.guidance
        ));
    }

    lines.extend([
        "".to_string(),
        "八、职业战略、适配岗位与避坑预警".to_string(),
        format!("职业使命定位：{}", career_profile.mission_statement),
        format!(
            "协作密度偏好：{}",
            career_profile.ideal_work_env.collaboration_density
        ),
        format!(
            "自主度需求：{}",
            career_profile.ideal_work_env.autonomy_need
        ),
        format!(
            "反馈周期偏好：{}",
            career_profile.ideal_work_env.feedback_cycle
        ),
        format!(
            "层级容忍度：{}",
            career_profile.ideal_work_env.hierarchy_tolerance
        ),
        format!(
            "变化节奏适配：{}",
            career_profile.ideal_work_env.change_cadence
        ),
        "【核心适配细分岗位】".to_string(),
    ]);
    for job in rec_careers {
        lines.push(format!(
            "• {}：{} 核心日常——{}",
            job.title, job.one_liner, job.daily_reality
        ));
    }
    lines.push("【四大易消耗避坑岗位与任务重构】".to_string());
    for pit in career_profile.pitfall_careers {
        lines.push(format!(
            "• {}：为何消耗——{} 重构方案——{}",
            pit.title, pit.why_draining, pit.crafting_fix
        ));
    }

    lines.extend([
        "".to_string(),
        "九、求职面试、谈薪、领导力与转行实验".to_string(),
        format!("作为领导者：{}", career_profile.as_leader),
        format!("向上管理策略：{}", career_profile.upward_management),
        format!(
            "简历与 STAR 面试策略：{}",
            career_profile.resume_and_interview
        ),
        format!("谈薪与价值议价：{}", career_profile.negotiation_strategy),
        "【低风险转行/副业试错微实验】".to_string(),
    ]);
    for exp in career_profile.career_pivot_experiments {
        lines.push(format!("• {exp}"));
    }

    let topic_chapters = [
        ("十、学习与知识系统专栏", TopicDomain::Learning),
        ("十一、爱情与亲密关系专栏", TopicDomain::Love),
        ("十二、生活节律、空间与恢复系统", TopicDomain::Life),
        ("十三、交友节奏与人际边界专栏", TopicDomain::Friendship),
    ];
    for (heading, domain) in topic_chapters {
        let content = topic_content(&result.kind, domain);
        lines.push("".to_string());
        lines.push(heading.to_string());
        lines.push(content.lead.to_string());
        for section in content.sections {
            lines.push(format!("【{}】", section.title));
            lines.push(section.analysis.to_string());
            for act in section.actions {
                lines.push(format!("• {act}"));
            }
        }
    }

    lines.extend([
        "".to_string(),
        "十四、沟通协作与团队天然定位".to_string(),
        format!("表达风格：{}", profile.communication.style),
        format!("最受用的沟通入口：{}", profile.communication.resonates),
        format!("最反感的沟通雷区：{}", profile.communication.dislikes),
        format!("高效合作口诀：{}", profile.communication.motto),
        format!("团队天然定位：{}", profile.workplace_role),
    ]);
    let career_topic = topic_content(&result.kind, TopicDomain::Career);
    for section in &career_topic.sections[3..5] {
        lines.push(format!("【{}】", section.title));
        lines.push(section.analysis.to_string());
    }

    let growth_topic = topic_content(&result.kind, TopicDomain::Growth);
    lines.extend([
        "".to_string(),
        "十五、30 天微实验与 90 天成长跃迁".to_string(),
        growth_topic.lead.to_string(),
    ]);
    for section in growth_topic.sections {
        lines.push(format!("【{}】", section.title));
        lines.push(section.analysis.to_string());
        for act in section.actions {
            lines.push(format!("• {act}"));
        }
    }

    lines.extend([
        "".to_string(),
        "十六、古今中外代表人物风格解构".to_string(),
        "重要提醒：名人与虚构角色分析仅用于帮助具象化理解人格风格，不代表本人公开测评认证或心理诊断。".to_string(),
    ]);
    for fig in profile.famous_figures {
        lines.push(format!(
            "• {}（{}）：{}",
            fig.name, fig.domain, fig.analysis
        ));
    }

    lines.extend([
        "".to_string(),
        "十七、重点辨析：直觉 N 与知觉 P 的本质区别".to_string(),
        "直觉 N 属于 S/N 维度，回答的是「你如何获取与加工信息」：N 关注模式、趋势、隐喻关联和长远可能，S 关注事实、细节、步骤和现实经验。".to_string(),
        "知觉 P 属于 J/P 维度，回答的是「你如何组织行动与生活节奏」：P 偏好开放弹性、边探索边调整，J 偏好提前计划、清晰边界与及早收口。".to_string(),
        "关键提醒：N 是看世界的镜头，P 是推进事情的节奏。NJ 可以既有高远直觉又极具计划执行力；SP 可以既极其务实又热爱即兴应变。".to_string(),
        "".to_string(),
        "十八、与其他人格相处总论".to_string(),
        "关系协调度反映双方默认的认知翻译成本、互补潜力与修复难度，绝不代表任何关系的必然成败。任何两种人格只要看清底层差异并建立明确边界，都能发展出高信任关系。".to_string(),
    ]);
    for item in profile.relationship_core {
        lines.push(format!("• {item}"));
    }

    lines.extend(["".to_string(), "十九、全 16 型深度关系地图".to_string()]);
    for other in PERSONALITY_KINDS {
        let pair = analyze_pair(&result.kind, other);
        let other_profile = profile_for(other);
        lines.push(format!(
            "【{} × {} {}｜{}｜综合 {} 分】",
            result.kind,
            other,
            other_profile.name,
            pair.harmony_tier.badge(),
            pair.scores.overall
        ));
        lines.push(format!(
            "型间动力学：{}。{}",
            pair.relation_kind.label(),
            pair.cognitive_bridge
        ));
        lines.push(format!(
            "五项分：对话 {} / 价值 {} / 日常 {} / 互补 {} / 修复 {}｜五场景：爱情 {} / 朋友 {} / 同事 {} / 共学 {} / 同居 {}。",
            pair.scores.conversation,
            pair.scores.values,
            pair.scores.daily,
            pair.scores.complement,
            pair.scores.repair,
            pair.scenarios[0].score,
            pair.scenarios[1].score,
            pair.scenarios[2].score,
            pair.scenarios[3].score,
            pair.scenarios[4].score
        ));
        lines.push(format!(
            "双向交流：{} 对 {}——{}",
            pair.left, pair.right, pair.left_to_right_comm.effective
        ));
        lines.push(format!(
            "职场与分工：{}",
            pair.collaboration_guide.division_of_labor
        ));
        lines.push(format!("第一步行动：{}", pair.left_first_step));
    }

    lines.extend(["".to_string(), "二十、相似类型辨析参考".to_string()]);
    if result.close_types.is_empty() {
        lines.push(
            "你本次四维偏好整体清晰度较高，未出现显著边界维；如仍希望横向对照，可在应用内打开「双型深度对比器」查看任意两型差异。".to_string(),
        );
    } else {
        for cand in &result.close_types {
            let cmp = compare_types(&result.kind, &cand.kind);
            lines.push(format!(
                "【{} vs {}（边界维度 {}）】",
                result.kind, cand.kind, cand.flipped_axis
            ));
            lines.push(cand.reason.clone());
            lines.push(cmp.headline);
            lines.push(format!(
                "• 情景辨别自检：{} —— {} | {}",
                cmp.self_checks[0].scene,
                cmp.self_checks[0].left_signal,
                cmp.self_checks[0].right_signal
            ));
        }
    }

    lines.extend([
        "".to_string(),
        "二十一、自我访谈与深度咨询准备清单".to_string(),
        "• 职业复盘：过去一年哪三项任务让你完全忘记时间？它们分别调用了哪项主导能力、满足了什么价值、在什么环境下发生？".to_string(),
        "• 学习复盘：你卡壳放弃的技能，真正缺的是底层结构、即时反馈、同行陪伴，还是选错了违背天性的练习方式？".to_string(),
        "• 关系复盘：你最常被亲近之人误解的瞬间是什么？你有哪些重要需求其实一直藏在心里等对方猜？".to_string(),
        "• 压力复盘：过去三次濒临崩盘前 72 小时，你的睡眠、注意力和语气分别亮起过哪些最早的预警灯？".to_string(),
        "咨询前准备：带上两个高能代表作案例、两个反复卡壳的真实场景与一份典型工作周记录，让性格报告成为精准提问的地图。".to_string(),
        "".to_string(),
        "二十二、方法论、计分与科学使用边界".to_string(),
        "计分说明：四维基于七点双极语义量表（-3 至 +3）累计两端权重换算相对比例；20 项子维度映射每维 5 组行为题项并自动检出反偏好特征；荣格八维结合实测维度与子维度分布测算活跃度；-A/-T 反映跨场景作答一致度而非临床特质诊断。".to_string(),
        "使用边界：本报告仅用于个人自我觉察、职业方向探索、学习方法优化与人际沟通改进，不构成临床心理诊断、精神医学评估、招聘淘汰硬标准、法律或财务建议。".to_string(),
    ]);

    lines
}

pub fn cached_export_in_dir(
    reports_dir: &Path,
    report_id: &str,
    result: &ResultModel,
    format: &str,
) -> Option<Vec<u8>> {
    if !matches!(format, "docx" | "pdf") {
        return None;
    }
    let lines = report_lines(result);
    let digest = content_digest(&lines);
    let cache_path = reports_dir.join(format!("{report_id}.{digest:016x}.{format}"));
    if let Ok(bytes) = fs::read(&cache_path) {
        if !bytes.is_empty() {
            return Some(bytes);
        }
    }
    let bytes = if format == "docx" {
        build_docx(&lines)
    } else {
        build_pdf(&lines)
    };
    if bytes.is_empty() {
        return None;
    }
    let _ = fs::create_dir_all(reports_dir);
    let _ = fs::write(&cache_path, &bytes);
    Some(bytes)
}

pub fn build_docx(lines: &[String]) -> Vec<u8> {
    let body = lines
        .iter()
        .enumerate()
        .map(|(index, line)| docx_paragraph(index, line))
        .collect::<Vec<_>>()
        .join("");
    let document = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><w:body>{}<w:sectPr><w:footerReference w:type="default" r:id="rId3"/><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1080" w:right="1080" w:bottom="1080" w:left="1080" w:header="600" w:footer="600"/><w:cols w:space="720"/></w:sectPr></w:body></w:document>"#,
        body
    );
    let styles = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:docDefaults>
    <w:rPrDefault><w:rPr><w:rFonts w:ascii="Noto Sans SC" w:hAnsi="Noto Sans SC" w:eastAsia="Noto Sans SC" w:cs="Noto Sans SC" w:hint="eastAsia"/><w:lang w:val="zh-CN" w:eastAsia="zh-CN"/></w:rPr></w:rPrDefault>
    <w:pPrDefault><w:pPr><w:spacing w:after="90" w:line="295" w:lineRule="auto"/></w:pPr></w:pPrDefault>
  </w:docDefaults>
  <w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:qFormat/><w:pPr><w:widowControl/><w:spacing w:after="90" w:line="295" w:lineRule="auto"/></w:pPr><w:rPr><w:color w:val="1F2633"/><w:sz w:val="20"/><w:szCs w:val="20"/></w:rPr></w:style>
  <w:style w:type="paragraph" w:styleId="ReportTitle"><w:name w:val="Report Title"/><w:basedOn w:val="Normal"/><w:next w:val="ReportMeta"/><w:qFormat/><w:pPr><w:jc w:val="center"/><w:spacing w:before="2400" w:after="320"/></w:pPr><w:rPr><w:b/><w:color w:val="1F6F66"/><w:sz w:val="52"/><w:szCs w:val="52"/></w:rPr></w:style>
  <w:style w:type="paragraph" w:styleId="ReportMeta"><w:name w:val="Report Meta"/><w:basedOn w:val="Normal"/><w:pPr><w:jc w:val="center"/><w:spacing w:after="100"/></w:pPr><w:rPr><w:b/><w:color w:val="6D59A8"/><w:sz w:val="23"/><w:szCs w:val="23"/></w:rPr></w:style>
  <w:style w:type="paragraph" w:styleId="ReportHeading1"><w:name w:val="Report Heading 1"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr><w:keepNext/><w:pageBreakBefore/><w:spacing w:after="200"/><w:pBdr><w:left w:val="single" w:sz="18" w:space="10" w:color="2F8F83"/></w:pBdr><w:ind w:left="180"/><w:shd w:fill="F2F7F5"/></w:pPr><w:rPr><w:b/><w:color w:val="1F6F66"/><w:sz w:val="28"/><w:szCs w:val="28"/></w:rPr></w:style>
  <w:style w:type="paragraph" w:styleId="ReportHeading2"><w:name w:val="Report Heading 2"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr><w:keepNext/><w:spacing w:before="160" w:after="80"/></w:pPr><w:rPr><w:b/><w:color w:val="6D59A8"/><w:sz w:val="23"/><w:szCs w:val="23"/></w:rPr></w:style>
  <w:style w:type="paragraph" w:styleId="ReportBullet"><w:name w:val="Report Bullet"/><w:basedOn w:val="Normal"/><w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="1"/></w:numPr><w:ind w:left="480" w:hanging="280"/><w:spacing w:after="75" w:line="285" w:lineRule="auto"/></w:pPr></w:style>
  <w:style w:type="paragraph" w:styleId="ReportNote"><w:name w:val="Report Note"/><w:basedOn w:val="Normal"/><w:pPr><w:ind w:left="180" w:right="180"/><w:spacing w:before="80" w:after="110"/><w:shd w:fill="F6F0DD"/><w:pBdr><w:left w:val="single" w:sz="12" w:space="8" w:color="D6A84B"/></w:pBdr></w:pPr><w:rPr><w:color w:val="4D4434"/></w:rPr></w:style>
</w:styles>"#;
    let document_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/fontTable" Target="fontTable.xml"/><Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/footer" Target="footer1.xml"/><Relationship Id="rId4" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/numbering" Target="numbering.xml"/></Relationships>"#;
    let font_table = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:fonts xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><w:font w:name="Noto Sans SC"><w:altName w:val="思源黑体"/><w:family w:val="swiss"/><w:charset w:val="86"/><w:embedRegular r:id="rId1" w:fontKey="{A1B2C3D4-E5F6-47A8-90AB-CDEF12345678}"/></w:font></w:fonts>"#;
    let font_table_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/font" Target="fonts/NotoSansSC-MBTI.odttf"/></Relationships>"#;
    let footer = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:ftr xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:p><w:pPr><w:pBdr><w:top w:val="single" w:sz="6" w:space="6" w:color="C8DDD8"/></w:pBdr><w:tabs><w:tab w:val="right" w:pos="10186"/></w:tabs></w:pPr><w:r><w:rPr><w:color w:val="71807C"/><w:sz w:val="17"/></w:rPr><w:t>MBTI · 深度专业人格报告</w:t></w:r><w:r><w:tab/></w:r><w:r><w:rPr><w:color w:val="71807C"/><w:sz w:val="17"/></w:rPr><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> PAGE </w:instrText></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:p></w:ftr>"#;
    let numbering = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:numbering xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:abstractNum w:abstractNumId="1"><w:multiLevelType w:val="singleLevel"/><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="bullet"/><w:lvlText w:val="•"/><w:lvlJc w:val="left"/><w:pPr><w:tabs><w:tab w:val="num" w:pos="480"/></w:tabs><w:ind w:left="480" w:hanging="280"/></w:pPr><w:rPr><w:rFonts w:ascii="Noto Sans SC" w:hAnsi="Noto Sans SC" w:eastAsia="Noto Sans SC"/></w:rPr></w:lvl></w:abstractNum><w:num w:numId="1"><w:abstractNumId w:val="1"/></w:num></w:numbering>"#;
    let files = vec![
        (
            "[Content_Types].xml",
            r#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Default Extension="odttf" ContentType="application/vnd.openxmlformats-officedocument.obfuscatedFont"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/><Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/><Override PartName="/word/fontTable.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.fontTable+xml"/><Override PartName="/word/footer1.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.footer+xml"/><Override PartName="/word/numbering.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml"/></Types>"#.as_bytes().to_vec(),
        ),
        (
            "_rels/.rels",
            r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#.as_bytes().to_vec(),
        ),
        ("word/_rels/document.xml.rels", document_rels.as_bytes().to_vec()),
        ("word/_rels/fontTable.xml.rels", font_table_rels.as_bytes().to_vec()),
        ("word/styles.xml", styles.as_bytes().to_vec()),
        ("word/fontTable.xml", font_table.as_bytes().to_vec()),
        (
            "word/fonts/NotoSansSC-MBTI.odttf",
            obfuscate_docx_font(BUNDLED_FONT_BYTES),
        ),
        ("word/footer1.xml", footer.as_bytes().to_vec()),
        ("word/numbering.xml", numbering.as_bytes().to_vec()),
        ("word/document.xml", document.into_bytes()),
    ];
    zip_store(files)
}

fn docx_paragraph(index: usize, line: &str) -> String {
    if line.is_empty() {
        return r#"<w:p><w:pPr><w:spacing w:after="100"/></w:pPr></w:p>"#.to_string();
    }

    let is_title = index == 0;
    let is_subtitle = index > 0 && index < 4;
    let is_heading = is_report_heading(line);
    let is_subheading = line.starts_with('【') && line.ends_with('】');
    let is_bullet = line.starts_with("• ");
    let is_note = [
        "重要提醒：",
        "阅读建议：",
        "计分说明：",
        "使用边界：",
        "咨询前准备：",
    ]
    .iter()
    .any(|prefix| line.starts_with(prefix));

    let style = if is_title {
        "ReportTitle"
    } else if is_subtitle {
        "ReportMeta"
    } else if is_heading {
        "ReportHeading1"
    } else if is_subheading {
        "ReportHeading2"
    } else if is_bullet {
        "ReportBullet"
    } else if is_note {
        "ReportNote"
    } else {
        "Normal"
    };
    let text = escape_xml(line.strip_prefix("• ").unwrap_or(line));
    let paragraph_layout = if style == "Normal" {
        r#"<w:widowControl/><w:ind w:firstLine="400"/>"#
    } else {
        ""
    };
    format!(
        r#"<w:p><w:pPr><w:pStyle w:val="{style}"/>{paragraph_layout}</w:pPr><w:r><w:rPr><w:rFonts w:ascii="Noto Sans SC" w:hAnsi="Noto Sans SC" w:eastAsia="Noto Sans SC" w:cs="Noto Sans SC" w:hint="eastAsia"/><w:lang w:val="zh-CN" w:eastAsia="zh-CN"/></w:rPr><w:t xml:space="preserve">{text}</w:t></w:r></w:p>"#
    )
}

fn obfuscate_docx_font(font: &[u8]) -> Vec<u8> {
    let key = [
        0xD4, 0xC3, 0xB2, 0xA1, 0xF6, 0xE5, 0xA8, 0x47, 0x90, 0xAB, 0xCD, 0xEF, 0x12, 0x34, 0x56,
        0x78,
    ];
    let mut bytes = font.to_vec();
    for (index, byte) in bytes.iter_mut().take(32).enumerate() {
        *byte ^= key[index % key.len()];
    }
    bytes
}

fn is_report_heading(line: &str) -> bool {
    [
        "一、",
        "二、",
        "三、",
        "四、",
        "五、",
        "六、",
        "七、",
        "八、",
        "九、",
        "十、",
        "十一、",
        "十二、",
        "十三、",
        "十四、",
        "十五、",
        "十六、",
        "十七、",
        "十八、",
        "十九、",
        "二十、",
        "二十一、",
        "二十二、",
    ]
    .iter()
    .any(|prefix| line.starts_with(prefix))
}

fn zip_store(files: Vec<(&str, Vec<u8>)>) -> Vec<u8> {
    let count = files.len() as u16;
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data) in files {
        let offset = out.len() as u32;
        let crc = crc32(&data);
        let name_bytes = name.as_bytes();
        out.extend(&0x04034b50u32.to_le_bytes());
        out.extend(&20u16.to_le_bytes());
        out.extend(&0u16.to_le_bytes());
        out.extend(&0u16.to_le_bytes());
        out.extend(&0u16.to_le_bytes());
        out.extend(&0u16.to_le_bytes());
        out.extend(&crc.to_le_bytes());
        out.extend(&(data.len() as u32).to_le_bytes());
        out.extend(&(data.len() as u32).to_le_bytes());
        out.extend(&(name_bytes.len() as u16).to_le_bytes());
        out.extend(&0u16.to_le_bytes());
        out.extend(name_bytes);
        out.extend(&data);

        central.extend(&0x02014b50u32.to_le_bytes());
        central.extend(&20u16.to_le_bytes());
        central.extend(&20u16.to_le_bytes());
        central.extend(&0u16.to_le_bytes());
        central.extend(&0u16.to_le_bytes());
        central.extend(&0u16.to_le_bytes());
        central.extend(&0u16.to_le_bytes());
        central.extend(&crc.to_le_bytes());
        central.extend(&(data.len() as u32).to_le_bytes());
        central.extend(&(data.len() as u32).to_le_bytes());
        central.extend(&(name_bytes.len() as u16).to_le_bytes());
        central.extend(&0u16.to_le_bytes());
        central.extend(&0u16.to_le_bytes());
        central.extend(&0u16.to_le_bytes());
        central.extend(&0u16.to_le_bytes());
        central.extend(&0u32.to_le_bytes());
        central.extend(&offset.to_le_bytes());
        central.extend(name_bytes);
    }
    let central_offset = out.len() as u32;
    let central_len = central.len() as u32;
    out.extend(&central);
    out.extend(&0x06054b50u32.to_le_bytes());
    out.extend(&0u16.to_le_bytes());
    out.extend(&0u16.to_le_bytes());
    out.extend(&count.to_le_bytes());
    out.extend(&count.to_le_bytes());
    out.extend(&central_len.to_le_bytes());
    out.extend(&central_offset.to_le_bytes());
    out.extend(&0u16.to_le_bytes());
    out
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

pub fn build_pdf(lines: &[String]) -> Vec<u8> {
    let font = genpdf::fonts::FontData::new(BUNDLED_FONT_BYTES.to_vec(), None)
        .expect("load compact bundled Noto Sans SC font");
    let font_family = genpdf::fonts::FontFamily {
        regular: font.clone(),
        bold: font.clone(),
        italic: font.clone(),
        bold_italic: font,
    };
    let mut doc = genpdf::Document::new(font_family);
    doc.set_title("MBTI 深度专业人格报告");
    doc.set_minimal_conformance();
    let mut decorator = genpdf::SimplePageDecorator::new();
    decorator.set_margins(15);
    decorator.set_header(|page| {
        genpdf::elements::Paragraph::new(genpdf::style::StyledString::new(
            format!("MBTI  ·  深度专业人格报告  ·  {page:02}"),
            genpdf::style::Style::new()
                .with_font_size(8)
                .with_color(genpdf::style::Color::Rgb(114, 126, 132)),
        ))
        .aligned(genpdf::Alignment::Right)
    });
    doc.set_page_decorator(decorator);

    for (index, line) in lines.iter().enumerate() {
        if line.is_empty() {
            doc.push(genpdf::elements::Break::new(0.55));
            continue;
        }
        if index == 0 {
            doc.push(genpdf::elements::Break::new(6.5));
        }
        let is_heading = is_report_heading(line);
        let is_subheading = line.starts_with('【') && line.ends_with('】');
        let is_bullet = line.starts_with("• ");
        let is_note = [
            "重要提醒：",
            "阅读建议：",
            "计分说明：",
            "使用边界：",
            "咨询前准备：",
        ]
        .iter()
        .any(|prefix| line.starts_with(prefix));

        if is_heading {
            doc.push(genpdf::elements::PageBreak::new());
        }
        let style = if index == 0 {
            genpdf::style::Style::new()
                .bold()
                .with_font_size(26)
                .with_color(genpdf::style::Color::Rgb(31, 111, 102))
        } else if is_heading {
            genpdf::style::Style::new()
                .bold()
                .with_font_size(15)
                .with_color(genpdf::style::Color::Rgb(31, 111, 102))
        } else if is_subheading {
            genpdf::style::Style::new()
                .bold()
                .with_font_size(11)
                .with_color(genpdf::style::Color::Rgb(109, 89, 168))
        } else if index < 4 {
            genpdf::style::Style::new()
                .bold()
                .with_font_size(12)
                .with_color(genpdf::style::Color::Rgb(109, 89, 168))
        } else if is_note {
            genpdf::style::Style::new()
                .with_font_size(9)
                .with_line_spacing(1.22)
                .with_color(genpdf::style::Color::Rgb(91, 74, 42))
        } else {
            genpdf::style::Style::new()
                .with_font_size(9)
                .with_line_spacing(1.22)
                .with_color(genpdf::style::Color::Rgb(31, 38, 51))
        };
        if is_heading {
            doc.push(genpdf::elements::Break::new(0.35));
        }
        let alignment = if index < 4 {
            genpdf::Alignment::Center
        } else {
            genpdf::Alignment::Left
        };
        let text = line.strip_prefix("• ").unwrap_or(line);
        let mut paragraph = genpdf::elements::Paragraph::default();
        for fragment in pdf_safe_fragments(text, 44) {
            paragraph.push_styled(fragment, style);
        }
        paragraph.set_alignment(alignment);
        if is_bullet {
            doc.push(genpdf::elements::BulletPoint::new(paragraph).with_bullet("•"));
        } else {
            doc.push(paragraph);
        }
        doc.push(genpdf::elements::Break::new(if is_heading {
            0.7
        } else {
            0.28
        }));
    }

    let mut bytes = Vec::new();
    if doc.render(&mut bytes).is_err() {
        return Vec::new();
    }
    bytes
}

fn pdf_safe_fragments(input: &str, max_chars: usize) -> Vec<String> {
    if input.is_empty() || max_chars == 0 {
        return vec![input.to_string()];
    }
    let chars = input.chars().collect::<Vec<_>>();
    chars
        .chunks(max_chars)
        .map(|chunk| chunk.iter().collect::<String>())
        .collect()
}

pub fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((n >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

pub fn build_share_card_svg(result: &ResultModel) -> String {
    let profile = result.profile;
    let accent = role_accent_hex(&result.kind);
    let avatar_b64 = personality_avatar_asset(&result.kind)
        .map(base64_encode)
        .unwrap_or_default();

    let mut dim_bars = String::new();
    for (idx, dim) in result.dimensions.iter().enumerate() {
        let y = 1090 + idx * 96;
        let left_active = dim.winner == dim.left;
        let fill_w = (760.0 * (dim.percent as f32 / 100.0)).round() as u32;
        let fill_x = if left_active { 160 } else { 920 - fill_w };
        dim_bars.push_str(&format!(
            r##"<text x="160" y="{yt}" font-size="26" font-weight="700" fill="#1d2c2a">{left} · {title}</text>
<text x="920" y="{yt}" text-anchor="end" font-size="26" font-weight="700" fill="{accent}">{winner} {pct}%</text>
<rect x="160" y="{yb}" width="760" height="22" rx="11" fill="#e4edea"/>
<rect x="{fill_x}" y="{yb}" width="{fill_w}" height="22" rx="11" fill="{accent}"/>"##,
            yt = y,
            yb = y + 18,
            left = dim.left,
            title = escape_xml(dimension_title(dim.left, dim.right)),
            winner = dim.winner,
            pct = dim.percent,
            accent = accent,
            fill_x = fill_x,
            fill_w = fill_w
        ));
    }

    let mut stack_chips = String::new();
    for (idx, func) in profile.functions_conscious.iter().enumerate() {
        let x = 110 + idx * 222;
        let short = func.split_whitespace().next().unwrap_or(func);
        let role = ["主导", "辅助", "第三", "劣势"][idx];
        stack_chips.push_str(&format!(
            r##"<rect x="{x}" y="1518" width="204" height="86" rx="18" fill="#ffffff" stroke="#d5e2de" stroke-width="2"/>
<text x="{cx}" y="1554" text-anchor="middle" font-size="20" fill="#637673">{role}</text>
<text x="{cx}" y="1588" text-anchor="middle" font-size="28" font-weight="700" fill="#1f6f66">{short}</text>"##,
            x = x,
            cx = x + 102,
            role = role,
            short = escape_xml(short)
        ));
    }

    let tagline_clean = escape_xml(profile.tagline);
    let traits_line = escape_xml(&format!(
        "{} · {} · {}",
        profile.strengths[0].title, profile.strengths[1].title, profile.strengths[2].title
    ));

    format!(
        r##"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" width="1080" height="1920" viewBox="0 0 1080 1920" font-family="'Noto Sans SC','PingFang SC','Microsoft YaHei',sans-serif">
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#f3f8f6"/>
      <stop offset="55%" stop-color="#fafcfa"/>
      <stop offset="100%" stop-color="#eaf3f0"/>
    </linearGradient>
    <linearGradient id="heroBand" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#1f6f66"/>
      <stop offset="100%" stop-color="{accent}"/>
    </linearGradient>
    <clipPath id="avatarClip">
      <rect x="330" y="250" width="420" height="420" rx="68"/>
    </clipPath>
  </defs>

  <rect width="1080" height="1920" fill="url(#bg)"/>
  <circle cx="960" cy="180" r="240" fill="{accent}" opacity="0.08"/>
  <circle cx="120" cy="1760" r="280" fill="#2f8f83" opacity="0.08"/>

  <rect x="64" y="64" width="952" height="1792" rx="44" fill="#ffffff" stroke="#d9e5e1" stroke-width="3"/>
  <rect x="64" y="64" width="952" height="420" rx="44" fill="url(#heroBand)"/>
  <rect x="64" y="420" width="952" height="64" fill="url(#heroBand)"/>

  <text x="120" y="144" font-size="28" font-weight="700" letter-spacing="4" fill="#e6f4f1">MBTI · PERSONALITY CARD</text>
  <text x="960" y="144" text-anchor="end" font-size="24" fill="#e6f4f1">{answered} 题 · 清晰度 {conf}%</text>
  <text x="540" y="218" text-anchor="middle" font-size="34" font-weight="700" fill="#ffffff">{role} · {avatar_name}</text>

  <rect x="318" y="238" width="444" height="444" rx="76" fill="#ffffff" stroke="#e2ece9" stroke-width="4"/>
  <image x="330" y="250" width="420" height="420" href="data:image/webp;base64,{avatar_b64}" clip-path="url(#avatarClip)" preserveAspectRatio="xMidYMid slice"/>

  <text x="540" y="772" text-anchor="middle" font-size="102" font-weight="800" letter-spacing="8" fill="#172826">{type_stab}</text>
  <text x="540" y="838" text-anchor="middle" font-size="42" font-weight="700" fill="{accent}">{name}</text>

  <rect x="130" y="876" width="820" height="114" rx="22" fill="#f3f8f6"/>
  <text x="540" y="924" text-anchor="middle" font-size="26" font-weight="600" fill="#233735">{tagline}</text>
  <text x="540" y="968" text-anchor="middle" font-size="22" fill="#5b6f6c">{traits}</text>

  <text x="160" y="1044" font-size="24" font-weight="700" letter-spacing="2" fill="#637673">四维倾向结构</text>
  {dim_bars}

  <text x="110" y="1490" font-size="24" font-weight="700" letter-spacing="2" fill="#637673">荣格认知功能主栈</text>
  {stack_chips}

  <line x1="110" y1="1668" x2="970" y2="1668" stroke="#e2ece9" stroke-width="2"/>
  <text x="540" y="1726" text-anchor="middle" font-size="25" font-weight="600" fill="#1f6f66">跨场景稳态：{stability_label}</text>
  <text x="540" y="1776" text-anchor="middle" font-size="21" fill="#728582">本名片由本地离线 MBTI 专业评估引擎生成 · 用于自我理解与人际沟通参考</text>
</svg>"##,
        accent = accent,
        answered = result.answered_count,
        conf = result.confidence,
        role = escape_xml(profile.role),
        avatar_name = escape_xml(profile.avatar_name),
        avatar_b64 = avatar_b64,
        type_stab = escape_xml(&result.type_with_stability()),
        name = escape_xml(profile.name),
        tagline = tagline_clean,
        traits = traits_line,
        dim_bars = dim_bars,
        stack_chips = stack_chips,
        stability_label = escape_xml(result.stability_label()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_html_xml_and_js_dangerous_characters() {
        assert_eq!(
            escape_html("<script>&\"x\"</script>"),
            "&lt;script&gt;&amp;&quot;x&quot;&lt;/script&gt;"
        );
        assert_eq!(escape_xml("a'b<c>"), "a&apos;b&lt;c&gt;");
        let js = escape_js_string("</script>\n\"test\"");
        assert!(!js.contains("</script>"));
        assert!(js.contains("\\u003c/script\\u003e"));
    }

    #[test]
    fn content_digest_changes_when_report_lines_change() {
        let a = vec!["第一行".to_string(), "第二行".to_string()];
        let b = vec!["第一行".to_string(), "第二行修改".to_string()];
        assert_ne!(content_digest(&a), content_digest(&b));
    }

    #[test]
    fn build_pdf_handles_long_multibyte_chinese_lines_safely() {
        let long_cn = "荣格认知功能与二十项子维度行为剖面在高压情境下的动态平衡分析".repeat(12);
        let pdf = build_pdf(&["标题".to_string(), long_cn]);
        assert!(pdf.starts_with(b"%PDF-"));
        assert!(pdf.len() > 10_000);
    }
}
