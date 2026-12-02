use crate::account_store::{AccountSnapshot, StoredAssessment};
use crate::assessment::{
    score, submitted_scale_value, CognitiveScore, TestQuestion, QUESTION_COUNT_OPTIONS,
};
use crate::content::profile_for;
use crate::export::{escape_html, escape_js_string, escape_xml};

pub fn render_scale(question: &TestQuestion) -> String {
    let options = [
        (-3, "非常像 A", "dot-option strong left"),
        (-2, "比较像 A", "dot-option medium left"),
        (-1, "略偏向 A", "dot-option light left"),
        (0, "两者相近", "dot-option neutral"),
        (1, "略偏向 B", "dot-option light right"),
        (2, "比较像 B", "dot-option medium right"),
        (3, "非常像 B", "dot-option strong right"),
    ];
    let mut html = String::new();
    for (display_value, label, class_name) in options {
        let value = submitted_scale_value(question, display_value);
        html.push_str(&format!(
            r#"<label class="{class_name}" aria-label="{label}"><input type="radio" name="{}" value="{value}" required><span></span><small>{label}</small></label>"#,
            escape_html(&question.id)
        ));
    }
    html
}

pub fn avatar_url(kind: &str) -> String {
    format!(
        "/assets/personality-avatars/{}.webp",
        kind.to_ascii_lowercase()
    )
}

pub fn snapshot_profile_json(snapshot: Option<&AccountSnapshot>) -> String {
    let Some(snapshot) = snapshot else {
        return "{}".to_string();
    };
    let Some(best) = &snapshot.best else {
        return "{}".to_string();
    };
    let active_draft = snapshot
        .drafts
        .iter()
        .filter(|draft| {
            draft.question_count > best.question_count
                && QUESTION_COUNT_OPTIONS.contains(&draft.question_count)
        })
        .min_by_key(|draft| draft.question_count);
    let (draft_count, draft_step, draft_answered_count) = active_draft
        .map(|draft| (draft.question_count, draft.step, draft.answers.len()))
        .unwrap_or_default();
    let answers = best
        .answers
        .iter()
        .map(|(key, value)| format!("{}:{}", escape_js_string(key), value))
        .collect::<Vec<_>>()
        .join(",");
    let history = snapshot
        .assessments
        .iter()
        .map(|item| {
            format!(
                "{{reportPath:{},kind:{},name:{},confidence:{},completedCount:{},completedAt:{}}}",
                escape_js_string(&format!("/report/{}", item.report_id)),
                escape_js_string(&item.kind),
                escape_js_string(profile_for(&item.kind).name),
                item.confidence,
                item.question_count,
                item.completed_at.saturating_mul(1000),
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{accountId:{},accountName:{},kind:{},name:{},confidence:{},completedCount:{},draftCount:{},draftStep:{},draftAnsweredCount:{},answers:{{{}}},reportPath:{},history:[{}]}}",
        escape_js_string(&snapshot.active.id),
        escape_js_string(&snapshot.active.display_name),
        escape_js_string(&best.kind),
        escape_js_string(profile_for(&best.kind).name),
        best.confidence,
        best.question_count,
        draft_count,
        draft_step,
        draft_answered_count,
        answers,
        escape_js_string(&format!("/report/{}", best.report_id)),
        history,
    )
}

pub fn snapshot_draft_json(snapshot: Option<&AccountSnapshot>, question_count: usize) -> String {
    let Some(draft) = snapshot.and_then(|value| {
        value
            .drafts
            .iter()
            .find(|draft| draft.question_count == question_count)
    }) else {
        return "{}".to_string();
    };
    let answers = draft
        .answers
        .iter()
        .map(|(key, value)| format!("{}:{}", escape_js_string(key), value))
        .collect::<Vec<_>>()
        .join(",");
    format!("{{step:{},answers:{{{}}}}}", draft.step, answers)
}

pub fn render_cognitive_svg(scores: &[CognitiveScore]) -> String {
    let mut rows = String::new();
    for (idx, cog) in scores.iter().enumerate() {
        let y = 26 + idx * 36;
        let fill = if cog.is_conscious {
            "#2f8f83"
        } else {
            "#8e7ab5"
        };
        let bar_w = (cog.score as f32 / 100.0 * 350.0).round() as u32;
        rows.push_str(&format!(
            r##"<text x="8" y="{yt}" font-size="13" font-weight="700" fill="#1f2633">{code} · {role}</text>
<rect x="170" y="{yb}" width="350" height="14" rx="7" fill="#e8eeec"/>
<rect x="170" y="{yb}" width="{bar_w}" height="14" rx="7" fill="{fill}"/>
<text x="532" y="{yt}" font-size="13" font-weight="800" fill="{fill}">{score}</text>"##,
            yt = y + 12,
            yb = y,
            code = escape_xml(cog.code),
            role = escape_xml(cog.role_in_stack),
            bar_w = bar_w,
            fill = fill,
            score = cog.score
        ));
    }
    let height = 34 + scores.len() * 36;
    format!(
        r##"<div class="svg-chart-wrap"><svg viewBox="0 0 580 {height}" width="580" height="{height}" role="img" aria-label="荣格八维认知功能活跃度图">
<rect width="580" height="{height}" rx="12" fill="#fbfcfa" stroke="#d9e2df"/>
{rows}
</svg></div>"##
    )
}

pub fn render_history_trend_svg(assessments: &[StoredAssessment]) -> Option<String> {
    if assessments.len() < 2 {
        return None;
    }
    let mut chronological: Vec<&StoredAssessment> = assessments.iter().rev().take(8).collect();
    if chronological.len() < 2 {
        return None;
    }
    let scored: Vec<(usize, String, u8, [u8; 4])> = chronological
        .drain(..)
        .map(|a| {
            let res = score(&a.answers);
            let axis_pcts = [
                res.dimensions[0].percent,
                res.dimensions[1].percent,
                res.dimensions[2].percent,
                res.dimensions[3].percent,
            ];
            (a.question_count, a.kind.clone(), a.confidence, axis_pcts)
        })
        .collect();

    let count = scored.len();
    let x_step = if count > 1 {
        460.0 / (count - 1) as f32
    } else {
        0.0
    };
    let y_for = |val: u8| -> f32 { 175.0 - ((val.clamp(45, 100) as f32 - 45.0) / 55.0) * 135.0 };

    let mut conf_pts = Vec::new();
    let mut x_labels = String::new();
    let mut dots = String::new();
    for (idx, (q_count, kind, conf, _)) in scored.iter().enumerate() {
        let x = 60.0 + idx as f32 * x_step;
        let y = y_for(*conf);
        conf_pts.push(format!("{x:.1},{y:.1}"));
        dots.push_str(&format!(
            r##"<circle cx="{x:.1}" cy="{y:.1}" r="5" fill="#1f6f66"/>
<text x="{x:.1}" y="{:.1}" text-anchor="middle" font-size="11" font-weight="800" fill="#1f6f66">{conf}%</text>"##,
            y - 10.0
        ));
        x_labels.push_str(&format!(
            r##"<text x="{x:.1}" y="198" text-anchor="middle" font-size="11" font-weight="700" fill="#4f5f5c">{kind}({q_count}题)</text>"##
        ));
    }

    let axis_colors = ["#8e63b0", "#35a16b", "#3f87a6", "#d8a133"];
    let mut axis_lines = String::new();
    for axis_idx in 0..4 {
        let pts = scored
            .iter()
            .enumerate()
            .map(|(i, (_, _, _, pcts))| {
                format!(
                    "{:.1},{:.1}",
                    60.0 + i as f32 * x_step,
                    y_for(pcts[axis_idx])
                )
            })
            .collect::<Vec<_>>()
            .join(" ");
        axis_lines.push_str(&format!(
            r##"<polyline fill="none" stroke="{}" stroke-width="1.8" stroke-dasharray="4,3" opacity="0.72" points="{pts}"/>"##,
            axis_colors[axis_idx]
        ));
    }

    Some(format!(
        r##"<div class="svg-chart-wrap"><svg viewBox="0 0 580 218" width="580" height="218" role="img" aria-label="历次测评四维与清晰度演变趋势">
<rect width="580" height="218" rx="14" fill="#fbfcfa" stroke="#d9e2df"/>
<text x="18" y="24" font-size="12" font-weight="800" fill="#1f6f66">清晰度与四维倾向演变趋势（按时间顺序）</text>
<line x1="50" y1="175" x2="535" y2="175" stroke="#d9e2df"/>
<line x1="50" y1="108" x2="535" y2="108" stroke="#eef2f0" stroke-dasharray="3,3"/>
<text x="14" y="178" font-size="10" fill="#7c8784">45%</text>
<text x="14" y="111" font-size="10" fill="#7c8784">72%</text>
<text x="14" y="45" font-size="10" fill="#7c8784">100%</text>
{axis_lines}
<polyline fill="none" stroke="#1f6f66" stroke-width="3" points="{}"/>
{dots}
{x_labels}
</svg></div>"##,
        conf_pts.join(" ")
    ))
}
