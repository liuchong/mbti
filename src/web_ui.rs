pub use crate::web_css::CSS;

use crate::account_store::{AccountSnapshot, EntitlementTransaction, TeamMember};
use crate::assessment::{
    continuous_questions, dimension_interpretation, dimension_title, normalize_question_count,
    preference_clarity_copy, score, staged_questions_for_count, ResultModel, StagedQuestion,
    CONTINUOUS_BASE_COUNT, CONTINUOUS_BATCH_SIZE, FACET_METAS,
};
use crate::content::{
    all_careers, analyze_pair, analyze_team, career_fit_for_type, career_profile_for,
    category_label, checkin_feeling_label, compare_types, energy_level_label, filter_careers,
    format_cn_date, growth_stage_lock_reason, growth_task_lock_reason, growth_tasks_for,
    plan_day_number, profile_for, ranked_compatibility_groups, recommended_careers_for,
    relation_role_label, role_class, topic_content, topic_label, valid_kind, CareerEntry,
    TopicDomain, CAREER_CATEGORIES, CONFUSING_PRESETS, GROWTH_STAGE_GROUPS,
    MIN_CHECKIN_PROOF_CHARS, PERSONALITY_KINDS,
};
use crate::entitlement::{
    commercial_plans, format_unix_date, mask_receipt_ref, plan_label, provider_label,
    CommercialConfig, EntitlementSnapshot, FeatureGate, PlanTier, DAYS_PASS_30D, DAYS_PASS_365D,
    FREE_ACCOUNT_LIMIT, FREE_CIRCLE_LIMIT, SKU_PASS_30D, SKU_PASS_365D,
};
use crate::export::escape_html;
use crate::ui_charts::{
    avatar_url, render_cognitive_svg, render_history_trend_svg, render_scale, snapshot_draft_json,
    snapshot_profile_json,
};
use std::collections::{HashMap, HashSet};

fn shell_start(title: &str, entitlement: Option<&EntitlementSnapshot>) -> String {
    let tier_badge = entitlement
        .map(|e| {
            let label = if e.tier == PlanTier::Pro {
                if e.remaining_days > 0 {
                    format!("Pro 剩 {} 天", e.remaining_days)
                } else {
                    "Pro 有效".to_string()
                }
            } else {
                "升级 Pro".to_string()
            };
            format!(
                r#"<a href="/pro" class="tier-pill {}">{label}</a>"#,
                if e.tier == PlanTier::Pro {
                    "tier-pro"
                } else {
                    "tier-free"
                }
            )
        })
        .unwrap_or_default();
    let account_entry = entitlement
        .map(|e| {
            if e.cloud_linked {
                let display = if e.phone_masked.is_empty() {
                    "已登录账号"
                } else {
                    e.phone_masked.as_str()
                };
                format!(
                    r#"<a href="/accounts" class="topbar-account-link"><span>{}</span></a>"#,
                    escape_html(display)
                )
            } else {
                r#"<a href="/auth" class="topbar-account-link">登录 / 注册</a>"#.to_string()
            }
        })
        .unwrap_or_else(|| {
            r#"<a href="/auth" class="topbar-account-link">登录 / 注册</a>"#.to_string()
        });
    format!(
        r##"<!doctype html><html lang="zh-CN"><head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
<meta name="description" content="MBTI 专业人格测评与认知科学分析平台：支持 40–200+ 题递进校准、荣格八维、84+ 细分职业库、256 组双向关系沟通与跨端云同步。">
<meta name="theme-color" content="#1d7a6f">
<meta property="og:type" content="website">
<meta property="og:title" content="{title_esc}">
<meta property="og:description" content="科学人格探索、职业适配、双向关系翻译与跨端云同步。">
<link rel="manifest" href="/manifest.webmanifest">
<link rel="icon" href="/assets/mbti-icon.svg" type="image/svg+xml">
<title>{title_esc}</title><link rel="stylesheet" href="/assets/app.css"></head><body>
<header class="topbar">
  <div class="topbar-inner">
    <a href="/" class="brand"><img src="/assets/mbti-icon.svg" alt=""><b>MBTI 测评</b><span class="brand-sub">科学人格与关系</span></a>
    <nav class="topbar-nav" aria-label="主导航">
      <a href="/types">人格图鉴</a>
      <a href="/careers">职业库</a>
      <a href="/compatibility">关系与团队</a>
      <a href="/services">工具与成长</a>
      <a href="/accounts">档案与同步</a>
    </nav>
    <div class="topbar-right">
      {tier_badge}
      {account_entry}
      <a class="topbar-cta" href="/#length">开始测评</a>
    </div>
  </div>
</header>
<nav class="web-tablet-rail" aria-label="平板快捷导航">
  <a href="/"><i>⌂</i><span>首页</span></a>
  <a href="/types"><i>◇</i><span>图鉴</span></a>
  <a href="/compatibility"><i>♡</i><span>关系</span></a>
  <a href="/services"><i>↗</i><span>成长</span></a>
  <a href="/accounts"><i>☺</i><span>账号</span></a>
</nav>"##,
        title_esc = escape_html(title)
    )
}

fn shell_end() -> &'static str {
    r#"<footer class="site-footer">
  <div class="site-footer-inner">
    <div class="site-footer-grid">
      <div class="site-footer-brand">
        <a href="/" class="brand"><img src="/assets/mbti-icon.svg" alt=""><b>MBTI 测评</b></a>
        <p>面向个人自我探索、职业选择与人际沟通的科学人格分析平台。支持手机号账号跨端云同步与离线优先数据主权。</p>
      </div>
      <div class="site-footer-col">
        <h4>测评与图鉴</h4>
        <nav>
          <a href="/test?questions=40">40 题探索测评</a>
          <a href="/types">16 型人格图鉴</a>
          <a href="/careers">84+ 细分职业库</a>
          <a href="/theory">荣格八维理论</a>
        </nav>
      </div>
      <div class="site-footer-col">
        <h4>关系与成长</h4>
        <nav>
          <a href="/compatibility">256 组关系配对</a>
          <a href="/compare">12 组易混对比</a>
          <a href="/circle">亲友关系簿</a>
          <a href="/team">团队动力学分析</a>
          <a href="/journal">30/90 天成长日记</a>
        </nav>
      </div>
      <div class="site-footer-col">
        <h4>账号与合规</h4>
        <nav>
          <a href="/auth">登录 / 注册</a>
          <a href="/accounts">云同步与多档案</a>
          <a href="/pro">Pro 使用权（¥9.9 起）</a>
          <a href="/privacy">隐私与数据边界</a>
          <a href="/terms">服务与退款条款</a>
        </nav>
      </div>
    </div>
    <div class="site-footer-bottom">
      <span>MBTI 专业探索平台 · 数据离线优先与跨端云同步 · 仅供个人探索与沟通参考</span>
      <span><a href="/privacy">隐私政策</a> · <a href="/terms">服务条款</a> · <a href="/sitemap.xml">站点地图</a></span>
    </div>
  </div>
</footer>
<nav class="web-mobile-tabbar" aria-label="手机端导航">
  <a href="/"><i>⌂</i><span>首页</span></a>
  <a href="/types"><i>◇</i><span>人格</span></a>
  <a href="/compatibility"><i>♡</i><span>关系</span></a>
  <a href="/pro"><i>★</i><span>Pro</span></a>
  <a href="/accounts"><i>☺</i><span>账号</span></a>
</nav>
<script>(()=>{document.querySelectorAll('textarea[name="proof_note"]').forEach(ta=>{const min=Number(ta.getAttribute('minlength')||8);const hint=document.createElement('small');hint.className='proof-counter';const sync=()=>{const len=ta.value.trim().length;if(len>=min){hint.textContent=`✓ 已输入 ${len} 字（已满足至少 ${min} 字）`;hint.classList.add('ok');}else{hint.textContent=`已输入 ${len} 字，还差 ${min-len} 字（至少 ${min} 字）`;hint.classList.remove('ok');}};ta.after(hint);ta.addEventListener('input',sync);sync();});if('serviceWorker' in navigator){navigator.serviceWorker.register('/sw.js').catch(()=>{});}})();</script></body></html>"#
}

fn encode_query_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*byte as char);
            }
            _ => {
                out.push('%');
                out.push_str(&format!("{byte:02X}"));
            }
        }
    }
    out
}

fn pro_lock_card(gate: FeatureGate, entitlement: &EntitlementSnapshot, next_path: &str) -> String {
    let encoded_next = encode_query_component(next_path);
    let preview_btn = if entitlement.preview_switch_enabled {
        format!(
            r#"<form method="post" action="/pro/mode" style="margin:0">
      <input type="hidden" name="tier" value="pro">
      <input type="hidden" name="next" value="{}">
      <button type="submit">切换为 Pro 预览视角</button>
    </form>"#,
            escape_html(next_path)
        )
    } else {
        String::new()
    };
    format!(
        r#"<div class="pro-lock-box">
  <div>
    <span class="tier-pill tier-free">Pro 专业版解锁</span>
    <h3>{}</h3>
    <p>{}</p>
  </div>
  <div class="hero-actions">
    <a class="primary" href="/pro?next={encoded_next}&amp;gate={}">升级 Pro 解锁 →</a>
    {preview_btn}
  </div>
</div>"#,
        escape_html(gate.title()),
        escape_html(gate.summary()),
        gate.code()
    )
}

fn render_length_options(selected: usize, is_pro: bool) -> String {
    let options = [
        (40, "核心探索", "约 6 分钟", "基础四维与核心画像", false),
        (80, "稳定复核", "约 12 分钟", "跨场景验证与 20 子维度", true),
        (120, "深度辨析", "约 18 分钟", "边界辨析与八维校准", true),
        (
            200,
            "完整校准",
            "约 30 分钟",
            "压力反向题与无限持续入口",
            true,
        ),
    ];
    let mut html = String::from(r#"<div class="length-options">"#);
    for (count, title, duration, detail, needs_pro) in options {
        let active = if count == selected { " active" } else { "" };
        let badge = if needs_pro && !is_pro {
            "Pro"
        } else if count == 80 {
            "推荐"
        } else {
            "开放"
        };
        html.push_str(&format!(
            r#"<a class="length-option{active}" href="/test?questions={count}"><i>{badge}</i><span>{count}</span><strong>{title}</strong><b>{duration}</b><small>{detail}</small></a>"#
        ));
    }
    html.push_str("</div>");
    html
}

pub fn render_home_page(
    snapshot: Option<&AccountSnapshot>,
    entitlement: &EntitlementSnapshot,
) -> String {
    let is_pro = entitlement.tier == PlanTier::Pro;
    let mut html = shell_start(
        "MBTI | 专业人格探索、职业规划与关系动力学平台",
        Some(entitlement),
    );
    html.push_str(r#"<main class="home-main">"#);

    if let Some(best) = snapshot.and_then(|s| s.best.as_ref()) {
        let snap = snapshot.unwrap();
        let profile = profile_for(&best.kind);
        let result = score(&best.answers);
        let active_draft = snap
            .drafts
            .iter()
            .filter(|d| d.question_count > best.question_count)
            .min_by_key(|d| d.question_count);

        html.push_str(&format!(
            r#"<section class="member-home">
  <div class="member-identity">
    <a class="member-avatar-link" href="/report/{report_id}"><img src="{avatar}" alt="{kind} {avatar_name}"></a>
    <div>
      <p class="eyebrow">当前档案：{account} · 仅保存在你的设备本地</p>
      <h1>{type_stab} · {name}</h1>
      <p>{tagline}</p>
      <div class="member-actions">
        <a class="primary" href="/report/{report_id}">打开完整深度报告 →</a>
        <a href="/type/{kind}">进入 {kind} 百科</a>
        <a href="/careers?kind={kind}">适配职业库</a>
        <a href="/journal?kind={kind}">30/90 天打卡</a>
        <a href="/history">测评记录（{hist_count}）</a>
      </div>
    </div>
    <aside>
      <span>倾向清晰度</span>
      <b>{conf}%</b>
      <span>跨场景一致 {stab}%</span>
      <strong>{q_count} 题</strong>
      <small>{role}</small>
    </aside>
  </div>
  <div class="tool-shortcuts">
    <a href="/careers?kind={kind}"><small>职业库 · 84+</small><b>细分职业探索库</b><span>含避坑岗位、简历 STAR 面试与个人适配解读</span></a>
    <a href="/circle"><small>关系簿</small><b>亲友/同事关系簿</b><span>已保存 {circle_count} 位联系人 · 一键查看双向沟通</span></a>
    <a href="/team"><small>团队 · 2–8 人</small><b>团队动力学分析</b><span>已存 {team_count} 个工作区 · 定位认知盲区与分工</span></a>
    <a href="/compare"><small>双型辨析</small><b>双型对比与辨析</b><span>12 组高频易混类型情景对照自检</span></a>
  </div>
  <div class="member-upgrade">
    <div class="section-head">
      <p class="eyebrow">四层递进测评</p>
      <h2>{upgrade_heading}</h2>
      <p>升级更长题量会自动复用当前档案已答题目，只需补充新增维度与校准题。</p>
    </div>
    <div>"#,
            report_id = escape_html(&best.report_id),
            avatar = avatar_url(&best.kind),
            kind = escape_html(&best.kind),
            avatar_name = escape_html(profile.avatar_name),
            account = escape_html(&snap.active.display_name),
            type_stab = escape_html(&result.type_with_stability()),
            name = escape_html(profile.name),
            tagline = escape_html(profile.tagline),
            hist_count = snap.assessments.len(),
            conf = best.confidence,
            stab = result.stability_score,
            q_count = best.question_count,
            role = escape_html(profile.role),
            circle_count = snap.circle_contacts.len(),
            team_count = snap.teams.len(),
            upgrade_heading = if best.question_count >= CONTINUOUS_BASE_COUNT {
                "完整基线已建成 · 持续探索开放"
            } else if active_draft.is_some() {
                "继续未完成的升级测评"
            } else {
                "无损升级更高精度测评"
            }
        ));

        html.push_str(r#"<div class="member-depths">"#);
        for (count, label) in [
            (40, "核心探索"),
            (80, "稳定复核"),
            (120, "深度辨析"),
            (200, "完整校准"),
        ] {
            if count <= best.question_count {
                html.push_str(&format!(
                    r#"<a class="done" href="/report/{}"><b>{count}</b><span>{label}<small>{}</small></span><i>✓ 已完成</i></a>"#,
                    escape_html(&best.report_id),
                    if count == best.question_count { "当前基线" } else { "已被更深结果覆盖" }
                ));
            } else {
                let draft_ans = snap
                    .drafts
                    .iter()
                    .find(|d| d.question_count == count)
                    .map(|d| d.answers.len())
                    .unwrap_or(0);
                let remain = count.saturating_sub(best.question_count.max(draft_ans));
                let tag = if !is_pro {
                    "Pro 解锁"
                } else if draft_ans > 0 {
                    "继续 →"
                } else {
                    "升级 →"
                };
                html.push_str(&format!(
                    r#"<a class="next" href="/test?questions={count}&upgrade=1"><b>{count}</b><span>{label}<small>只需补充 {remain} 道新题</small></span><i>{tag}</i></a>"#
                ));
            }
        }
        html.push_str("</div>");

        if best.question_count >= CONTINUOUS_BASE_COUNT {
            html.push_str(&format!(
                r#"<a class="member-continuous" style="margin-top:12px" href="/test?continuous=1"><span>∞</span><div><h3>持续情境探索（每轮 20 题）</h3><b>已累计 {} 道不重复题目 · 完成新情境批次立即精修 20 子维度与八维剖面</b><small>10 万+ 无限不重复题库就绪</small></div><i>继续探索 →</i></a>"#,
                best.question_count
            ));
        }
        html.push_str("</div></div></section>");
    } else {
        html.push_str(r#"<section class="hero compact-hero">
  <div class="hero-copy">
    <p class="eyebrow">全栈深度人格探索与个人发展工具</p>
    <h1>更深地认识自己，更从容地职业决策与相处。</h1>
    <p>四层递进 200 题 + 无限持续题库、20 项 Step-II 风格行为子维度、荣格八维与阴影/Loop/Grip 动力学、84 个细分职业探索库、96 个逐型定制深度专栏与 256 组全深度关系交流指南——全部记录仅保存在你的设备本地。</p>
    <div class="hero-actions">
      <a class="primary" href="/test?questions=40">立即免费开始 40 题测评</a>
      <a href="/types">浏览 16 型百科</a>
      <a href="/careers">探索 84+ 细分职业</a>
      <a href="/compatibility">256 组关系指南</a>
    </div>
  </div>
  <aside class="hero-panel methodology-panel">
    <span>全维解析</span>
    <strong>16 × 16</strong>
    <p>不仅给你四个字母，更拆解你的 20 项子维度反偏好亮点、八维认知栈、避坑岗位、双向沟通剧本与团队盲区。</p>
    <div class="chip-grid">
      <b>20 项行为子维度</b>
      <b>荣格八维 + 阴影</b>
      <b>84+ 细分职业库</b>
      <b>256 组深度关系</b>
    </div>
  </aside>
</section>"#);
    }

    html.push_str(
        r#"<section id="length" class="focused-picker">
  <div class="compact-head">
    <p class="eyebrow">测评深度</p>
    <h2>选择适合当下的测评深度</h2>
    <p>自动保存答题进度与历次记录，从 40 题起随时可无损复用答案升级至 80 / 120 / 200 题。</p>
  </div>"#,
    );
    html.push_str(&render_length_options(80, is_pro));
    html.push_str(r#"<div class="stage-explainer">
    <article><span>01</span><div><b>40 题 · 核心探索</b><p>四维各 10 题，覆盖全部 20 项子维度，快速锚定自然偏好基线。</p></div></article>
    <article><span>02</span><div><b>80 题 · 稳定复核</b><p>引入学习、工作、关系、独处多场景交叉检验与跨场景稳态 -A/-T。</p></div></article>
    <article><span>03</span><div><b>120 题 · 深度辨析</b><p>增加高难相近行为对照，精准定位 50%-58% 边界维度与相似候选型。</p></div></article>
    <article><span>04</span><div><b>200+ 题 · 完整校准</b><p>叠加压力反向校准题并解锁 10 万+ 无限持续探索，长期动态更新画像。</p></div></article>
  </div>
</section>
<section class="tool-shortcuts">
  <a href="/careers"><small>84+ 精选岗位</small><b>细分职业探索库</b><span>10 大行业检索、双通道晋升、避坑预警与面试战略</span></a>
  <a href="/compare"><small>12 组易混对照</small><b>双型对比与易混辨析</b><span>INTP vs INTJ、INFP vs INFJ 等 5 题情景自检</span></a>
  <a href="/circle"><small>亲友关系簿</small><b>亲友/同事关系簿</b><span>保存身边人 MBTI，速查协调度与一句话沟通重点</span></a>
  <a href="/team"><small>2–8 人团队</small><b>团队动力学分析仪</b><span>四维/阵营/八维盲区热力评估与分工会议指南</span></a>
</section>
</main>"#);
    html.push_str(shell_end());
    html
}

pub fn render_test_page(question_count: usize, snapshot: Option<&AccountSnapshot>) -> String {
    let count = normalize_question_count(Some(question_count));
    let questions = staged_questions_for_count(count);
    render_test_session(count, questions, snapshot, false)
}

pub fn render_continuous_test_page(snapshot: Option<&AccountSnapshot>) -> Option<String> {
    let best = snapshot?.best.as_ref()?;
    if best.question_count < CONTINUOUS_BASE_COUNT {
        return None;
    }
    let start = best.question_count;
    Some(render_test_session(
        start + CONTINUOUS_BATCH_SIZE,
        continuous_questions(start),
        snapshot,
        true,
    ))
}

fn render_test_session(
    question_count: usize,
    questions: Vec<StagedQuestion>,
    snapshot: Option<&AccountSnapshot>,
    continuous: bool,
) -> String {
    let form_action = if continuous {
        "/report?continuous=1"
    } else {
        "/report"
    };
    let hidden_mode = if continuous {
        r#"<input type="hidden" name="continuous" value="1">"#
    } else {
        ""
    };
    let mut html = format!(
        r#"<!doctype html><html lang="zh-CN" class="assessment-mode"><head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>MBTI 测评工作台</title><link rel="stylesheet" href="/assets/app.css"></head><body>
<main class="assessment-main"><section class="assessment-shell">
<header class="assessment-header">
  <a class="assessment-exit" href="/">← <span>返回首页</span></a>
  <div class="assessment-heading"><span id="stage-kicker">{}</span><b id="stage-name">{}</b></div>
  <button id="web-counter-btn" class="web-counter-btn" type="button" aria-label="打开题号速览"><b id="current-num">1</b> / {} ▾</button>
</header>
<div class="assessment-progress"><span id="progress-bar"></span></div>
<div class="assessment-memory-note" id="memory-note" hidden></div>
<form id="web-test-form" class="assessment-form" method="post" action="{form_action}" data-count="{question_count}">{hidden_mode}"#,
        if continuous {
            "持续题库"
        } else {
            "阶段 1"
        },
        if continuous {
            "持续探索"
        } else {
            "核心偏好"
        },
        questions.len()
    );

    for (index, staged) in questions.iter().enumerate() {
        let q = &staged.question;
        html.push_str(&format!(
            r#"<fieldset class="question assessment-question{}" data-index="{index}" data-stage="{}" data-stage-name="{}" data-stage-summary="{}">
  <legend><span>Q{:02}</span><em>{}</em><b>{}</b></legend>
  <div class="choice-grid">
    <div class="answer-poles">
      <div class="choice-text"><span>A</span><p>{}</p></div>
      <div class="choice-divider"><span>更像哪边</span></div>
      <div class="choice-text right-pole"><span>B</span><p>{}</p></div>
    </div>
    <div class="scale-wrap">
      <div class="scale" role="radiogroup">{}</div>
      <div class="scale-caption"><span>完全像 A</span><span>两者相近</span><span>完全像 B</span></div>
    </div>
  </div>
</fieldset>"#,
            if index == 0 { " active" } else { "" },
            staged.stage.slug(),
            staged.stage.name(),
            staged.stage.summary(),
            index + 1,
            escape_html(&q.scene),
            escape_html(&q.prompt),
            escape_html(&q.left_label),
            escape_html(&q.right_label),
            render_scale(q)
        ));
    }

    html.push_str(&r#"<div class="web-scale-feedback"><span id="web-selected-label">请选择最贴合自然状态的程度</span><label class="web-auto-toggle"><input id="web-auto-next" type="checkbox" checked> 选中后自动下一题</label></div>
<footer class="assessment-actions">
  <button id="prev-btn" class="secondary-action" type="button">上一题</button>
  <p id="status-note">答题进度自动保存在本地，随时可续答</p>
  <button id="next-btn" class="primary" type="button">下一题</button>
  <button id="submit-assessment" class="primary" type="submit" hidden>生成深度报告</button>
</footer>
<p class="web-shortcuts-tip">快捷键：数字 1–7 快速选择 · ← / → 切换题目 · Enter 下一题或交卷</p>
</form></section></main>
<div id="web-qmap-sheet" class="web-qmap-sheet" hidden>
  <div class="web-qmap-card">
    <div class="web-qmap-head"><b>题号速览（点击直达任意题）</b><div style="display:flex;gap:8px"><button id="web-qmap-missing" class="secondary-action" type="button">跳至首道未答</button><button id="web-qmap-close" class="secondary-action" type="button">关闭 (Esc)</button></div></div>
    <div id="web-qmap-grid" class="web-qmap-grid"></div>
  </div>
</div>
<script>
(() => {
  const form = document.getElementById('web-test-form');
  const qs = [...document.querySelectorAll('.assessment-question')];
  const prev = document.getElementById('prev-btn');
  const next = document.getElementById('next-btn');
  const submit = document.getElementById('submit-assessment');
  const curNum = document.getElementById('current-num');
  const bar = document.getElementById('progress-bar');
  const stageName = document.getElementById('stage-name');
  const stageKicker = document.getElementById('stage-kicker');
  const statusNote = document.getElementById('status-note');
  const memNote = document.getElementById('memory-note');
  const selectedLabel = document.getElementById('web-selected-label');
  const autoNextCheckbox = document.getElementById('web-auto-next');
  const counterBtn = document.getElementById('web-counter-btn');
  const qmapSheet = document.getElementById('web-qmap-sheet');
  const qmapGrid = document.getElementById('web-qmap-grid');
  const qmapClose = document.getElementById('web-qmap-close');
  const qmapMissing = document.getElementById('web-qmap-missing');
  const continuous = __CONTINUOUS__;
  const profile = __PROFILE__;
  const serverDraft = __DRAFT__;
  const url = new URL(location.href);
  const fresh = url.searchParams.get('restart') === '1';
  if (fresh) { url.searchParams.delete('restart'); history.replaceState(null, '', url.pathname + url.search); }
  const savedAuto = localStorage.getItem('mbti-auto-advance');
  if (autoNextCheckbox) {
    if (savedAuto !== null) autoNextCheckbox.checked = savedAuto !== '0';
    autoNextCheckbox.addEventListener('change', () => {
      localStorage.setItem('mbti-auto-advance', autoNextCheckbox.checked ? '1' : '0');
    });
  }
  const saved = fresh ? {} : serverDraft;
  const inherited = (fresh || continuous) ? {} : (profile.answers || {});
  const restored = {...inherited, ...(saved.answers || {})};
  Object.entries(restored).forEach(([k, v]) => {
    const el = form.querySelector(`input[name="${k}"][value="${v}"]`);
    if (el) el.checked = true;
  });
  const answeredSet = new Set(Object.keys(restored).map(k => form.querySelector(`input[name="${k}"]`)?.closest('.assessment-question')?.dataset.index).filter(v => v !== undefined));
  const reused = qs.filter(q => q.querySelector('input:checked')).length;
  const upgrade = !continuous && url.searchParams.get('upgrade') === '1' && reused > 0;
  const firstMissing = qs.findIndex(q => !q.querySelector('input:checked'));
  let cur = (upgrade && firstMissing >= 0) ? firstMissing : Math.max(0, Math.min(Number(saved.step) || 0, qs.length - 1));
  if (upgrade && reused < qs.length) {
    memNote.hidden = false;
    memNote.textContent = `已自动复用 ${reused} 题 · 本次只需补充 ${qs.length - reused} 道新题`;
  } else if (continuous) {
    memNote.hidden = false;
    memNote.textContent = '持续探索模式 · 完成本轮 20 题立即更新完整画像';
    submit.textContent = '更新画像';
  }
  const collect = () => Object.fromEntries([...form.querySelectorAll('input:checked')].map(i => [i.name, i.value]));
  const selected = () => qs[cur].querySelector('input:checked');
  let timer = 0;
  const persist = () => {
    clearTimeout(timer);
    timer = setTimeout(() => {
      const payload = new URLSearchParams({question_count: form.dataset.count, step: String(cur)});
      if (continuous) payload.set('continuous', '1');
      Object.entries(collect()).forEach(([k, v]) => payload.set(k, v));
      fetch('/api/draft', {method: 'POST', headers: {'Content-Type': 'application/x-www-form-urlencoded'}, body: payload.toString(), keepalive: true}).catch(() => {});
    }, 120);
  };
  const syncMap = () => {
    if (!qmapGrid) return;
    if (!qmapGrid.children.length) {
      qs.forEach((_, idx) => {
        const dot = document.createElement('button');
        dot.type = 'button';
        dot.className = 'web-qmap-dot';
        dot.textContent = String(idx + 1);
        dot.addEventListener('click', () => { qmapSheet.hidden = true; show(idx, idx < cur ? -1 : 1); });
        qmapGrid.appendChild(dot);
      });
    }
    [...qmapGrid.children].forEach((dot, idx) => {
      dot.classList.toggle('done', Boolean(qs[idx].querySelector('input:checked')));
      dot.classList.toggle('current', idx === cur);
    });
  };
  const show = (idx, dir = 0) => {
    cur = Math.max(0, Math.min(idx, qs.length - 1));
    qs.forEach((q, i) => {
      q.classList.toggle('active', i === cur);
      q.classList.toggle('page-forward', i === cur && dir > 0);
      q.classList.toggle('page-back', i === cur && dir < 0);
    });
    const q = qs[cur];
    curNum.textContent = cur + 1;
    const done = qs.filter(item => item.querySelector('input:checked')).length;
    bar.style.width = `${Math.round(done / qs.length * 100)}%`;
    stageName.textContent = q.dataset.stageName;
    const sIdx = [...new Set(qs.map(item => item.dataset.stage))].indexOf(q.dataset.stage) + 1;
    stageKicker.textContent = continuous ? '持续题库' : `阶段 ${sIdx}`;
    const chosen = selected();
    const chosenLabel = chosen?.closest('label')?.getAttribute('aria-label');
    if (selectedLabel) {
      selectedLabel.textContent = chosenLabel ? `已选：${chosenLabel}` : '请选择最贴合自然状态的程度';
    }
    prev.disabled = cur === 0;
    next.hidden = cur === qs.length - 1;
    submit.hidden = cur !== qs.length - 1;
    next.disabled = !chosen;
    submit.disabled = !chosen;
    statusNote.textContent = chosen ? `已答 ${done}/${qs.length} 题 · 进度已自动保存` : '请选择最贴合自然状态的选项';
    syncMap();
    persist();
  };
  form.addEventListener('change', e => {
    const q = e.target.closest('.assessment-question');
    if (!q) return;
    const idx = q.dataset.index;
    const was = answeredSet.has(idx);
    answeredSet.add(idx);
    const snap = cur;
    show(cur);
    const autoOn = !autoNextCheckbox || autoNextCheckbox.checked;
    if (autoOn && !was && snap < qs.length - 1) setTimeout(() => { if (cur === snap) show(snap + 1, 1); }, 260);
  });
  counterBtn?.addEventListener('click', () => { syncMap(); qmapSheet.hidden = false; });
  qmapClose?.addEventListener('click', () => { qmapSheet.hidden = true; });
  qmapSheet?.addEventListener('click', e => { if (e.target === qmapSheet) qmapSheet.hidden = true; });
  qmapMissing?.addEventListener('click', () => {
    const miss = qs.findIndex(q => !q.querySelector('input:checked'));
    qmapSheet.hidden = true;
    show(miss >= 0 ? miss : qs.length - 1, 1);
  });
  document.addEventListener('keydown', e => {
    if (e.target && ['INPUT', 'TEXTAREA', 'SELECT'].includes(e.target.tagName) && e.target.type !== 'radio') return;
    if (e.key === 'Escape' && qmapSheet && !qmapSheet.hidden) { qmapSheet.hidden = true; return; }
    if (qmapSheet && !qmapSheet.hidden) return;
    if (e.key >= '1' && e.key <= '7') {
      const radios = qs[cur].querySelectorAll('input[type="radio"]');
      const targetRadio = radios[Number(e.key) - 1];
      if (targetRadio) {
        e.preventDefault();
        targetRadio.checked = true;
        targetRadio.dispatchEvent(new Event('change', {bubbles: true}));
      }
      return;
    }
    if (e.key === 'ArrowLeft' && cur > 0) { e.preventDefault(); show(cur - 1, -1); return; }
    if (e.key === 'ArrowRight' && selected() && cur < qs.length - 1) { e.preventDefault(); show(cur + 1, 1); return; }
    if (e.key === 'Enter' && selected()) {
      e.preventDefault();
      if (cur < qs.length - 1) show(cur + 1, 1);
      else form.requestSubmit();
    }
  });
  prev.addEventListener('click', () => show(cur - 1, -1));
  next.addEventListener('click', () => { if (selected()) show(cur + 1, 1); });
  form.addEventListener('submit', e => {
    const miss = qs.findIndex(q => !q.querySelector('input:checked'));
    if (miss >= 0) { e.preventDefault(); show(miss, miss < cur ? -1 : 1); return; }
    persist();
    submit.disabled = true;
    submit.textContent = '正在生成完整报告…';
  });
  show(cur);
})();
</script></body></html>"#
        .replace("__CONTINUOUS__", if continuous { "true" } else { "false" })
        .replace("__PROFILE__", &snapshot_profile_json(snapshot))
        .replace("__DRAFT__", &snapshot_draft_json(snapshot, question_count)));
    html
}

pub fn render_report_page(
    answers: &HashMap<String, i32>,
    result: &ResultModel,
    report_id: Option<&str>,
    entitlement: &EntitlementSnapshot,
) -> String {
    let is_pro = entitlement.tier == PlanTier::Pro;
    let profile = result.profile;
    let career_prof = career_profile_for(&result.kind);
    let rec_jobs = recommended_careers_for(&result.kind);
    let ranked_groups = ranked_compatibility_groups(&result.kind);

    let mut html = shell_start(
        &format!(
            "{} {} | 深度人格报告",
            result.type_with_stability(),
            profile.name
        ),
        Some(entitlement),
    );
    html.push_str(&format!(
        r##"<main class="report-main-page"><div class="report-shell">
<aside class="report-side">
  <div class="report-lockup">
    <strong>{}</strong>
    <span>{} · {}</span>
    <span>{} 题 · 清晰度 {}%</span>
  </div>
  <a href="#overview" class="active">核心画像与四维</a>
  <a href="#facets">20 项子维度剖面</a>
  <a href="#cognitive">荣格八维与阴影</a>
  <a href="#loop-grip">Loop 与 Grip 脱困</a>
  <a href="#strengths">优势与盲点</a>
  <a href="#career">职业战略与避坑</a>
  <a href="#topics">六大生活专栏</a>
  <a href="#relations">16 型分层关系榜</a>
  <a href="#famous">名人风格解构</a>
  <a href="#share-card">名片海报与导出</a>
</aside>
<div class="report-content">"##,
        escape_html(&result.type_with_stability()),
        escape_html(profile.name),
        escape_html(profile.avatar_name),
        result.answered_count,
        result.confidence
    ));

    // Hero
    html.push_str(&format!(
        r#"<section id="overview" class="report-hero">
  <div>
    <p class="eyebrow">{} · {} · 本地永久存档</p>
    <h1>{} {}</h1>
    <p class="lead">{}</p>
    <p>{}</p>
    <div class="badge-row">
      <span class="tier-pill tier-pro">跨场景稳态：{}（{}%）</span>
      <span class="tier-pill tier-smooth">有效作答 {} 题</span>
    </div>
  </div>
  <div class="type-card" style="text-align:center">
    <img src="{}" alt="{}" style="width:136px;height:136px;border-radius:18px;object-fit:cover">
    <strong style="font-size:2.2rem">{}%</strong>
    <small>倾向清晰度</small>
  </div>
</section>"#,
        escape_html(profile.role),
        escape_html(profile.avatar_name),
        escape_html(&result.type_with_stability()),
        escape_html(profile.name),
        escape_html(profile.tagline),
        escape_html(profile.core_summary),
        escape_html(result.stability_label()),
        result.stability_score,
        result.answered_count,
        avatar_url(&result.kind),
        escape_html(profile.avatar_name),
        result.confidence
    ));

    // Export Row
    html.push_str(r#"<div class="export-row">"#);
    if let Some(id) = report_id {
        if is_pro {
            html.push_str(&format!(
                r#"<a class="primary" href="/report/{id}/export.pdf">导出 22 章 PDF 报告</a>
<a href="/report/{id}/export.docx">导出 Word (DOCX)</a>
<a href="/report/{id}/card.svg?download=1">下载高清 SVG 名片</a>"#
            ));
        } else {
            html.push_str(
                r#"<a class="primary" href="/pro">升级 Pro 解锁 22 章 PDF / Word / 名片</a>"#,
            );
        }
        html.push_str(&format!(
            r#"<a href="/journal?kind={}">开启 30/90 天打卡</a><a href="/history">历史演变趋势</a><span class="report-id">ID: {}</span>"#,
            result.kind,
            escape_html(id)
        ));
    } else if is_pro {
        let hidden = answers
            .iter()
            .map(|(k, v)| {
                format!(
                    r#"<input type="hidden" name="{}" value="{v}">"#,
                    escape_html(k)
                )
            })
            .collect::<String>();
        html.push_str(&format!(
            r#"<form method="post" action="/export.pdf">{hidden}<button class="primary">导出 PDF</button></form>
<form method="post" action="/export.docx">{hidden}<button>导出 Word</button></form>"#
        ));
    }
    html.push_str("</div>");

    if answers.len() >= CONTINUOUS_BASE_COUNT {
        html.push_str(&format!(
            r#"<div class="notice-banner">你已完成 {} 题完整基线！可随时进入 <a href="/test?continuous=1" style="text-decoration:underline">持续探索（每轮 20 题）</a> 继续打磨子维度与八维剖面。</div>"#,
            answers.len()
        ));
    }

    // Core contrast + 4 Dimensions
    html.push_str(r#"<div class="report-grid">"#);
    html.push_str(&format!(
        r#"<article class="card wide">
  <h2>四维倾向与内外在反差</h2>
  <p>{}</p>
  <div class="deep-grid">
    <section><h3>内在驱动力</h3><p>{}</p></section>
    <section><h3>信息获取与决策链</h3><p>{}</p></section>
    <section><h3>别人眼中的你</h3><p>{}</p></section>
    <section><h3>真实的你</h3><p>{}</p></section>
  </div>
  <div class="bars">"#,
        escape_html(preference_clarity_copy(result.confidence)),
        escape_html(profile.inner_motivation),
        escape_html(profile.decision_mechanism),
        escape_html(profile.public_vs_private.0),
        escape_html(profile.public_vs_private.1),
    ));
    for dim in result.dimensions {
        html.push_str(&format!(
            r#"<div class="bar-block">
  <div><b>{}</b><span>{} {:.0} / {} {:.0} · 倾向 {} {}%</span></div>
  <i><u style="width:{}%"></u></i>
  <p style="margin:6px 0 0;font-size:13px">{}</p>
</div>"#,
            dimension_title(dim.left, dim.right),
            dim.left,
            dim.left_score,
            dim.right,
            dim.right_score,
            dim.winner,
            dim.percent,
            dim.percent,
            dimension_interpretation(dim.winner)
        ));
    }
    html.push_str("</div>");

    // Borderline & Close Types
    if !result.close_types.is_empty() {
        html.push_str(r#"<div class="quote-note"><b>边界维度与相似候选类型辨析：</b>你的部分维度接近中线，具备情境弹性。可一键对照下列最接近类型："#);
        for cand in &result.close_types {
            html.push_str(&format!(
                r#"<div style="margin-top:8px">· <a href="/compare/{}/{}" style="color:var(--teal-dark);font-weight:900;text-decoration:underline">{} vs {}（{}）→</a> {}</div>"#,
                result.kind,
                cand.kind,
                result.kind,
                cand.kind,
                cand.flipped_axis,
                escape_html(&cand.reason)
            ));
        }
        html.push_str("</div>");
    }
    html.push_str("</article>");

    // 20 Facets
    html.push_str(r#"<article id="facets" class="card wide"><h2>20 项 Step-II 风格行为子维度</h2><p>将四个主维度细化为 20 项行为倾向，紫色高亮表示你的「反偏好独特亮点」——解释为何你与刻板印象中的同类人截然不同。</p>"#);
    if is_pro {
        html.push_str(r#"<div class="facet-grid">"#);
        for facet in &result.facets {
            let cls = if facet.is_out_of_preference {
                "facet-item out-pref"
            } else {
                "facet-item"
            };
            let badge = if facet.is_out_of_preference {
                r#" <span class="tier-pill tier-translate">反偏好亮点</span>"#
            } else {
                ""
            };
            html.push_str(&format!(
                r#"<div class="{cls}">
  <div class="facet-head"><b>{name}{badge}</b><strong>{winner} {pct}%</strong></div>
  <div class="facet-bar"><span style="width:{pct}%"></span></div>
  <div class="facet-poles"><span>{left_c} {left_l}</span><span>{right_l} {right_c}</span></div>
  <p class="facet-note">{note}</p>
</div>"#,
                name = escape_html(facet.meta.name),
                winner = escape_html(facet.winner_label()),
                pct = facet.percent,
                left_c = facet.meta.left_char,
                left_l = escape_html(facet.meta.left_label),
                right_l = escape_html(facet.meta.right_label),
                right_c = facet.meta.right_char,
                note = escape_html(if facet.note.is_empty() {
                    facet.meta.summary
                } else {
                    &facet.note
                }),
            ));
        }
        html.push_str("</div>");
    } else {
        // Free preview of first 4 facets + Pro lock
        html.push_str(r#"<div class="facet-grid">"#);
        for facet in result.facets.iter().take(4) {
            html.push_str(&format!(
                r#"<div class="facet-item"><div class="facet-head"><b>{}</b><strong>{} {}%</strong></div><div class="facet-bar"><span style="width:{}%"></span></div><div class="facet-poles"><span>{}</span><span>{}</span></div></div>"#,
                escape_html(facet.meta.name),
                escape_html(facet.winner_label()),
                facet.percent,
                facet.percent,
                escape_html(facet.meta.left_label),
                escape_html(facet.meta.right_label),
            ));
        }
        html.push_str("</div>");
        let out_pref_count = result
            .facets
            .iter()
            .filter(|f| f.is_out_of_preference)
            .count();
        let next_facets = report_id
            .map(|id| format!("/report/{id}#facets"))
            .unwrap_or_else(|| "/pro".to_string());
        html.push_str(&format!(
            r#"<div class="notice-banner">本次测算已为你计算出全部 20 项子维度（含 {out_pref_count} 项反偏好亮点）、8 项荣格功能活跃分与 22 章专属档案，升级 Pro 即可完整查看并导出。</div>"#
        ));
        html.push_str(&pro_lock_card(
            FeatureGate::FacetsAndCognitive,
            entitlement,
            &next_facets,
        ));
    }
    html.push_str("</article>");

    // Jungian 8 Functions + Shadow
    html.push_str(
        r#"<article id="cognitive" class="card wide"><h2>荣格八维认知功能雷达与阴影栈</h2>"#,
    );
    if is_pro {
        html.push_str(&render_cognitive_svg(&result.cognitive_scores));
        html.push_str(&format!(
            r#"<p class="quote-note"><b>阴影功能 5–8 综述：</b>{}</p><div class="cog-grid">"#,
            escape_html(profile.shadow_summary)
        ));
        for cog in &result.cognitive_scores {
            let cls = if cog.is_conscious {
                "cog-card"
            } else {
                "cog-card shadow"
            };
            html.push_str(&format!(
                r#"<div class="{cls}"><header><strong>{} · {}</strong><span>{} · 活跃度 {}</span></header><p>{}</p></div>"#,
                escape_html(cog.code),
                escape_html(cog.role_in_stack),
                if cog.is_conscious { "意识主栈" } else { "阴影功能" },
                cog.score,
                escape_html(cog.description)
            ));
        }
        html.push_str("</div>");
    } else {
        let next_cog = report_id
            .map(|id| format!("/report/{id}#cognitive"))
            .unwrap_or_else(|| "/pro".to_string());
        html.push_str(&format!(
            r#"<p>你的前四意识功能栈：<b>{}</b></p>{}"#,
            escape_html(&profile.functions_conscious.join(" → ")),
            pro_lock_card(FeatureGate::FacetsAndCognitive, entitlement, &next_cog)
        ));
    }
    html.push_str("</article>");

    // Loop & Grip
    html.push_str(
        r#"<article id="loop-grip" class="card wide"><h2>Loop 内耗循环与 Grip 高压脱困手册</h2>"#,
    );
    if is_pro {
        html.push_str(&format!(
            r#"<div class="loop-grip-grid">
  <section class="loop-card">
    <h3>内耗循环：{}</h3>
    <p><b>典型症状：</b>{}</p>
    <p><b>高频诱因：</b>{}</p>
    <ul>{}</ul>
  </section>
  <section class="grip-card">
    <h3>高压抓握：{}</h3>
    <p><b>典型症状：</b>{}</p>
    <p><b>高频诱因：</b>{}</p>
    <ul>{}</ul>
  </section>
</div>"#,
            escape_html(profile.loop_pattern.name),
            escape_html(profile.loop_pattern.symptoms),
            escape_html(profile.loop_pattern.triggers),
            profile
                .loop_pattern
                .recovery
                .iter()
                .map(|s| format!("<li>{}</li>", escape_html(s)))
                .collect::<String>(),
            escape_html(profile.grip_pattern.name),
            escape_html(profile.grip_pattern.symptoms),
            escape_html(profile.grip_pattern.triggers),
            profile
                .grip_pattern
                .recovery
                .iter()
                .map(|s| format!("<li>{}</li>", escape_html(s)))
                .collect::<String>(),
        ));
    } else {
        let next_lg = report_id
            .map(|id| format!("/report/{id}#loop-grip"))
            .unwrap_or_else(|| "/pro".to_string());
        html.push_str(&pro_lock_card(
            FeatureGate::FacetsAndCognitive,
            entitlement,
            &next_lg,
        ));
    }
    html.push_str("</article>");

    // Strengths & Blindspots
    html.push_str(
        r#"<article id="strengths" class="card"><h2>五大深度优势</h2><div class="form-grid">"#,
    );
    for st in profile.strengths {
        html.push_str(&format!(
            r#"<div class="trait-box"><h3>{}</h3><p><b>高能场景：</b>{}</p><p><b>价值贡献：</b>{}</p></div>"#,
            escape_html(st.title),
            escape_html(st.scene),
            escape_html(st.guidance)
        ));
    }
    html.push_str("</div></article>");

    html.push_str(r#"<article class="card"><h2>五大常见盲点与微动作</h2><div class="form-grid">"#);
    for bl in profile.blindspots {
        html.push_str(&format!(
            r#"<div class="trait-box"><h3>{}</h3><p><b>触发场景：</b>{}</p><p><b>修正动作：</b>{}</p></div>"#,
            escape_html(bl.title),
            escape_html(bl.scene),
            escape_html(bl.guidance)
        ));
    }
    html.push_str("</div></article>");

    // Career Strategy + Recommended & Pitfall Careers
    html.push_str(&format!(
        r#"<article id="career" class="card wide">
  <h2>职业战略、细分适配岗位与避坑指南</h2>
  <p class="lead">{}</p>
  <div class="badge-row" style="margin-bottom:14px">"#,
        escape_html(career_prof.mission_statement)
    ));
    for job in &rec_jobs {
        html.push_str(&format!(
            r#"<a class="type-chip {}" href="/careers/{}">{} →</a>"#,
            role_class(&result.kind),
            job.slug,
            escape_html(job.title)
        ));
    }
    html.push_str("</div>");
    if is_pro {
        html.push_str(&format!(
            r#"<div class="deep-grid">
  <section><h3>理想环境标尺</h3><ul>
    <li><b>协作密度：</b>{}</li>
    <li><b>自主度：</b>{}</li>
    <li><b>反馈周期：</b>{}</li>
    <li><b>层级容忍：</b>{}</li>
    <li><b>变化节奏：</b>{}</li>
  </ul></section>
  <section><h3>领导力、向上管理与面试谈薪</h3><ul>
    <li><b>作为领导：</b>{}</li>
    <li><b>向上管理：</b>{}</li>
    <li><b>简历与 STAR 面试：</b>{}</li>
    <li><b>谈薪策略：</b>{}</li>
  </ul></section>
</div>
<h3 style="margin-top:18px">四大易消耗避坑岗位与任务重构</h3>
<div class="trait-grid">"#,
            escape_html(career_prof.ideal_work_env.collaboration_density),
            escape_html(career_prof.ideal_work_env.autonomy_need),
            escape_html(career_prof.ideal_work_env.feedback_cycle),
            escape_html(career_prof.ideal_work_env.hierarchy_tolerance),
            escape_html(career_prof.ideal_work_env.change_cadence),
            escape_html(career_prof.as_leader),
            escape_html(career_prof.upward_management),
            escape_html(career_prof.resume_and_interview),
            escape_html(career_prof.negotiation_strategy),
        ));
        for pit in career_prof.pitfall_careers {
            html.push_str(&format!(
                r#"<div class="trait-box"><h3>避坑：{}</h3><p><b>为何消耗：</b>{}</p><p><b>在岗重构：</b>{}</p></div>"#,
                escape_html(pit.title),
                escape_html(pit.why_draining),
                escape_html(pit.crafting_fix)
            ));
        }
        html.push_str(&format!(
            r#"</div><h3 style="margin-top:18px">3 个低风险转行 / 副业试错微实验</h3><ul class="clean-list">{}</ul><p style="margin-top:14px"><a class="primary" href="/careers?kind={}">进入 84+ 细分职业库筛选 {} 岗位 →</a></p>"#,
            career_prof
                .career_pivot_experiments
                .iter()
                .map(|e| format!("<li>{}</li>", escape_html(e)))
                .collect::<String>(),
            result.kind,
            result.kind
        ));
    } else {
        let next_career = report_id
            .map(|id| format!("/report/{id}#career"))
            .unwrap_or_else(|| "/careers".to_string());
        html.push_str(&pro_lock_card(
            FeatureGate::CareerExplorer,
            entitlement,
            &next_career,
        ));
    }
    html.push_str("</article>");

    // 6 Life Domain Topics
    html.push_str(&format!(
        r#"<article id="topics" class="card wide report-domain-card">
  <div><h2>{} 六大逐型定制深度专栏</h2><p>点击任意专题进入完整的 6 节深度解析与可执行清单/话术（无模板套话）。</p></div>
  <div>"#,
        result.kind
    ));
    for domain in TopicDomain::ALL {
        html.push_str(&format!(
            r#"<a href="/type/{}/{}"><i>{}</i><span>{} 深度专栏</span></a>"#,
            result.kind,
            domain.slug(),
            domain.icon(),
            domain.label()
        ));
    }
    html.push_str(&format!(
        r#"<a class="pair-entry" href="/journal?kind={}">开启 {} 专属 30/90 天成长微实验打卡 →</a></div></article>"#,
        result.kind, result.kind
    ));

    // 16-type Ranked Compatibility Groups
    html.push_str(r#"<article id="relations" class="card wide"><h2>全 16 型分层关系协调地图</h2><p>按荣格型间动力学与默认翻译成本分为四档，点击任意人格立即查看双向沟通手册、误解翻译对照与五场景相处法则。</p><div class="ranked-groups">"#);
    for group in &ranked_groups {
        html.push_str(&format!(
            r#"<div class="ranked-group"><h3>{}</h3><p>{}</p><div class="ranked-items">"#,
            group.title, group.subtitle
        ));
        for item in &group.items {
            html.push_str(&format!(
                r#"<a href="/compatibility/{}/{}"><b>{} · {}</b><strong>{} 分 · {}</strong><small>{}</small></a>"#,
                result.kind,
                item.partner_kind,
                item.partner_kind,
                escape_html(item.partner_name),
                item.overall_score,
                item.harmony_tier.badge(),
                escape_html(item.relation_label)
            ));
        }
        html.push_str("</div></div>");
    }
    html.push_str("</div></article>");

    // Famous Figures
    html.push_str(r#"<article id="famous" class="card wide"><h2>古今中外代表人物与角色风格解构</h2><p>以下示例仅用于帮助理解风格特征，不代表本人官方测评认证。</p><div class="famous-grid">"#);
    for fig in profile.famous_figures {
        html.push_str(&format!(
            r#"<div class="famous-card"><b>{}</b><small>{}</small><p>{}</p></div>"#,
            escape_html(fig.name),
            escape_html(fig.domain),
            escape_html(fig.analysis)
        ));
    }
    html.push_str("</div></article>");

    // Share Card Preview
    if let Some(id) = report_id {
        html.push_str(r#"<article id="share-card" class="card wide"><h2>高清人格名片海报与 22 章文档导出</h2>"#);
        if is_pro {
            html.push_str(&format!(
                r#"<div class="card-preview-box">
  <img src="/report/{id}/card.svg" alt="{} 人格名片海报">
  <div>
    <h3>1080×1920 自包含高清竖版 SVG 名片</h3>
    <p>内嵌原创 2.5D 动物化身、四维比例条、荣格认知主栈与跨场景稳态徽章，可直接下载发朋友圈或团队自我介绍。</p>
    <div class="hero-actions">
      <a class="primary" href="/report/{id}/card.svg?download=1">下载名片 SVG</a>
      <a href="/report/{id}/export.pdf">下载 22 章 PDF 报告</a>
      <a href="/report/{id}/export.docx">下载 22 章 Word 报告</a>
    </div>
  </div>
</div>"#,
                result.kind
            ));
        } else {
            let next_export = format!("/report/{id}#share-card");
            html.push_str(
                r#"<div class="quote-note"><b>22 章完整导出目录预览：</b>涵盖核心画像、四维指标、20 项子维度、荣格八维与阴影栈、Loop/Grip 脱困手册、职业战略与避坑、简历 STAR 面试、六大深度专题、16 型关系协调地图与科学使用边界。</div>"#,
            );
            html.push_str(&pro_lock_card(
                FeatureGate::ReportExportsAndCard,
                entitlement,
                &next_export,
            ));
        }
        html.push_str("</article>");
    }

    html.push_str("</div></div></div></main>");
    html.push_str(shell_end());
    html
}

pub fn render_history_page(
    snapshot: Option<&AccountSnapshot>,
    entitlement: &EntitlementSnapshot,
) -> String {
    let mut html = shell_start("MBTI | 测评记录与趋势演变", Some(entitlement));
    let account_name = snapshot
        .map(|s| s.active.display_name.as_str())
        .unwrap_or("默认档案");
    let assessments = snapshot
        .map(|s| s.assessments.as_slice())
        .unwrap_or_default();

    html.push_str(&format!(
        r#"<main class="content-page">
<section class="content-intro">
  <p class="eyebrow">测评记录与趋势</p>
  <h1>测评记录与演变趋势</h1>
  <p>当前档案：<b>{}</b>（共 {} 次测评记录）。所有记录均仅保存在你的设备本地，可随时重开报告、导出文档或切换档案。</p>
  <div class="hero-actions" style="margin-top:14px">
    <a class="primary" href="/test?questions=40&restart=1">开始一次新的测评</a>
    <a href="/accounts">切换/管理本地档案与备份</a>
  </div>
</section>"#,
        escape_html(account_name),
        assessments.len()
    ));

    if let Some(trend_svg) = render_history_trend_svg(assessments) {
        html.push_str(&format!(
            r#"<section class="card" style="margin-bottom:18px"><h2>多次测评四维与清晰度演变图</h2><p>实线代表整体倾向清晰度，虚线对应 E/I、S/N、T/F、J/P 四维占比随题量与时间的变化。</p>{trend_svg}</section>"#
        ));
    }

    if assessments.is_empty() {
        html.push_str(r#"<section class="card"><h2>当前档案还没有测评记录</h2><p>完成一次 40 题以上测评后，结果和 22 章完整报告会自动保存在这里。</p><a class="primary" href="/test?questions=40">立即开始 40 题测评</a></section>"#);
    } else {
        html.push_str(r#"<section class="type-catalog">"#);
        for item in assessments {
            let prof = profile_for(&item.kind);
            html.push_str(&format!(
                r#"<a class="type-tile {}" href="/report/{}">
  <img src="{}" alt="{}" style="width:100%;aspect-ratio:1;border-radius:16px;object-fit:cover">
  <div>
    <span>{} · {} 题</span>
    <h3>{} {}</h3>
    <p>倾向清晰度 {}% · 报告编号 {} · 本地永久保存</p>
    <b>打开深度报告 <i>→</i></b>
  </div>
</a>"#,
                role_class(&item.kind),
                escape_html(&item.report_id),
                avatar_url(&item.kind),
                escape_html(&item.kind),
                escape_html(prof.role),
                item.question_count,
                escape_html(&item.kind),
                escape_html(prof.name),
                item.confidence,
                escape_html(&item.report_id)
            ));
        }
        html.push_str("</section>");
    }
    html.push_str("</main>");
    html.push_str(shell_end());
    html
}

pub fn render_auth_page(
    entitlement: &EntitlementSnapshot,
    debug_code: bool,
    next: &str,
    ticket: Option<&str>,
    notice: Option<&str>,
    error: Option<&str>,
) -> String {
    let mut html = shell_start("MBTI | 手机号账号登录与跨端绑定", Some(entitlement));
    html.push_str(r#"<main class="auth-shell"><div class="auth-card">"#);

    if let Some(msg) = notice {
        let text = match msg {
            "logged_out" => "你已安全退出当前云端账号。",
            "deleted" => "账号及云端同步数据已永久注销，手机号已释放。",
            "need_login" => "请先登录手机号账号，再购买或绑定跨端 Pro 使用权。",
            other => other,
        };
        html.push_str(&format!(
            r#"<div class="notice-banner">{}</div>"#,
            escape_html(text)
        ));
    }
    if let Some(err) = error {
        html.push_str(&format!(
            r#"<div class="notice-banner warn">⚠ {}</div>"#,
            escape_html(err)
        ));
    }

    if entitlement.cloud_linked && ticket.is_none() {
        let phone = if entitlement.phone_masked.is_empty() {
            "已登录账号"
        } else {
            entitlement.phone_masked.as_str()
        };
        html.push_str(&format!(
            r#"<p class="eyebrow">当前已登录</p>
  <h1>你好，{}</h1>
  <p>你的测评记录、关系簿、成长打卡与 Pro 使用权已在当前账号下自动启用跨端同步。</p>
  <div class="hero-actions" style="margin-top:18px">
    <a class="primary" href="{}">继续访问 →</a>
    <a href="/accounts">前往档案与云同步</a>
  </div>
</div></main>"#,
            escape_html(phone),
            escape_html(next)
        ));
        html.push_str(shell_end());
        return html;
    }

    if let Some(tk) = ticket.filter(|s| !s.trim().is_empty()) {
        html.push_str(&format!(
            r#"<p class="eyebrow">账号安全校验 · 必选步骤</p>
  <h1>绑定手机号完成登录</h1>
  <p>根据平台实名合规与跨端找回要求，使用邮箱或第三方登录后须绑定并验证有效手机号。若该手机号已注册账号，本次登录方式将自动合并到原账号下。</p>
  <div id="auth-feedback" class="notice-banner" hidden></div>
  <div id="debug-code-box" class="code-hint-banner" hidden></div>
  <form id="bind-phone-form" class="form-grid" style="margin-top:16px">
    <input type="hidden" name="ticket" value="{}">
    <div class="form-field">
      <label for="bind-phone-input">中国大陆手机号</label>
      <input id="bind-phone-input" name="phone" type="tel" required placeholder="请输入 11 位手机号，如 13800138000">
    </div>
    <div class="form-field">
      <label for="bind-code-input">短信验证码</label>
      <div class="sms-row">
        <input id="bind-code-input" name="code" inputmode="numeric" maxlength="6" required placeholder="6 位数字验证码">
        <button type="button" id="send-bind-sms-btn">获取验证码</button>
      </div>
    </div>
    <button class="primary" type="submit">验证并绑定手机号</button>
  </form>
  <p style="margin-top:14px;font-size:13px"><a href="/auth?next={}" style="color:var(--teal-dark);font-weight:700">← 返回重新选择登录方式</a></p>
  <script>
  (()=>{{
    const nextUrl={:?};
    const fb=document.getElementById('auth-feedback');
    const dbg=document.getElementById('debug-code-box');
    const showMsg=(msg,warn)=>{{fb.hidden=false;fb.textContent=msg;fb.className=warn?'notice-banner warn':'notice-banner';}};
    const sendBtn=document.getElementById('send-bind-sms-btn');
    sendBtn?.addEventListener('click',async()=>{{
      const phone=document.getElementById('bind-phone-input').value.trim();
      if(!phone){{showMsg('请先输入手机号',true);return;}}
      sendBtn.disabled=true;
      try{{
        const res=await fetch('/api/auth/sms/send',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify({{phone,purpose:'bind_phone'}})}});
        const data=await res.json();
        if(!res.ok){{showMsg(data.message||'发送失败',true);sendBtn.disabled=false;return;}}
        showMsg('短信验证码已发送，10 分钟内有效。',false);
        if({}&&data.debug_code){{dbg.hidden=false;dbg.textContent='联调验证码：'+data.debug_code;}}
        let sec=Number(data.retry_after_sec||data.cooldown_sec||60);
        const timer=setInterval(()=>{{sec-=1;if(sec<=0){{clearInterval(timer);sendBtn.disabled=false;sendBtn.textContent='重新获取';}}else{{sendBtn.textContent=sec+'s';}}}},1000);
      }}catch(_){{showMsg('网络请求失败',true);sendBtn.disabled=false;}}
    }});
    document.getElementById('bind-phone-form')?.addEventListener('submit',async e=>{{
      e.preventDefault();
      const ticket=e.target.ticket.value;
      const phone=document.getElementById('bind-phone-input').value.trim();
      const code=document.getElementById('bind-code-input').value.trim();
      const res=await fetch('/api/auth/bind-phone',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify({{ticket,phone,code}})}});
      const data=await res.json();
      if(res.ok){{location.href=nextUrl;}}else{{showMsg(data.message||'绑定失败，请核对验证码',true);}}
    }});
  }})();
  </script>
</div></main>"#,
            escape_html(tk),
            encode_query_component(next),
            next,
            if debug_code { "true" } else { "false" }
        ));
        html.push_str(shell_end());
        return html;
    }

    html.push_str(&format!(
        r#"<p class="eyebrow">全端统一通行证 · 网页 / iOS / 安卓 / 平板 / 桌面</p>
  <h1>登录或注册 MBTI 账号</h1>
  <p>一个手机号通行全端，自动同步测评历史、关系簿、成长打卡与 Pro 使用权剩余天数。首次登录自动创建账号并可保留本机已有记录。</p>
  <div class="auth-tabs" role="tablist">
    <button type="button" class="auth-tab active" data-auth-tab="sms">手机号验证码</button>
    <button type="button" class="auth-tab" data-auth-tab="pwd">密码登录</button>
    <button type="button" class="auth-tab" data-auth-tab="email">邮箱登录</button>
  </div>
  <div id="auth-feedback" class="notice-banner" hidden></div>
  <div id="debug-code-box" class="code-hint-banner" hidden></div>

  <form id="sms-login-form" class="form-grid auth-panel" data-auth-panel="sms">
    <div class="form-field">
      <label for="sms-phone">手机号</label>
      <input id="sms-phone" name="phone" type="tel" required placeholder="输入 11 位手机号（新号自动注册）">
    </div>
    <div class="form-field">
      <label for="sms-code">短信验证码</label>
      <div class="sms-row">
        <input id="sms-code" name="code" inputmode="numeric" maxlength="6" required placeholder="6 位数字验证码">
        <button type="button" id="send-login-sms-btn">获取验证码</button>
      </div>
    </div>
    <button class="primary" type="submit">登录 / 注册</button>
    <p style="margin:2px 0 0;font-size:12.5px">登录即代表同意 <a href="/terms" style="color:var(--teal-dark)">《服务条款》</a> 与 <a href="/privacy" style="color:var(--teal-dark)">《隐私政策》</a>。</p>
  </form>

  <form id="pwd-login-form" class="form-grid auth-panel" data-auth-panel="pwd" hidden>
    <div class="form-field">
      <label for="pwd-identifier">手机号或已绑定邮箱</label>
      <input id="pwd-identifier" name="identifier" required placeholder="输入手机号或邮箱">
    </div>
    <div class="form-field">
      <label for="pwd-secret">登录密码</label>
      <input id="pwd-secret" name="password" type="password" required placeholder="请输入登录密码">
    </div>
    <button class="primary" type="submit">密码登录</button>
    <p style="margin:2px 0 0;font-size:12.5px">尚未设置密码？请先使用「手机号验证码」登录，再到「档案与同步」中设置密码。</p>
  </form>

  <form id="email-login-form" class="form-grid auth-panel" data-auth-panel="email" hidden>
    <div class="form-field">
      <label for="email-addr">邮箱地址</label>
      <input id="email-addr" name="email" type="email" required placeholder="name@example.com">
    </div>
    <div class="form-field">
      <label for="email-pwd">密码（可选，首次邮箱入口将引导绑定手机号）</label>
      <input id="email-pwd" name="password" type="password" placeholder="已绑邮箱可填密码，首次可留空">
    </div>
    <button class="primary" type="submit">继续并验证手机号</button>
    <p style="margin:2px 0 0;font-size:12.5px">为保障实名合规与多端找回，所有新邮箱登录均须绑定有效手机号后才能启用会话。</p>
  </form>

  <div class="auth-divider">或使用其他方式</div>
  <div class="hero-actions" style="justify-content:center">
    <button type="button" id="wechat-hint-btn">微信扫码登录（需绑手机号）</button>
    <a href="/">先以游客免费体验</a>
  </div>
  <script>
  (()=>{{
    const nextUrl={:?};
    const dbgOn={};
    const fb=document.getElementById('auth-feedback');
    const dbg=document.getElementById('debug-code-box');
    const showMsg=(msg,warn)=>{{fb.hidden=false;fb.textContent=msg;fb.className=warn?'notice-banner warn':'notice-banner';}};
    document.querySelectorAll('[data-auth-tab]').forEach(btn=>btn.addEventListener('click',()=>{{
      const target=btn.getAttribute('data-auth-tab');
      document.querySelectorAll('[data-auth-tab]').forEach(b=>b.classList.toggle('active',b===btn));
      document.querySelectorAll('[data-auth-panel]').forEach(p=>{{p.hidden=p.getAttribute('data-auth-panel')!==target;}});
    }}));
    const sendBtn=document.getElementById('send-login-sms-btn');
    sendBtn?.addEventListener('click',async()=>{{
      const phone=document.getElementById('sms-phone').value.trim();
      if(!phone){{showMsg('请先输入手机号',true);return;}}
      sendBtn.disabled=true;
      try{{
        const res=await fetch('/api/auth/sms/send',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify({{phone,purpose:'login'}})}});
        const data=await res.json();
        if(!res.ok){{showMsg(data.message||'验证码发送失败',true);sendBtn.disabled=false;return;}}
        showMsg('验证码已发送，请注意查收。',false);
        if(dbgOn&&data.debug_code){{dbg.hidden=false;dbg.textContent='测试环境验证码：'+data.debug_code;}}
        let sec=Number(data.retry_after_sec||data.cooldown_sec||60);
        const timer=setInterval(()=>{{sec-=1;if(sec<=0){{clearInterval(timer);sendBtn.disabled=false;sendBtn.textContent='重新获取';}}else{{sendBtn.textContent=sec+'s';}}}},1000);
      }}catch(_){{showMsg('网络请求失败，请检查连接',true);sendBtn.disabled=false;}}
    }});
    document.getElementById('sms-login-form')?.addEventListener('submit',async e=>{{
      e.preventDefault();
      const phone=document.getElementById('sms-phone').value.trim();
      const code=document.getElementById('sms-code').value.trim();
      const res=await fetch('/api/auth/login/sms',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify({{phone,code}})}});
      const data=await res.json();
      if(res.ok){{location.href=nextUrl;}}else{{showMsg(data.message||'登录失败，请核对验证码',true);}}
    }});
    document.getElementById('pwd-login-form')?.addEventListener('submit',async e=>{{
      e.preventDefault();
      const identifier=document.getElementById('pwd-identifier').value.trim();
      const password=document.getElementById('pwd-secret').value;
      const res=await fetch('/api/auth/login/password',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify({{identifier,password}})}});
      const data=await res.json();
      if(res.ok){{location.href=nextUrl;}}else{{showMsg(data.message||'账号或密码错误',true);}}
    }});
    document.getElementById('email-login-form')?.addEventListener('submit',async e=>{{
      e.preventDefault();
      const email=document.getElementById('email-addr').value.trim();
      const password=document.getElementById('email-pwd').value;
      const res=await fetch('/api/auth/email/start',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify({{email,password:password||''}})}});
      const data=await res.json();
      if(res.ok){{
        if(data.next_step==='bind_phone'&&data.ticket){{
          location.href='/auth?ticket='+encodeURIComponent(data.ticket)+'&next='+encodeURIComponent(nextUrl);
        }}else{{location.href=nextUrl;}}
      }}else{{showMsg(data.message||'邮箱验证失败',true);}}
    }});
    document.getElementById('wechat-hint-btn')?.addEventListener('click',()=>{{
      showMsg('微信开放平台扫码登录请在生产环境配置 MBTI_WECHAT_APP_ID 后使用；回调同样须通过手机号绑定校验。',true);
    }});
  }})();
  </script>
</div></main>"#,
        next,
        if debug_code { "true" } else { "false" }
    ));
    html.push_str(shell_end());
    html
}

pub fn render_accounts_page(
    snapshot: &AccountSnapshot,
    entitlement: &EntitlementSnapshot,
    notice: Option<&str>,
    error: Option<&str>,
) -> String {
    let is_pro = entitlement.tier == PlanTier::Pro;
    let mut html = shell_start("MBTI | 云端账号、跨端同步与本地档案", Some(entitlement));
    html.push_str(r#"<main class="content-page">
<section class="content-intro">
  <p class="eyebrow">跨端统一账号与数据主权</p>
  <h1>账号中心、跨端同步与本地档案</h1>
  <p>登录手机号账号即可在网页版、iOS、Android、平板和电脑端自动同步测评历史、亲友关系簿、团队工作区与 Pro 剩余天数；本地始终保留独立 SQLite 副本与永久免费 JSON 导出恢复。</p>
</section>"#);

    if let Some(msg) = notice {
        let (is_warn, label) = match msg {
            "renamed" => (false, "档案名称已更新。"),
            "deleted" => (false, "选定档案已安全删除。"),
            "restored" => (false, "JSON 备份已通过结构校验并成功导入！"),
            "synced" => (false, "✓ 已完成本地与云端双向增量同步！"),
            "pro_limit" => (
                true,
                "免费体验版支持维护 1 个独立档案（含无限次测评与永久免费 JSON 备份）。升级 Pro 可新建多个工作、生活或伴侣独立档案。",
            ),
            _ => (false, "操作已完成。"),
        };
        html.push_str(&format!(
            r#"<div class="notice-banner{}">{}</div>"#,
            if is_warn { " warn" } else { "" },
            label
        ));
    }
    if let Some(err) = error {
        let msg = match err {
            "invalid_backup" => "备份 JSON 格式无效或文件已损坏，未对现有数据做任何修改。",
            other => other,
        };
        html.push_str(&format!(
            r#"<div class="notice-banner warn">⚠ {}</div>"#,
            escape_html(msg)
        ));
    }

    if entitlement.cloud_linked {
        let phone = if entitlement.phone_masked.is_empty() {
            "已绑定手机号"
        } else {
            entitlement.phone_masked.as_str()
        };
        let email = if entitlement.email.is_empty() {
            "未绑定（可选）"
        } else {
            entitlement.email.as_str()
        };
        let pro_text = if is_pro {
            format!("Pro 有效（剩余 {} 天）", entitlement.remaining_days)
        } else {
            "免费体验版".to_string()
        };
        html.push_str(&format!(
            r#"<section class="cloud-account-card">
  <div style="display:flex;justify-content:space-between;align-items:center;gap:12px;flex-wrap:wrap">
    <div>
      <p class="eyebrow">云端账号已连接</p>
      <h2 style="margin:0">手机号：{}</h2>
    </div>
    <div class="hero-actions">
      <button type="button" class="primary" id="sync-now-btn">立即同步云端数据</button>
      <form method="post" action="/api/auth/logout" id="logout-form" style="margin:0"><button type="submit">退出登录</button></form>
    </div>
  </div>
  <div id="cloud-action-msg" class="notice-banner" hidden></div>
  <div class="cloud-meta-grid">
    <div class="cloud-meta-item"><small>账号 ID</small><b>{}</b></div>
    <div class="cloud-meta-item"><small>绑定手机号</small><b>{}</b></div>
    <div class="cloud-meta-item"><small>附加邮箱</small><b>{}</b></div>
    <div class="cloud-meta-item"><small>当前权益</small><b>{}</b></div>
  </div>
  <div class="form-row">
    <form id="bind-email-form" class="form-grid">
      <div class="form-field">
        <label for="extra-email-input">绑定 / 更换附加邮箱（可用于邮箱+密码登录）</label>
        <div class="sms-row">
          <input id="extra-email-input" name="email" type="email" required placeholder="name@example.com">
          <button type="submit">保存邮箱</button>
        </div>
      </div>
    </form>
    <form id="set-pwd-form" class="form-grid">
      <div class="form-field">
        <label for="new-pwd-input">设置或修改登录密码（需短信验证）</label>
        <div class="sms-row">
          <input id="new-pwd-input" name="new_password" type="password" minlength="8" required placeholder="至少 8 位密码">
          <button type="button" id="send-pwd-sms-btn">发验证短信</button>
        </div>
        <div class="sms-row" style="margin-top:6px">
          <input id="pwd-sms-code" name="code" inputmode="numeric" maxlength="6" required placeholder="6 位短信验证码">
          <button type="submit">确认设置密码</button>
        </div>
      </div>
    </form>
  </div>
  <details class="danger-zone">
    <summary>一键注销账号（永久清除云端记录并释放手机号）</summary>
    <p style="margin:8px 0;font-size:13px">注销后，当前账号下所有云端同步记录、会话与未到期 Pro 时长将不可恢复清除，且该手机号可重新注册全新账号。</p>
    <form id="delete-account-form" class="form-grid">
      <div class="form-row">
        <div class="form-field">
          <label for="del-sms-code">短信验证码</label>
          <div class="sms-row">
            <input id="del-sms-code" name="code" inputmode="numeric" maxlength="6" required placeholder="6 位验证码">
            <button type="button" id="send-del-sms-btn">获取验证码</button>
          </div>
        </div>
        <div class="form-field">
          <label for="del-confirm-phrase">确认口令（请输入：注销账号）</label>
          <input id="del-confirm-phrase" name="confirm_phrase" required placeholder="注销账号">
        </div>
      </div>
      <div><button type="submit" class="danger">确认永久注销账号</button></div>
    </form>
  </details>
  <script>
  (()=>{{
    const msgBox=document.getElementById('cloud-action-msg');
    const phone={:?};
    const show=(m,w)=>{{msgBox.hidden=false;msgBox.textContent=m;msgBox.className=w?'notice-banner warn':'notice-banner';}};
    document.getElementById('sync-now-btn')?.addEventListener('click',async()=>{{
      const r=await fetch('/api/sync/now',{{method:'POST'}});
      const d=await r.json();
      if(r.ok){{show(`✓ 同步完成（上传 ${{d.pushed_count||0}} 条，拉取 ${{d.pulled_count||0}} 条）`,false);}}
      else{{show(d.message||'同步失败',true);}}
    }});
    document.getElementById('logout-form')?.addEventListener('submit',async e=>{{
      e.preventDefault();
      await fetch('/api/auth/logout',{{method:'POST'}});
      location.href='/auth?notice=logged_out';
    }});
    document.getElementById('bind-email-form')?.addEventListener('submit',async e=>{{
      e.preventDefault();
      const email=document.getElementById('extra-email-input').value.trim();
      const r=await fetch('/api/auth/email/bind',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify({{email}})}});
      const d=await r.json();
      if(r.ok&&d.ok){{show('✓ 附加邮箱已绑定，刷新页面查看更新。',false);setTimeout(()=>location.reload(),700);}}
      else{{show(d.message||'邮箱绑定失败',true);}}
    }});
    const sendPurpose=async purpose=>{{
      const r=await fetch('/api/auth/sms/send',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify({{phone:'',use_session_phone:true,purpose}})}});
      const d=await r.json();
      if(r.ok){{show('验证码已发送至绑定手机。'+(d.debug_code?'（测试验证码：'+d.debug_code+'）':''),false);}}
      else{{show(d.message||'请重新登录后操作',true);}}
    }};
    document.getElementById('send-pwd-sms-btn')?.addEventListener('click',()=>sendPurpose('reset_pwd'));
    document.getElementById('set-pwd-form')?.addEventListener('submit',async e=>{{
      e.preventDefault();
      const new_password=document.getElementById('new-pwd-input').value;
      const code=document.getElementById('pwd-sms-code').value.trim();
      const r=await fetch('/api/auth/password/set',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify({{new_password,code}})}});
      const d=await r.json();
      if(r.ok&&d.ok){{show('✓ 登录密码已更新。',false);}}else{{show(d.message||'密码设置失败',true);}}
    }});
    document.getElementById('send-del-sms-btn')?.addEventListener('click',()=>sendPurpose('delete_account'));
    document.getElementById('delete-account-form')?.addEventListener('submit',async e=>{{
      e.preventDefault();
      const code=document.getElementById('del-sms-code').value.trim();
      const confirm_phrase=document.getElementById('del-confirm-phrase').value.trim();
      const r=await fetch('/api/auth/delete-account',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify({{code,confirm_phrase}})}});
      const d=await r.json();
      if(r.ok&&d.ok){{location.href='/auth?notice=deleted';}}else{{show(d.message||'注销验证未通过',true);}}
    }});
    void phone;
  }})();
  </script>
</section>"#,
            escape_html(phone),
            escape_html(if entitlement.user_id.is_empty() { "—" } else { entitlement.user_id.as_str() }),
            escape_html(phone),
            escape_html(email),
            escape_html(&pro_text),
            phone
        ));
    } else {
        html.push_str(
            r#"<section class="cloud-account-card">
  <div style="display:flex;justify-content:space-between;align-items:center;gap:14px;flex-wrap:wrap">
    <div>
      <p class="eyebrow">尚未登录云端账号（当前为本机游客模式）</p>
      <h2 style="margin:0">登录后全端互通测评记录、关系簿与 Pro 权益</h2>
      <p style="margin:6px 0 0">无需登录也可免费完成 40 题探索与全量 JSON 备份；登录后本机游客数据可无损合并入个人账号。</p>
    </div>
    <div class="hero-actions">
      <a class="primary" href="/auth?next=/accounts">手机号登录 / 注册 →</a>
      <a href="/pro">查看 Pro 权益</a>
    </div>
  </div>
</section>"#,
        );
    }

    html.push_str(r#"<div class="report-grid"><article class="card"><h2>已有本地档案</h2><div class="form-grid">"#);
    let can_delete = snapshot.accounts.len() > 1;
    for acc in &snapshot.accounts {
        let active = acc.id == snapshot.active.id;
        html.push_str(&format!(
            r#"<div class="trait-box" style="{}">
  <div style="display:flex;justify-content:space-between;align-items:center;gap:8px">
    <b>{} {}</b>
    <span class="tier-pill {}">{}</span>
  </div>"#,
            if active {
                "border-color:var(--teal);background:#edf7f4"
            } else {
                ""
            },
            escape_html(&acc.display_name),
            if active { "（当前使用中）" } else { "" },
            if active { "tier-pro" } else { "tier-smooth" },
            if active { "当前" } else { "独立档案" }
        ));
        if active {
            html.push_str(&format!(
                r#"<form method="post" action="/accounts/rename" style="display:flex;gap:8px;margin-top:10px">
  <input type="hidden" name="account_id" value="{}">
  <input name="display_name" maxlength="24" value="{}" style="flex:1;min-height:38px;padding:6px 10px;border:1px solid var(--line);border-radius:8px">
  <button type="submit">重命名</button>
</form>"#,
                escape_html(&acc.id),
                escape_html(&acc.display_name)
            ));
        } else {
            html.push_str(&format!(
                r#"<div style="display:flex;gap:8px;margin-top:10px">
  <form method="post" action="/accounts/switch" style="margin:0"><input type="hidden" name="account_id" value="{}"><button class="primary" type="submit">切换到此档案</button></form>"#,
                escape_html(&acc.id)
            ));
            if can_delete {
                html.push_str(&format!(
                    r#"<form method="post" action="/accounts/delete" style="margin:0"><input type="hidden" name="account_id" value="{}"><button type="submit">删除</button></form>"#,
                    escape_html(&acc.id)
                ));
            }
            html.push_str("</div>");
        }
        html.push_str("</div>");
    }
    html.push_str(
        r#"</div></article>
<article class="card">
  <h2>新建独立本地档案</h2>
  <p>适合分别追踪「工作状态」「生活状态」或为伴侣、家人建立独立测评与成长空间。</p>"#,
    );
    if is_pro || snapshot.accounts.len() < FREE_ACCOUNT_LIMIT {
        html.push_str(
            r#"<form class="form-grid" method="post" action="/accounts/create">
    <div class="form-field">
      <label for="new-acc-name">档案名称</label>
      <input id="new-acc-name" name="display_name" maxlength="24" required placeholder="例如：工作人格档案">
    </div>
    <button class="primary" type="submit">创建并立即切换</button>
  </form>"#,
        );
    } else {
        html.push_str(&pro_lock_card(
            FeatureGate::MultiProfiles,
            entitlement,
            "/accounts",
        ));
    }
    html.push_str(
        r#"<hr style="margin:22px 0;border:0;border-top:1px solid var(--line)">
  <h2>全量 JSON 备份导出与校验恢复（永久免费）</h2>
  <p>更换设备或重装前可一键导出全部档案、测评、关系簿、团队、打卡与观察日记为 JSON；导入时严格校验字段白名单，损坏 JSON 不会影响当前数据。</p>
  <div class="hero-actions" style="margin:12px 0">
    <a class="primary" href="/accounts/backup.json" download>下载全量备份 (.json)</a>
  </div>
  <form class="form-grid" method="post" action="/accounts/restore">
    <div class="form-field">
      <label for="web-backup-file">从本地选择备份文件（.json）自动填入</label>
      <input id="web-backup-file" type="file" accept=".json,application/json">
    </div>
    <div class="form-field">
      <label for="backup-json">或粘贴备份 JSON 内容导入恢复</label>
      <textarea id="backup-json" name="backup_json" required placeholder='{"format":"mbti-local-backup", ...}'></textarea>
    </div>
    <button type="submit">校验并安全导入恢复</button>
  </form>
  <script>document.getElementById('web-backup-file')?.addEventListener('change',e=>{const f=e.target.files?.[0];if(!f)return;const r=new FileReader();r.onload=()=>{const ta=document.getElementById('backup-json');if(ta)ta.value=String(r.result||'');};r.readAsText(f);});</script>
</article></div></main>"#,
    );
    html.push_str(shell_end());
    html
}

pub fn render_types_page(entitlement: &EntitlementSnapshot) -> String {
    let mut html = shell_start("MBTI | 16 型人格深度百科图鉴", Some(entitlement));
    html.push_str(r#"<main class="content-page">
<section class="editorial-hero">
  <div>
    <p class="eyebrow">16 型人格深度百科</p>
    <h1>16 种理解世界与创造价值的方式</h1>
    <p>每种人格均含完整荣格八维与 5–8 阴影栈、Loop/Grip 脱困手册、84+ 细分职业适配与避坑、6 位名人风格解构、6 大逐型定制生活专栏与全 16 型分层关系榜。</p>
    <div class="hero-actions">
      <a class="primary" href="/#length">测测我的类型</a>
      <a href="/compare">12 组易混类型辨析</a>
      <a href="/careers">84+ 细分职业库</a>
    </div>
  </div>
  <div class="atlas-board" role="img" aria-label="16 型原创动物化身图谱"></div>
</section>
<div class="badge-row" id="role-filter-bar" style="margin:16px 0 18px">
  <button type="button" class="type-chip primary" data-role-filter="all">全部 16 型</button>
  <button type="button" class="type-chip analysts" data-role-filter="analysts">分析家 NT</button>
  <button type="button" class="type-chip diplomats" data-role-filter="diplomats">外交家 NF</button>
  <button type="button" class="type-chip sentinels" data-role-filter="sentinels">守卫者 SJ</button>
  <button type="button" class="type-chip explorers" data-role-filter="explorers">探险家 SP</button>
</div>
<section class="type-catalog">"#);
    for kind in PERSONALITY_KINDS {
        let p = profile_for(kind);
        html.push_str(&format!(
            r#"<a class="type-tile {}" data-role="{}" href="/type/{kind}">
  <img src="{}" alt="{kind} {}" style="width:100%;aspect-ratio:1;border-radius:18px;object-fit:cover">
  <div>
    <span>{} · {}</span>
    <h3>{kind} · {}</h3>
    <p>{}</p>
    <b>进入 {kind} 深度主页 <i>→</i></b>
  </div>
</a>"#,
            role_class(kind),
            role_class(kind),
            avatar_url(kind),
            escape_html(p.avatar_name),
            escape_html(p.role),
            escape_html(p.avatar_name),
            escape_html(p.name),
            escape_html(p.tagline)
        ));
    }
    html.push_str(r#"</section><script>document.querySelectorAll('[data-role-filter]').forEach(btn=>btn.addEventListener('click',()=>{const r=btn.dataset.roleFilter;document.querySelectorAll('[data-role-filter]').forEach(b=>b.classList.toggle('primary',b===btn));document.querySelectorAll('.type-tile').forEach(card=>{card.style.display=(r==='all'||card.dataset.role===r)?'':'none';});}));</script></main>"#);
    html.push_str(shell_end());
    html
}

pub fn render_type_page(
    kind: &str,
    topic: Option<&str>,
    entitlement: &EntitlementSnapshot,
) -> String {
    let is_pro = entitlement.tier == PlanTier::Pro;
    let p = profile_for(kind);
    let mut html = shell_start(
        &format!(
            "{} {} | {}",
            kind,
            p.name,
            topic.map(topic_label).unwrap_or("深度心理百科")
        ),
        Some(entitlement),
    );
    html.push_str(&format!(
        r#"<main class="type-page {}">
<section class="type-hero">
  <div class="type-hero-copy">
    <p class="eyebrow">{} · {}</p>
    <h1>{kind}<span>{}</span></h1>
    <p class="hero-lead">{}</p>
    <div class="trait-letter-row">
      <span><b>{}</b>主导</span>
      <span><b>{}</b>辅助</span>
      <span><b>{}</b>第三</span>
      <span><b>{}</b>劣势</span>
    </div>
  </div>
  <div class="type-character">
    <img class="atlas-hero" src="{}" alt="{kind} {}">
    <span>{} · {}</span>
  </div>
</section>
<nav class="topic-nav">
  <a class="{}" href="/type/{kind}">总览百科</a>"#,
        role_class(kind),
        escape_html(p.role),
        escape_html(p.avatar_name),
        escape_html(p.name),
        escape_html(p.tagline),
        escape_html(
            p.functions_conscious[0]
                .split_whitespace()
                .next()
                .unwrap_or("")
        ),
        escape_html(
            p.functions_conscious[1]
                .split_whitespace()
                .next()
                .unwrap_or("")
        ),
        escape_html(
            p.functions_conscious[2]
                .split_whitespace()
                .next()
                .unwrap_or("")
        ),
        escape_html(
            p.functions_conscious[3]
                .split_whitespace()
                .next()
                .unwrap_or("")
        ),
        avatar_url(kind),
        escape_html(p.avatar_name),
        escape_html(p.avatar_name),
        escape_html(p.avatar_story),
        if topic.is_none() { "active" } else { "" }
    ));
    for domain in TopicDomain::ALL {
        let active = if topic == Some(domain.slug()) {
            "active"
        } else {
            ""
        };
        html.push_str(&format!(
            r#"<a class="{active}" href="/type/{kind}/{}">{} {}</a>"#,
            domain.slug(),
            domain.icon(),
            domain.label()
        ));
    }
    html.push_str(&format!(
        r#"<a href="/careers?kind={kind}">适配职业</a><a href="/journal?kind={kind}">30/90 天打卡</a></nav>"#
    ));

    if let Some(domain) = topic.and_then(TopicDomain::parse) {
        let content = topic_content(kind, domain);
        html.push_str(&format!(
            r#"<section class="topic-story">
  <header>
    <p class="eyebrow">{} · {} 专属深度专栏</p>
    <h2>{} {}</h2>
    <p class="lead">{}</p>
  </header>
  <div class="topic-sections">"#,
            kind,
            domain.label(),
            kind,
            domain.label(),
            escape_html(content.lead)
        ));
        let visible_count = if is_pro { 6 } else { 2 };
        for (idx, sec) in content.sections.iter().take(visible_count).enumerate() {
            html.push_str(&format!(
                r#"<article>
  <span>SECTION 0{}</span>
  <h3>{}</h3>
  <p>{}</p>
  <ul class="clean-list">{}</ul>
</article>"#,
                idx + 1,
                escape_html(sec.title),
                escape_html(sec.analysis),
                sec.actions
                    .iter()
                    .map(|a| format!("<li>{}</li>", escape_html(a)))
                    .collect::<String>()
            ));
        }
        html.push_str("</div>");
        if !is_pro {
            html.push_str(&pro_lock_card(
                FeatureGate::FullTopicGuides,
                entitlement,
                &format!("/type/{kind}/{}", domain.slug()),
            ));
        }
        html.push_str(&format!(
            r#"<div class="action-panel">
  <div>
    <p class="eyebrow">行动落实建议</p>
    <h2>把 {kind} 的{}洞察落进日常微实验</h2>
    <p>前往成长打卡台直接勾选 30/90 天任务并记录高能/消耗观察日记。</p>
  </div>
  <a href="/journal?kind={kind}">前往 {kind} 打卡台 →</a>
</div></section>"#,
            domain.label()
        ));
    } else {
        let career_prof = career_profile_for(kind);
        let rec_jobs = recommended_careers_for(kind);
        let ranked = ranked_compatibility_groups(kind);

        html.push_str(&format!(
            r#"<section class="story-grid">
  <article class="story-card story-lead">
    <p class="eyebrow">核心人格画像</p>
    <h2>深度核心画像</h2>
    <p>{}</p>
    <blockquote>「{}」</blockquote>
  </article>
  <article class="story-card"><span class="card-index">01</span><h3>内在驱动力与决策链</h3><p><b>深层渴望：</b>{}</p><p><b>决策机制：</b>{}</p></article>
  <article class="story-card"><span class="card-index">02</span><h3>别人眼中 vs 真实的你</h3><p><b>外在印象：</b>{}</p><p><b>内在真实：</b>{}</p></article>
  <article class="story-card"><span class="card-index">03</span><h3>五大深度优势</h3><ul class="clean-list">{}</ul></article>
  <article class="story-card"><span class="card-index">04</span><h3>五大常见盲点与修正</h3><ul class="clean-list">{}</ul></article>
  <article class="story-card wide"><span class="card-index">05</span><h3>荣格八维认知全栈（主 4 + 阴影 4）</h3>
    <div class="narrative-columns">
      <div><h3>意识主栈 1–4</h3><ul class="clean-list">{}</ul></div>
      <div><h3>阴影栈 5–8</h3>{}</div>
    </div>
  </article>
  <article class="story-card wide"><span class="card-index">06</span><h3>Loop 内耗与 Grip 高压脱困</h3>
    {}
  </article>
  <article class="story-card wide"><span class="card-index">07</span><h3>职业战略、适配细分岗位与避坑预警</h3>
    <p>{}</p>
    <div class="badge-row" style="margin:10px 0 14px">{}</div>
    <p><b>沟通口诀：</b>{} · <b>团队定位：</b>{}</p>
    {}
    <div class="hero-actions" style="margin-top:14px">
      <a class="primary" href="/type/{kind}/career">阅读 {kind} 完整职业与面试专栏 →</a>
      <a href="/careers?kind={kind}">浏览 {kind} 适配岗位说明书</a>
    </div>
  </article>
  <article class="story-card wide"><span class="card-index">08</span><h3>古今中外代表人物解构</h3>
    <div class="famous-grid">{}</div>
  </article>
</section>"#,
            escape_html(p.core_summary),
            escape_html(p.tagline),
            escape_html(p.inner_motivation),
            escape_html(p.decision_mechanism),
            escape_html(p.public_vs_private.0),
            escape_html(p.public_vs_private.1),
            p.strengths
                .iter()
                .map(|s| format!("<li><b>{}</b>：{}（{}）</li>", escape_html(s.title), escape_html(s.scene), escape_html(s.guidance)))
                .collect::<String>(),
            p.blindspots
                .iter()
                .map(|b| format!("<li><b>{}</b>：{}（修正：{}）</li>", escape_html(b.title), escape_html(b.scene), escape_html(b.guidance)))
                .collect::<String>(),
            p.functions_conscious
                .iter()
                .enumerate()
                .map(|(i, f)| format!("<li><b>{}</b>：{}</li>", ["主导", "辅助", "第三", "劣势"][i], escape_html(f)))
                .collect::<String>(),
            if is_pro {
                format!(
                    r#"<ul class="clean-list">{}</ul><p style="margin-top:10px;font-size:13px">{}</p>"#,
                    p.functions_shadow
                        .iter()
                        .enumerate()
                        .map(|(i, f)| format!("<li><b>{}</b>：{}</li>", ["5 对立", "6 批评", "7 盲点", "8 魔鬼"][i], escape_html(f)))
                        .collect::<String>(),
                    escape_html(p.shadow_summary)
                )
            } else {
                pro_lock_card(FeatureGate::FacetsAndCognitive, entitlement, &format!("/type/{kind}"))
            },
            if is_pro {
                format!(
                    r#"<div class="loop-grip-grid">
      <section class="loop-card"><h3>{}</h3><p>{}</p><p><b>诱因：</b>{}</p><ul class="clean-list">{}</ul></section>
      <section class="grip-card"><h3>{}</h3><p>{}</p><p><b>诱因：</b>{}</p><ul class="clean-list">{}</ul></section>
    </div>"#,
                    escape_html(p.loop_pattern.name),
                    escape_html(p.loop_pattern.symptoms),
                    escape_html(p.loop_pattern.triggers),
                    p.loop_pattern.recovery.iter().map(|r| format!("<li>{}</li>", escape_html(r))).collect::<String>(),
                    escape_html(p.grip_pattern.name),
                    escape_html(p.grip_pattern.symptoms),
                    escape_html(p.grip_pattern.triggers),
                    p.grip_pattern.recovery.iter().map(|r| format!("<li>{}</li>", escape_html(r))).collect::<String>(),
                )
            } else {
                pro_lock_card(FeatureGate::FacetsAndCognitive, entitlement, &format!("/type/{kind}"))
            },
            escape_html(career_prof.mission_statement),
            rec_jobs
                .iter()
                .map(|j| format!(r#"<a class="type-chip {}" href="/careers/{}">{} →</a>"#, role_class(kind), j.slug, escape_html(j.title)))
                .collect::<String>(),
            escape_html(p.communication.motto),
            escape_html(p.workplace_role),
            if is_pro {
                format!(
                    r#"<div class="deep-grid" style="margin:14px 0">
      <section><h3>理想环境标尺</h3><ul class="clean-list"><li><b>协作密度：</b>{}</li><li><b>自主度：</b>{}</li><li><b>反馈周期：</b>{}</li></ul></section>
      <section><h3>高消耗避坑方向</h3><ul class="clean-list">{}</ul></section>
    </div>"#,
                    escape_html(career_prof.ideal_work_env.collaboration_density),
                    escape_html(career_prof.ideal_work_env.autonomy_need),
                    escape_html(career_prof.ideal_work_env.feedback_cycle),
                    career_prof
                        .pitfall_careers
                        .iter()
                        .map(|pit| format!("<li><b>{}</b>：{}</li>", escape_html(pit.title), escape_html(pit.why_draining)))
                        .collect::<String>(),
                )
            } else {
                pro_lock_card(FeatureGate::CareerExplorer, entitlement, &format!("/type/{kind}"))
            },
            p.famous_figures
                .iter()
                .map(|f| format!(r#"<div class="famous-card"><b>{}</b><small>{}</small><p>{}</p></div>"#, escape_html(f.name), escape_html(f.domain), escape_html(f.analysis)))
                .collect::<String>(),
        ));

        html.push_str(r#"<section class="domain-grid"><div class="content-intro"><h2>进入六大深度生活专栏</h2></div><div class="domain-links">"#);
        for d in TopicDomain::ALL {
            let tc = topic_content(kind, d);
            html.push_str(&format!(
                r#"<a href="/type/{kind}/{}"><i>{}</i><span>{}</span><h3>{}</h3><p>{}</p><b>阅读 6 节专栏 →</b></a>"#,
                d.slug(),
                d.icon(),
                kind,
                d.label(),
                escape_html(tc.lead)
            ));
        }
        html.push_str("</div></section>");

        html.push_str(r#"<section class="pair-strip"><div><p class="eyebrow">16 型分层关系</p><h2>分层关系协调榜单</h2><p>点击任意类型查看双向交流剧本、误解翻译对照与五大场景相处法则。</p></div><div class="ranked-groups">"#);
        for g in &ranked {
            html.push_str(&format!(
                r#"<div class="ranked-group"><h3>{}</h3><p>{}</p><div class="ranked-items">"#,
                g.title, g.subtitle
            ));
            for item in &g.items {
                html.push_str(&format!(
                    r#"<a href="/compatibility/{kind}/{}"><b>{} · {}</b><strong>{} 分</strong><small>{}</small></a>"#,
                    item.partner_kind,
                    item.partner_kind,
                    escape_html(item.partner_name),
                    item.overall_score,
                    escape_html(item.relation_label)
                ));
            }
            html.push_str("</div></div>");
        }
        html.push_str("</div></section>");
    }

    html.push_str("</main>");
    html.push_str(shell_end());
    html
}

pub fn render_careers_page(
    category: Option<&str>,
    kind: Option<&str>,
    query: Option<&str>,
    snapshot: Option<&AccountSnapshot>,
    entitlement: &EntitlementSnapshot,
) -> String {
    let entries = filter_careers(category, kind, query);
    let user_kind = snapshot
        .and_then(|s| s.best.as_ref())
        .map(|b| b.kind.as_str());
    let mut html = shell_start("MBTI | 84+ 细分职业探索库与求职规划", Some(entitlement));
    let active_cat = category.unwrap_or("all");
    let kind_q = kind
        .filter(|s| !s.trim().is_empty())
        .map(|k| format!("&kind={}", encode_query_component(k)))
        .unwrap_or_default();
    let search_q = query
        .filter(|s| !s.trim().is_empty())
        .map(|q| format!("&q={}", encode_query_component(q)))
        .unwrap_or_default();
    html.push_str(&format!(
        r#"<main class="content-page">
<section class="content-intro">
  <p class="eyebrow">细分职业探索 · 覆盖 {} 个真实岗位</p>
  <h1>细分职业探索库</h1>
  <p>覆盖 10 大行业、{} 个真实细分岗位。每个职业均拆解一周真实工作日常、核心认知适配、双通道晋升、消耗雷区与入门硬技能。</p>
</section>
<div class="cat-pills" aria-label="行业快捷筛选"><a class="{}" href="/careers?category=all{kind_q}{search_q}">全部行业</a>"#,
        all_careers().len(),
        all_careers().len(),
        if active_cat == "all" || active_cat.is_empty() { "active" } else { "" }
    ));
    for cat in CAREER_CATEGORIES {
        html.push_str(&format!(
            r#"<a class="{}" href="/careers?category={}{kind_q}{search_q}">{}</a>"#,
            if active_cat == cat.slug { "active" } else { "" },
            cat.slug,
            cat.label
        ));
    }
    html.push_str(
        r#"</div>
<form class="filter-bar" method="get" action="/careers">
  <select name="category" aria-label="按行业筛选"><option value="all">全部 10 大行业</option>"#,
    );
    for cat in CAREER_CATEGORIES {
        let sel = if category == Some(cat.slug) {
            " selected"
        } else {
            ""
        };
        html.push_str(&format!(
            r#"<option value="{}"{sel}>{}</option>"#,
            cat.slug, cat.label
        ));
    }
    html.push_str(r#"</select><select name="kind" aria-label="按人格筛选"><option value="">全部 16 型人格</option>"#);
    for k in PERSONALITY_KINDS {
        let sel = if kind.map(|v| v.eq_ignore_ascii_case(k)).unwrap_or(false) {
            " selected"
        } else {
            ""
        };
        html.push_str(&format!(
            r#"<option value="{k}"{sel}>{k} · {}</option>"#,
            profile_for(k).name
        ));
    }
    html.push_str(&format!(
        r#"</select><input type="search" name="q" value="{}" placeholder="搜索岗位名、技能或关键词…">
  <button class="primary" type="submit">筛选岗位</button>
  <a href="/careers" style="font-size:13px;color:var(--teal-dark);font-weight:800">重置</a>
</form>"#,
        escape_html(query.unwrap_or_default())
    ));

    if let Some(uk) = user_kind {
        html.push_str(&format!(
            r#"<div class="notice-banner">当前档案已测人格：<b>{uk}</b> · <a href="/careers?kind={uk}" style="text-decoration:underline">只看最适配 {uk} 的岗位</a> · <a href="/type/{uk}/career" style="text-decoration:underline">查看 {uk} 避坑与面试战略</a></div>"#
        ));
    }

    html.push_str(&format!(
        r#"<p style="margin-bottom:14px;font-weight:800">共匹配到 {} 个细分职业</p>{}<section class="career-grid">"#,
        entries.len(),
        if entries.is_empty() {
            r#"<div class="notice-banner warn">当前筛选条件下暂无匹配岗位，可点击上方行业标签或右侧「重置」恢复全量列表。</div>"#
        } else {
            ""
        }
    ));
    for entry in entries {
        html.push_str(&format!(
            r#"<a class="career-card" href="/careers/{}">
  <header><h3>{}</h3><span class="cat-tag">{}</span></header>
  <p style="margin:0;font-size:13.5px">{}</p>
  <div class="badge-row">{}</div>
</a>"#,
            entry.slug,
            escape_html(entry.title),
            category_label(entry.category),
            escape_html(entry.one_liner),
            entry
                .best_types
                .iter()
                .map(|t| format!(r#"<span class="type-chip {}">{t}</span>"#, role_class(t)))
                .collect::<String>()
        ));
    }
    html.push_str("</section></main>");
    html.push_str(shell_end());
    html
}

pub fn render_career_detail_page(
    entry: &CareerEntry,
    snapshot: Option<&AccountSnapshot>,
    entitlement: &EntitlementSnapshot,
) -> String {
    let is_pro = entitlement.tier == PlanTier::Pro;
    let user_kind = snapshot
        .and_then(|s| s.best.as_ref())
        .map(|b| b.kind.as_str());
    let mut html = shell_start(
        &format!("{} | MBTI 职业说明书", entry.title),
        Some(entitlement),
    );
    html.push_str(&format!(
        r#"<main class="content-page">
<p style="margin-bottom:10px"><a href="/careers" style="color:var(--teal-dark);font-weight:850">← 返回 84+ 细分职业库</a></p>
<section class="card">
  <span class="tier-pill tier-smooth">{}</span>
  <h1 style="margin:12px 0;font-size:clamp(2rem,4vw,3.2rem)">{}</h1>
  <p class="lead">{}</p>
  <div class="badge-row" style="margin-top:12px">
    <span style="font-size:12px;font-weight:800;color:var(--muted)">核心适配：</span>{}
    <span style="font-size:12px;font-weight:800;color:var(--muted);margin-left:8px">潜力跨界：</span>{}
  </div>
</section>"#,
        category_label(entry.category),
        escape_html(entry.title),
        escape_html(entry.one_liner),
        entry
            .best_types
            .iter()
            .map(|t| format!(r#"<a class="type-chip {}" href="/type/{t}/career">{t}</a>"#, role_class(t)))
            .collect::<String>(),
        entry
            .secondary_types
            .iter()
            .map(|t| format!(r#"<a class="type-chip" href="/type/{t}/career">{t}</a>"#))
            .collect::<String>(),
    ));

    if let Some(uk) = user_kind {
        let fit = career_fit_for_type(entry, uk);
        html.push_str(&format!(
            r#"<section class="card accent" style="margin-top:16px">
  <div style="display:flex;justify-content:space-between;align-items:center;gap:12px;flex-wrap:wrap">
    <h2>与你的已测人格（{uk}）适配度评估</h2>
    <span class="tier-pill tier-pro">{} · {} 分</span>
  </div>
  <p>{}</p>
  <div class="deep-grid">
    <section><h3>你在该岗位的发力优势</h3><p>{}</p></section>
    <section><h3>需提前布局的风险与重构</h3><p>{}</p></section>
  </div>
</section>"#,
            fit.level_label,
            fit.score,
            escape_html(&fit.summary),
            escape_html(&fit.strengths_in_role),
            escape_html(&fit.watchouts_in_role)
        ));
    }

    if is_pro {
        html.push_str(&format!(
            r#"<section class="report-grid" style="margin-top:16px">
  <article class="card"><h3>典型一周真实工作日常</h3><p>{}</p></article>
  <article class="card"><h3>核心认知适配原理</h3><p>{}</p></article>
  <article class="card"><h3>专家线 / 管理线双通道发展</h3><p>{}</p></article>
  <article class="card"><h3>岗位高频消耗与劝退雷区</h3><p>{}</p></article>
  <article class="card wide"><h3>入门门槛、核心硬技能与作品集验证点</h3><p>{}</p></article>
</section>"#,
            escape_html(entry.daily_reality),
            escape_html(entry.cognitive_fit),
            escape_html(entry.growth_tracks),
            escape_html(entry.energy_drains),
            escape_html(entry.entry_and_skills)
        ));
    } else {
        html.push_str(&pro_lock_card(
            FeatureGate::CareerExplorer,
            entitlement,
            &format!("/careers/{}", entry.slug),
        ));
    }

    html.push_str("</main>");
    html.push_str(shell_end());
    html
}

pub fn render_compatibility_landing(
    snapshot: Option<&AccountSnapshot>,
    entitlement: &EntitlementSnapshot,
) -> String {
    let default_left = snapshot
        .and_then(|s| s.best.as_ref())
        .map(|b| b.kind.as_str())
        .unwrap_or("INTP");
    let mut html = shell_start(
        "MBTI | 16×16 荣格关系动力学与交流配合引擎",
        Some(entitlement),
    );
    html.push_str(r#"<main class="content-page">
<section class="pair-hero">
  <div>
    <p class="eyebrow">256 组型间关系引擎</p>
    <h1>不同性格之间是协调还是碰撞？怎么交流配合？</h1>
    <p>基于荣格 16 类型间认知交互模型，为全部 256 组双向组合给出明确 5 档协调度定级、A→B 与 B→A 双向交流手册、高频误解翻译对照、职场分工配合、五大场景相处法则与冲突修复剧本。</p>
    <div class="hero-actions">
      <a class="primary" href="/circle">管理我的亲友/同事关系簿</a>
      <a href="/team">打开 2–8 人团队动力学分析仪</a>
    </div>
  </div>
  <div class="orbit-demo"><span>INTP</span><i>×</i><span>ENTJ</span></div>
</section>
<section class="pair-builder">
  <h2>选择任意两种人格生成深度关系报告</h2>
  <form id="web-pair-form">
    <label>A 方人格<select id="pair-left">"#);
    for k in PERSONALITY_KINDS {
        let sel = if k == default_left { " selected" } else { "" };
        html.push_str(&format!(
            r#"<option value="{k}"{sel}>{k} · {}</option>"#,
            profile_for(k).name
        ));
    }
    html.push_str(r#"</select></label><span>×</span><label>B 方人格<select id="pair-right">"#);
    for k in PERSONALITY_KINDS {
        let sel = if k == "ENTJ" { " selected" } else { "" };
        html.push_str(&format!(
            r#"<option value="{k}"{sel}>{k} · {}</option>"#,
            profile_for(k).name
        ));
    }
    html.push_str(r#"</select></label><button class="primary" type="submit">生成 256 组深度关系指南</button></form>
  <script>document.getElementById('web-pair-form').addEventListener('submit',e=>{e.preventDefault();location.href='/compatibility/'+document.getElementById('pair-left').value+'/'+document.getElementById('pair-right').value;});</script>
</section>
<section class="featured-pairs">"#);
    for (l, r, desc) in [
        ("INTP", "ENTJ", "黄金影子互补 · 思考深度 × 推进执行"),
        ("INFJ", "ENFP", "黄金影子互补 · 静水洞察 × 热情破圈"),
        ("INTJ", "ENTP", "黄金影子互补 · 战略收敛 × 发散破局"),
        ("ISTJ", "ESFP", "对偶全互补 · 严谨秩序 × 当下鲜活"),
        ("ISFJ", "ENTP", "高张力对照 · 细致照料 × 颠覆创新"),
        ("INTJ", "ESFJ", "对立碰撞镜子 · 冷静战略 × 热络人情"),
    ] {
        let pair = analyze_pair(l, r);
        html.push_str(&format!(
            r#"<a href="/compatibility/{l}/{r}"><b>{l} × {r}</b><span>{desc}</span><i>{} · {} 分 →</i></a>"#,
            pair.harmony_tier.badge(),
            pair.scores.overall
        ));
    }
    html.push_str("</section></main>");
    html.push_str(shell_end());
    html
}

pub fn render_compatibility_page(
    left: &str,
    right: &str,
    entitlement: &EntitlementSnapshot,
) -> String {
    let is_pro = entitlement.tier == PlanTier::Pro;
    let pair = analyze_pair(left, right);
    let lp = profile_for(left);
    let rp = profile_for(right);
    let mut html = shell_start(
        &format!("{left} × {right} | 关系协调度、双向交流与相处指南"),
        Some(entitlement),
    );
    let swap_link = if left != right {
        format!(
            r#"<a href="/compatibility/{right}/{left}" style="font-size:12px;color:var(--teal-dark);font-weight:900">⇄ 互换视角（{right} × {left}）</a> · "#
        )
    } else {
        String::new()
    };
    html.push_str(&format!(
        r#"<main class="pair-report">
<section class="pair-report-hero">
  <a class="pair-character {}" href="/type/{left}">
    <img src="{}" alt="{left}" style="width:170px;height:170px;border-radius:50%;object-fit:cover;border:5px solid rgba(255,255,255,.85)">
    <span>{left}</span><h2>{}</h2>
  </a>
  <div class="pair-score">
    <span class="tier-pill {}">{}</span>
    <h1>{left} <i>×</i> {right}</h1>
    <strong>{}</strong>
    <span>{} · 对称综合协调度</span>
    <div style="margin-top:12px">{swap_link}<a href="/compare/{left}/{right}" style="font-size:12px;color:var(--teal-dark);font-weight:900">并排对比差异</a></div>
  </div>
  <a class="pair-character {}" href="/type/{right}">
    <img src="{}" alt="{right}" style="width:170px;height:170px;border-radius:50%;object-fit:cover;border:5px solid rgba(255,255,255,.85)">
    <span>{right}</span><h2>{}</h2>
  </a>
</section>

<section class="pair-summary">
  <p class="eyebrow">型间认知定级</p>
  <h2>{}</h2>
  <p>{}</p>
  <p class="quote-note">{}</p>
</section>

<section class="pair-metrics">"#,
        role_class(left),
        avatar_url(left),
        escape_html(lp.name),
        pair.harmony_tier.css_class(),
        pair.harmony_tier.badge(),
        pair.scores.overall,
        pair.relation_kind.label(),
        role_class(right),
        avatar_url(right),
        escape_html(rp.name),
        pair.harmony_tier.badge(),
        escape_html(&pair.summary),
        escape_html(&pair.cognitive_bridge),
    ));

    for (label, hint, val) in [
        (
            "沟通理解度",
            "双方默认语言与信息入口的顺畅程度",
            pair.scores.conversation,
        ),
        (
            "价值观协同",
            "决策原则与情感期待的共识基础",
            pair.scores.values,
        ),
        (
            "日常节奏匹配",
            "作息、规划、收口与弹性的生活摩擦度",
            pair.scores.daily,
        ),
        (
            "能力互补潜力",
            "双方认知盲区互相托举的拼图完整度",
            pair.scores.complement,
        ),
        (
            "冲突修复效率",
            "产生摩擦后降级理解与重建信任的难易度",
            pair.scores.repair,
        ),
    ] {
        html.push_str(&format!(
            r#"<div class="pair-metric"><div><b>{label}</b><span>{hint}</span><strong>{val}</strong></div><i><u style="width:{val}%"></u></i></div>"#
        ));
    }
    html.push_str("</section>");

    // Why harmonious vs why friction
    html.push_str(&format!(
        r#"<section class="report-grid" style="margin-top:20px">
  <article class="card"><h2>为什么容易协调与互相吸引</h2><ul>{}</ul></article>
  <article class="card"><h2>为什么容易不协调与踩雷</h2><ul>{}</ul></article>
</section>"#,
        pair.why_harmonious
            .iter()
            .map(|s| format!("<li>{}</li>", escape_html(s)))
            .collect::<String>(),
        pair.why_friction
            .iter()
            .map(|s| format!("<li>{}</li>", escape_html(s)))
            .collect::<String>()
    ));

    if is_pro {
        // Bidirectional communication
        html.push_str(&format!(
            r#"<section class="card" style="margin-top:20px">
  <h2>双向交流手册（精准区分说话方向）</h2>
  <div class="comm-split">
    <div class="comm-card">
      <h3>{} 跟 {} 交流</h3>
      <p><b>最有效说法：</b>{}</p>
      <p><b>绝对别这么说：</b>{}</p>
      <div class="sample-quote"><b>示范句：</b>{}</div>
    </div>
    <div class="comm-card">
      <h3>{} 跟 {} 交流</h3>
      <p><b>最有效说法：</b>{}</p>
      <p><b>绝对别这么说：</b>{}</p>
      <div class="sample-quote"><b>示范句：</b>{}</div>
    </div>
  </div>
</section>

<section class="card" style="margin-top:20px">
  <h2>高频误解翻译对照表</h2>
  <div class="mis-table">"#,
            pair.left_to_right_comm.speaker,
            pair.left_to_right_comm.listener,
            escape_html(&pair.left_to_right_comm.effective),
            escape_html(&pair.left_to_right_comm.avoid),
            escape_html(&pair.left_to_right_comm.sample_line),
            pair.right_to_left_comm.speaker,
            pair.right_to_left_comm.listener,
            escape_html(&pair.right_to_left_comm.effective),
            escape_html(&pair.right_to_left_comm.avoid),
            escape_html(&pair.right_to_left_comm.sample_line),
        ));
        for row in &pair.misunderstanding_pairs {
            html.push_str(&format!(
                r#"<div class="mis-row">
  <div><small>本意</small><p>{}</p></div>
  <div><small>对方容易误读成</small><p>{}</p></div>
  <div><small>建议翻译成</small><p>{}</p></div>
</div>"#,
                escape_html(&row.actor_intent),
                escape_html(&row.misread_as),
                escape_html(&row.translation)
            ));
        }
        html.push_str("</div></section>");

        // Collaboration playbook
        html.push_str(&format!(
            r#"<section class="card" style="margin-top:20px">
  <h2>职场与任务配合指南（分工 / 上下级 / 同事 / 合伙）</h2>
  <div class="deep-grid">
    <section><h3>最佳角色分工</h3><p>{}</p></section>
    <section><h3>会议与同步纪律</h3><p>{}</p></section>
    <section><h3>上下级配合（{left} 上级 / {right} 下属）</h3><p>{}</p></section>
    <section><h3>平级协作与创业合伙边界</h3><p>{}</p></section>
  </div>
</section>"#,
            escape_html(&pair.collaboration_guide.division_of_labor),
            escape_html(&pair.collaboration_guide.meeting_rules),
            escape_html(&pair.collaboration_guide.left_boss_right_report),
            escape_html(&pair.collaboration_guide.peer_and_cofounder),
        ));

        // 5 Scenarios
        html.push_str(r#"<section class="scenario-section"><header><p class="eyebrow">五大真实场景</p><h2>五大真实场景专属相处法则</h2></header><div class="form-grid" style="margin-top:16px">"#);
        for sc in &pair.scenarios {
            html.push_str(&format!(
                r#"<article class="card">
  <div style="display:flex;justify-content:space-between;align-items:center;gap:10px">
    <h3>{}</h3><span class="tier-pill tier-pro">场景适配 {} 分</span>
  </div>
  <p><b>关系火花：</b>{}</p>
  <p><b>高频踩雷：</b>{}</p>
  <ul>{}</ul>
</article>"#,
                sc.label,
                sc.score,
                escape_html(&sc.spark),
                escape_html(&sc.trap),
                sc.rules
                    .iter()
                    .map(|r| format!("<li>{}</li>", escape_html(r)))
                    .collect::<String>()
            ));
        }
        html.push_str("</div></section>");

        // Conflict triggers + 4-step repair
        html.push_str(&format!(
            r#"<section class="repair-card">
  <div>
    <p class="eyebrow">冲突修复剧本</p>
    <h2>四步专属冲突降级与修复脚本</h2>
    <ul>{}</ul>
    <h3 style="margin-top:16px">三大典型导火索预警</h3>
    <ul>{}</ul>
  </div>
  <aside>
    <h3>双方立刻可做的第一步</h3>
    <p><b>{left} 先做：</b>{}</p>
    <p style="margin-top:12px"><b>{right} 先做：</b>{}</p>
  </aside>
</section>"#,
            pair.repair_protocol
                .iter()
                .map(|s| format!("<li>{}</li>", escape_html(s)))
                .collect::<String>(),
            pair.conflict_triggers
                .iter()
                .map(|s| format!("<li>{}</li>", escape_html(s)))
                .collect::<String>(),
            escape_html(&pair.left_first_step),
            escape_html(&pair.right_first_step)
        ));
    } else {
        html.push_str(&pro_lock_card(
            FeatureGate::FullPairPlaybook,
            entitlement,
            &format!("/compatibility/{left}/{right}"),
        ));
    }

    html.push_str("</main>");
    html.push_str(shell_end());
    html
}

pub fn render_compare_page(
    left: Option<&str>,
    right: Option<&str>,
    entitlement: &EntitlementSnapshot,
) -> String {
    let l = left.unwrap_or("INTP");
    let r = right.unwrap_or("INTJ");
    let cmp = compare_types(l, r);
    let mut html = shell_start(
        &format!("{l} vs {r} | 双型深度对比与易混辨析"),
        Some(entitlement),
    );
    html.push_str(r#"<main class="content-page">
<section class="content-intro">
  <p class="eyebrow">双型并排辨析</p>
  <h1>双型并排对比器 & 12 组易混辨析</h1>
  <p>当你介于两个相近类型之间拿不准，或者想一眼看透两位伙伴的本质差别，从主导认知功能、决策链、高压反应与 5 道情景自检题快速辨别。</p>
</section>
<form class="filter-bar" method="get" action="/compare">
  <select name="left">"#);
    for k in PERSONALITY_KINDS {
        let sel = if k == l { " selected" } else { "" };
        html.push_str(&format!(
            r#"<option value="{k}"{sel}>{k} · {}</option>"#,
            profile_for(k).name
        ));
    }
    html.push_str(r#"</select><span>VS</span><select name="right">"#);
    for k in PERSONALITY_KINDS {
        let sel = if k == r { " selected" } else { "" };
        html.push_str(&format!(
            r#"<option value="{k}"{sel}>{k} · {}</option>"#,
            profile_for(k).name
        ));
    }
    html.push_str(&format!(
        r#"</select><button class="primary" type="submit">并排对比</button>
  <a href="/compatibility/{l}/{r}" style="color:var(--teal-dark);font-weight:850">查看 {l} × {r} 关系指南 →</a>
</form>

<section class="card">
  <div style="display:flex;justify-content:space-between;align-items:center;gap:12px;flex-wrap:wrap">
    <h2>{l}（{}） vs {r}（{}）</h2>
    <span class="tier-pill {}">{} · {} 分</span>
  </div>
  <p>{}</p>
  <div class="compare-table">"#,
        escape_html(cmp.left.name),
        escape_html(cmp.right.name),
        cmp.harmony_tier.css_class(),
        cmp.harmony_tier.badge(),
        cmp.pair_score,
        escape_html(&cmp.headline)
    ));
    for row in &cmp.rows {
        html.push_str(&format!(
            r#"<div class="compare-row"><b>{}</b><div><small style="color:var(--teal-dark);font-weight:900">{l}</small><p>{}</p></div><div><small style="color:var(--analyst);font-weight:900">{r}</small><p>{}</p></div></div>"#,
            row.dimension,
            escape_html(&row.left_text),
            escape_html(&row.right_text)
        ));
    }
    html.push_str(&format!(
        r#"</div></section>
<section class="card" style="margin-top:18px">
  <h2>5 道可观察情景快速自检辨别</h2>
  <div id="web-check-summary" class="compare-check-banner">点击下方每道情境更贴近你的一项，实时统计当前更偏向 {l} 还是 {r}。</div>
  <div class="form-grid" style="margin-top:12px">"#
    ));
    for (idx, check) in cmp.self_checks.iter().enumerate() {
        html.push_str(&format!(
            r#"<div class="compare-check-card"><h3>{}</h3><div class="compare-check-options"><button type="button" class="compare-check-choice" data-check-q="{idx}" data-side="left">{}</button><button type="button" class="compare-check-choice" data-check-q="{idx}" data-side="right">{}</button></div></div>"#,
            escape_html(check.scene),
            escape_html(&check.left_signal),
            escape_html(&check.right_signal)
        ));
    }
    html.push_str(&format!(
        r#"</div>
  <div class="hero-actions" style="margin-top:14px"><a href="/type/{l}">浏览 {l} 深度百科</a><a href="/type/{r}">浏览 {r} 深度百科</a></div>
</section>
<script>(()=>{{const picks=new Map();const summary=document.getElementById('web-check-summary');const btns=[...document.querySelectorAll('.compare-check-choice[data-check-q]')];const render=()=>{{let lc=0,rc=0;picks.forEach(v=>{{if(v==='left')lc++;else rc++;}});const n=picks.size;if(!n)return;const verdict=lc===rc?'两型倾向相近，建议对比双方压力反应与八维功能':(lc>rc?'当前更偏向 {l}':'当前更偏向 {r}');summary.textContent=`已完成 ${{n}}/5 题情景自检（{l} ${{lc}} 票 vs {r} ${{rc}} 票）· ${{verdict}}`;}};btns.forEach(btn=>btn.addEventListener('click',()=>{{const q=btn.dataset.checkQ;const side=btn.dataset.side;picks.set(q,side);btns.filter(b=>b.dataset.checkQ===q).forEach(b=>{{b.classList.toggle('picked-left',b===btn&&side==='left');b.classList.toggle('picked-right',b===btn&&side==='right');}});render();}}));}})();</script>
<section class="card" style="margin-top:18px">
  <h2>12 组高频易混类型快捷辨析</h2>
  <div class="featured-pairs" style="margin-top:14px">"#
    ));
    for preset in CONFUSING_PRESETS {
        html.push_str(&format!(
            r#"<a href="/compare/{}/{}"><b>{}</b><span>{}</span><i>进入对比 →</i></a>"#,
            preset.left,
            preset.right,
            preset.title,
            escape_html(preset.hook)
        ));
    }
    html.push_str("</div></section></main>");
    html.push_str(shell_end());
    html
}

pub fn render_circle_page(
    snapshot: Option<&AccountSnapshot>,
    entitlement: &EntitlementSnapshot,
    notice: Option<&str>,
) -> String {
    let is_pro = entitlement.tier == PlanTier::Pro;
    let my_kind = snapshot
        .and_then(|s| s.best.as_ref())
        .map(|b| b.kind.as_str())
        .unwrap_or("INTP");
    let contacts = snapshot
        .map(|s| s.circle_contacts.as_slice())
        .unwrap_or_default();

    let mut html = shell_start("MBTI | 亲友与同事关系簿", Some(entitlement));
    html.push_str(&format!(
        r#"<main class="content-page">
<section class="content-intro">
  <p class="eyebrow">亲友与同事关系簿</p>
  <h1>亲友 / 同事关系簿</h1>
  <p>记录伴侣、挚友、家人、上级与同事的 MBTI 类型，实时速查「我（{my_kind}）× TA」的协调度与沟通重点，并可一键导入团队动力学分析仪。</p>
</section>"#
    ));

    if notice == Some("pro_limit") {
        html.push_str(&format!(
            r#"<div class="notice-banner warn">免费体验版关系簿最多保存 {FREE_CIRCLE_LIMIT} 位联系人，升级 Pro 可无限保存并一键导入团队分析。</div>"#
        ));
        html.push_str(&pro_lock_card(
            FeatureGate::CircleAndTeamTools,
            entitlement,
            "/circle",
        ));
    } else if notice == Some("added") {
        html.push_str(r#"<div class="notice-banner">✓ 联系人已保存到你的关系簿。</div>"#);
    }

    html.push_str(r#"<div class="report-grid">
<article class="card">
  <h2>添加重要联系人</h2>
  <form class="form-grid" method="post" action="/circle/add">
    <div class="form-field"><label>姓名或昵称</label><input name="name" maxlength="24" required placeholder="例如：林总 / 小夏"></div>
    <div class="form-row">
      <div class="form-field"><label>关系标签</label><select name="relation_role">
        <option value="partner">伴侣</option><option value="friend">挚友</option>
        <option value="colleague">同事</option><option value="manager">上级</option>
        <option value="report">下属</option><option value="family">家人</option>
        <option value="study">学习搭档</option>
      </select></div>
      <div class="form-field"><label>对方 MBTI 类型</label><select name="kind">"#);
    for k in PERSONALITY_KINDS {
        html.push_str(&format!(
            r#"<option value="{k}">{k} · {}</option>"#,
            profile_for(k).name
        ));
    }
    html.push_str(r#"</select></div></div>
    <div class="form-field"><label>相处备注（可选）</label><input name="note" maxlength="120" placeholder="例如：项目架构搭档，喜欢书面同步"></div>
    <button class="primary" type="submit">保存到关系簿</button>
  </form>
</article>
<article class="card">
  <div style="display:flex;justify-content:space-between;align-items:center;gap:10px;flex-wrap:wrap">
    <h2>我的关系圈（共 "#);
    html.push_str(&format!(
        r#"{} 人）</h2><a class="primary" href="/team?from_circle=1">一键导入团队分析仪 →</a></div>"#,
        contacts.len()
    ));
    if contacts.is_empty() {
        html.push_str("<p style=\"margin-top:12px\">还没有保存联系人。添加后即可在这里直接看到你与每个人的协调度徽章和沟通剧本。</p>");
    } else {
        html.push_str(r#"<div class="form-grid" style="margin-top:14px">"#);
        for c in contacts {
            let pair = analyze_pair(my_kind, &c.kind);
            html.push_str(&format!(
                r#"<div class="trait-box">
  <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap">
    <div><b>{}</b> · <span class="type-chip {}">{}</span> · <small>{}</small></div>
    <span class="tier-pill {}">{} · {} 分</span>
  </div>
  <p style="margin-top:8px">{}</p>
  <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;margin-top:10px;flex-wrap:wrap">
    <a href="/compatibility/{my_kind}/{}" style="color:var(--teal-dark);font-weight:900">打开 {my_kind} × {} 完整相处指南 →</a>
    <form method="post" action="/circle/delete" style="margin:0"><input type="hidden" name="contact_id" value="{}"><button type="submit">移除</button></form>
  </div>
</div>"#,
                escape_html(&c.name),
                role_class(&c.kind),
                escape_html(&c.kind),
                relation_role_label(&c.relation_role),
                pair.harmony_tier.css_class(),
                pair.harmony_tier.badge(),
                pair.scores.overall,
                escape_html(if c.note.is_empty() {
                    &pair.left_first_step
                } else {
                    &c.note
                }),
                escape_html(&c.kind),
                escape_html(&c.kind),
                escape_html(&c.id)
            ));
        }
        html.push_str("</div>");
    }
    if !is_pro {
        html.push_str(&format!(
            r#"<p style="margin-top:12px;font-size:12px">免费版上限 {FREE_CIRCLE_LIMIT} 人 · <a href="/pro" style="color:var(--teal-dark);font-weight:800">升级 Pro 解除限制</a></p>"#
        ));
    }
    html.push_str("</article></div></main>");
    html.push_str(shell_end());
    html
}

pub fn render_team_page(
    snapshot: Option<&AccountSnapshot>,
    entitlement: &EntitlementSnapshot,
    selected_id: Option<&str>,
    from_circle: bool,
    preview_members: Option<&[TeamMember]>,
    error: Option<&str>,
) -> String {
    let is_pro = entitlement.tier == PlanTier::Pro;
    let teams = snapshot.map(|s| s.teams.as_slice()).unwrap_or_default();

    let active_members: Vec<TeamMember> = if let Some(prev) = preview_members {
        prev.to_vec()
    } else if let Some(tid) = selected_id {
        teams
            .iter()
            .find(|t| t.id == tid)
            .map(|t| t.members.clone())
            .unwrap_or_default()
    } else if from_circle {
        let mut list = Vec::new();
        if let Some(snap) = snapshot {
            if let Some(best) = &snap.best {
                list.push(TeamMember {
                    name: snap.active.display_name.clone(),
                    role: "我自己".to_string(),
                    kind: best.kind.clone(),
                });
            }
            for c in snap.circle_contacts.iter().take(7) {
                list.push(TeamMember {
                    name: c.name.clone(),
                    role: relation_role_label(&c.relation_role).to_string(),
                    kind: c.kind.clone(),
                });
            }
        }
        list
    } else if let Some(first) = teams.first() {
        first.members.clone()
    } else {
        vec![
            TeamMember {
                name: "成员 1（架构）".into(),
                role: "技术".into(),
                kind: "INTJ".into(),
            },
            TeamMember {
                name: "成员 2（增长）".into(),
                role: "产品".into(),
                kind: "ENTP".into(),
            },
            TeamMember {
                name: "成员 3（体验）".into(),
                role: "设计".into(),
                kind: "INFJ".into(),
            },
            TeamMember {
                name: "成员 4（交付）".into(),
                role: "运营".into(),
                kind: "ISTJ".into(),
            },
        ]
    };

    let mut html = shell_start("MBTI | 2–8 人团队动力学分析仪", Some(entitlement));
    html.push_str(r#"<main class="content-page">
<section class="content-intro">
  <p class="eyebrow">团队动力学分析 · 2–8 人</p>
  <h1>团队动力学与盲区分析仪</h1>
  <p>自由组合 2–8 名项目、创业或家庭核心成员，立即透视四维结构、四大阵营比例、荣格八维覆盖热力、盲区预警与队内关键张力对。</p>
</section>"#);
    if error == Some("need_two") {
        html.push_str(
            r#"<div class="notice-banner warn">⚠ 至少需要选择 2 位有效 MBTI 成员才能进行分析或保存团队工作区。</div>"#,
        );
    }

    if !teams.is_empty() {
        html.push_str(r#"<div class="badge-row" style="margin-bottom:14px;align-items:center"><span style="font-size:12px;font-weight:850;color:var(--muted)">已保存工作区：</span>"#);
        for t in teams {
            html.push_str(&format!(
                r#"<a class="type-chip diplomats" href="/team?id={}">{}（{}人）</a>"#,
                escape_html(&t.id),
                escape_html(&t.name),
                t.members.len()
            ));
        }
        let active_team = selected_id
            .and_then(|tid| teams.iter().find(|t| t.id == tid))
            .or_else(|| {
                if !from_circle && preview_members.is_none() {
                    teams.first()
                } else {
                    None
                }
            });
        if let Some(ws) = active_team {
            html.push_str(&format!(
                r#"<form method="post" action="/team/delete" style="margin:0"><input type="hidden" name="team_id" value="{}"><button type="submit">删除当前工作区「{}」</button></form>"#,
                escape_html(&ws.id),
                escape_html(&ws.name)
            ));
        }
        html.push_str("</div>");
    }

    if active_members.len() >= 2 {
        let analysis = analyze_team(&active_members);
        html.push_str(&format!(
            r#"<section class="card wide">
  <h2>实时团队诊断结果（{} 人）</h2>
  <div class="bars">"#,
            analysis.member_count
        ));
        for ax in &analysis.axes {
            html.push_str(&format!(
                r#"<div class="bar-block">
  <div><b>{} ({}人 / {}%)</b><span>{} ({}人 / {}%)</span></div>
  <i><u style="width:{}%"></u></i>
</div>"#,
                ax.left_label,
                ax.left_count,
                ax.left_percent,
                ax.right_label,
                ax.right_count,
                ax.right_percent,
                ax.left_percent.max(4)
            ));
        }
        html.push_str("</div><div class=\"deep-grid\" style=\"margin-top:16px\"><section><h3>四大阵营分布</h3><ul>");
        for r in &analysis.roles {
            html.push_str(&format!(
                "<li><b>{}</b>：{} 人（{}%）</li>",
                r.label, r.count, r.percent
            ));
        }
        html.push_str("</ul></section><section><h3>荣格八维覆盖热力</h3><ul>");
        for f in &analysis.functions {
            html.push_str(&format!(
                "<li><b>{} · {}</b>：{}（{}）</li>",
                f.code,
                f.label,
                f.status,
                if f.carriers.is_empty() {
                    "无主辅覆盖".to_string()
                } else {
                    f.carriers.join("、")
                }
            ));
        }
        html.push_str("</ul></section></div>");

        if is_pro {
            html.push_str(&format!(
                r#"<div class="deep-grid" style="margin-top:14px">
  <section><h3>团队结构优势</h3><ul>{}</ul></section>
  <section><h3>盲区预警与补偿</h3><ul>{}</ul></section>
</div>
<div class="deep-grid" style="margin-top:14px">
  <section><h3>队内高协同拍档</h3><ul>{}</ul></section>
  <section><h3>需关注张力与翻译对</h3><ul>{}</ul></section>
</div>
<div class="quote-note"><p><b>会议建议：</b>{}</p><p style="margin-top:6px"><b>决策建议：</b>{}</p></div>
<h3 style="margin-top:16px">成员最佳角色分工建议</h3><ul>{}</ul>"#,
                analysis.strengths.iter().map(|s| format!("<li>{}</li>", escape_html(s))).collect::<String>(),
                analysis.blindspots.iter().map(|s| format!("<li>{}</li>", escape_html(s))).collect::<String>(),
                analysis.best_pairs.iter().map(|p| format!(
                    r#"<li><a href="/compatibility/{}/{}" style="color:var(--teal-dark);font-weight:850">{}({}) × {}({})</a>：{} 分（{}）</li>"#,
                    p.left_kind, p.right_kind, escape_html(&p.left_name), p.left_kind, escape_html(&p.right_name), p.right_kind, p.score, p.relation_label
                )).collect::<String>(),
                if analysis.tension_pairs.is_empty() {
                    "<li>当前团队未检出高张力对立对，默认协同摩擦较低。</li>".to_string()
                } else {
                    analysis.tension_pairs.iter().map(|p| format!(
                        r#"<li><a href="/compatibility/{}/{}" style="color:#9c3d24;font-weight:850">{}({}) × {}({})</a>：{} 分 · {}</li>"#,
                        p.left_kind, p.right_kind, escape_html(&p.left_name), p.left_kind, escape_html(&p.right_name), p.right_kind, p.score, p.tier.badge()
                    )).collect::<String>()
                },
                escape_html(&analysis.meeting_advice),
                escape_html(&analysis.decision_advice),
                analysis.division_advice.iter().map(|d| format!("<li>{}</li>", escape_html(d))).collect::<String>(),
            ));
        } else {
            html.push_str(&pro_lock_card(
                FeatureGate::CircleAndTeamTools,
                entitlement,
                "/team",
            ));
        }
        html.push_str("</section>");
    }

    // Team builder form (2..8 members)
    html.push_str(r#"<section class="card" style="margin-top:18px">
  <h2>配置或保存团队成员（2–8 人）</h2>
  <form class="form-grid" method="post" action="/team/analyze">
    <div class="form-field"><label>团队工作区名称（保存时必填）</label><input name="team_name" maxlength="32" value="核心协作组"></div>"#);
    for idx in 1..=8 {
        let existing = active_members.get(idx - 1);
        html.push_str(&format!(
            r#"<div class="form-row">
  <div class="form-field"><label>成员 {idx} 姓名</label><input name="member_name_{idx}" value="{}" placeholder="成员姓名（留空则忽略）"></div>
  <div class="form-row">
    <div class="form-field"><label>角色</label><input name="member_role_{idx}" value="{}" placeholder="岗位/角色"></div>
    <div class="form-field"><label>MBTI 类型</label><select name="member_kind_{idx}"><option value="">— 不填 —</option>"#,
            escape_html(existing.map(|m| m.name.as_str()).unwrap_or("")),
            escape_html(existing.map(|m| m.role.as_str()).unwrap_or("")),
        ));
        for k in PERSONALITY_KINDS {
            let sel = if existing.map(|m| m.kind.as_str()) == Some(k) {
                " selected"
            } else {
                ""
            };
            html.push_str(&format!(r#"<option value="{k}"{sel}>{k}</option>"#));
        }
        html.push_str("</select></div></div></div>");
    }
    html.push_str(
        r#"<div class="hero-actions">
      <button class="primary" type="submit">即时生成团队动力学分析</button>"#,
    );
    if is_pro {
        html.push_str(
            r#"<button type="submit" formaction="/team/save">保存到本地团队工作区</button>"#,
        );
    }
    html.push_str(
        r#"<a href="/team?from_circle=1">从关系簿自动带入</a>
    </div>
  </form>
</section></main>"#,
    );
    html.push_str(shell_end());
    html
}

pub fn render_journal_page(
    snapshot: Option<&AccountSnapshot>,
    entitlement: &EntitlementSnapshot,
    kind_override: Option<&str>,
    category_filter: Option<&str>,
    notice: Option<&str>,
) -> String {
    let is_pro = entitlement.tier == PlanTier::Pro;
    let active_kind = kind_override
        .filter(|k| valid_kind(k))
        .or_else(|| {
            snapshot
                .and_then(|s| s.best.as_ref())
                .map(|b| b.kind.as_str())
        })
        .unwrap_or("INTP");
    let tasks = growth_tasks_for(active_kind);
    let checkin_map: HashMap<&str, &crate::account_store::GrowthCheckin> = snapshot
        .map(|s| {
            s.growth_checkins
                .iter()
                .filter(|c| c.kind == active_kind && c.completed)
                .map(|c| (c.task_id.as_str(), c))
                .collect()
        })
        .unwrap_or_default();
    let done_set: HashSet<String> = checkin_map.keys().map(|k| (*k).to_string()).collect();
    let done_count = tasks
        .iter()
        .filter(|t| done_set.contains(t.task_id))
        .count();
    let pct = (done_count * 100) / tasks.len().max(1);

    let now_ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or_default();
    let today_str = format_cn_date(now_ts);
    let today_count = checkin_map
        .values()
        .filter(|c| format_cn_date(c.completed_at) == today_str)
        .count();
    let plan = snapshot.and_then(|s| s.growth_plans.iter().find(|p| p.kind == active_kind));

    let mut html = shell_start(
        &format!("{active_kind} 90 天分阶段成长计划与观察日记"),
        Some(entitlement),
    );
    html.push_str(&format!(
        r#"<main class="content-page">
<section class="content-intro">
  <p class="eyebrow">90 天分阶段成长计划</p>
  <h1>{active_kind} 90 天分阶段成长计划与观察日记</h1>
  <p>总进度：<b>{done_count} / {}（{pct}%）</b>。这不是可以随便乱点的列表——按周顺序解锁、每项打卡必须填写至少 {MIN_CHECKIN_PROOF_CHARS} 字的真实完成记录与感受。</p>
  <form class="filter-bar" method="get" action="/journal" style="margin-top:14px">
    <label style="font-size:13px;font-weight:850">切换人格计划：</label>
    <select name="kind">"#,
        tasks.len()
    ));
    for k in PERSONALITY_KINDS {
        let sel = if k == active_kind { " selected" } else { "" };
        html.push_str(&format!(
            r#"<option value="{k}"{sel}>{k} · {}</option>"#,
            profile_for(k).name
        ));
    }
    html.push_str(r#"</select><button type="submit">切换清单</button></form></section>"#);

    if let Some(code) = notice {
        let (is_warn, msg) = match code {
            "checked" => (false, "✓ 已保存本次打卡与完成凭证！"),
            "unchecked" => (false, "已撤回该项打卡记录。"),
            "started" => (false, "✓ 已启动本计划，从第 1 天第 1 周开始！"),
            "reset" => (false, "已清空本类型打卡记录，重新从第 1 天开始。"),
            "need_proof" => (
                true,
                "⚠ 打卡未通过：请写下至少 8 个字的具体完成过程和结果，防止随手误点。",
            ),
            "locked" => (
                true,
                "⚠ 该阶段尚未解锁：请先按顺序完成前置阶段至少 2 项任务后再推进。",
            ),
            _ => (false, "操作已更新。"),
        };
        html.push_str(&format!(
            r#"<div class="notice-banner{}">{msg}</div>"#,
            if is_warn { " warn" } else { "" }
        ));
    }

    if today_count >= 3 {
        html.push_str(&format!(
            r#"<div class="notice-banner warn">今日已完成 {today_count} 项练习。建议留出真实消化和实践的时间，明天再推进下一项效果更稳。</div>"#
        ));
    }

    html.push_str(
        r#"<section class="growth-guide-card">
  <h3>怎么用这个成长计划？（3 句话看懂）</h3>
  <ol>
    <li><b>怎么分阶段</b>：前 30 天分成 4 个自然周，<b>每周只需专注 3 件具体小事</b>；后 2 个月沉淀为 3 个阶段成果，合起来就是一套完整的 90 天成长路线。</li>
    <li><b>怎么防随便乱点</b>：默认只开放第 1 周，<b>完成当前周至少 2 项后自动解锁下一周</b>；未来阶段可提前预览，但不能跨周乱点。</li>
    <li><b>怎么算真正打卡</b>：在现实中做完一次后，点「去打卡 · 填完成记录」，写下<b>至少 8 个字的具体过程和感受</b>才能提交；系统会记录完成日期与文字凭证，并可自动同步进右侧观察日记。</li>
  </ol>
</section>"#,
    );

    if !is_pro {
        html.push_str(&pro_lock_card(
            FeatureGate::GrowthJournal,
            entitlement,
            &format!("/journal?kind={active_kind}"),
        ));
        html.push_str(
            r#"<div class="report-grid"><article class="card"><h2>第 1 周微实验预览（免费导读）</h2>"#,
        );
        let first_group = &GROWTH_STAGE_GROUPS[0];
        let first_slice = &tasks[first_group.range_start..first_group.range_end];
        html.push_str(&format!(
            r#"<section class="stage-card"><div class="stage-head"><div><h3>{}</h3><small style="color:var(--muted)">{}</small></div><span class="tier-pill tier-free">预览 3/15</span></div>"#,
            first_group.title, first_group.window_label
        ));
        for task in first_slice {
            html.push_str(&format!(
                r#"<div class="stage-task"><h4>{}</h4><p><b>具体做法：</b>{}</p></div>"#,
                escape_html(task.title),
                escape_html(task.detail)
            ));
        }
        html.push_str("</section></article><article class=\"card\"><h2>后续阶段路线 & 观察日记</h2><div class=\"form-grid\">");
        for group in GROWTH_STAGE_GROUPS.iter().skip(1) {
            html.push_str(&format!(
                r#"<div class="trait-box"><h3>🔒 {} · {}</h3><p>{}</p></div>"#,
                group.title, group.window_label, group.goal_hint
            ));
        }
        html.push_str(
            r#"<div class="trait-box"><h3>能量与行为观察日记（Pro 解锁）</h3><p>支持按职业、学习、爱情、生活、交友、成长六大领域记录高能充能与消耗时刻，并与打卡完成凭证自动联动。</p></div></div></article></div></main>"#,
        );
        html.push_str(shell_end());
        return html;
    }

    html.push_str(
        r#"<div class="report-grid"><article class="card"><h2>分阶段行动清单（按周解锁）</h2>"#,
    );
    if let Some(p) = plan {
        let day = plan_day_number(p.started_at, now_ts);
        let start_date = format_cn_date(p.started_at);
        html.push_str(&format!(
            r#"<div class="plan-status-bar">
  <div><b>进行中 · 第 {day} 天（已完成 {done_count}/15）</b><div style="font-size:12.5px;color:var(--muted);margin-top:3px">开始日期：{start_date} · 今日已打卡 {today_count} 项</div></div>
  <details class="checkin-drawer" style="margin:0"><summary class="undo-trigger">重新开始本计划</summary>
    <form method="post" action="/journal/reset"><input type="hidden" name="kind" value="{active_kind}"><button type="submit">确认清空当前进度并从第 1 天重来</button></form>
  </details>
</div>"#
        ));
    } else {
        html.push_str(&format!(
            r#"<div class="plan-status-bar">
  <div><b>尚未启动 {active_kind} 成长计划</b><div style="font-size:12.5px;color:var(--muted);margin-top:3px">点击立即开始记录第 1 天，或直接在第 1 周完成首项打卡自动启动</div></div>
  <form method="post" action="/journal/start" style="margin:0"><input type="hidden" name="kind" value="{active_kind}"><button class="primary" type="submit">开始第 1 天</button></form>
</div>"#
        ));
    }

    for group in &GROWTH_STAGE_GROUPS {
        let slice = &tasks[group.range_start..group.range_end];
        let stage_done = slice
            .iter()
            .filter(|t| done_set.contains(t.task_id))
            .count();
        let stage_lock = growth_stage_lock_reason(active_kind, group.index, &done_set);
        let badge = if stage_done == slice.len() {
            format!(
                r#"<span class="tier-pill tier-high">✓ 已完成 {stage_done}/{}</span>"#,
                slice.len()
            )
        } else if stage_lock.is_some() {
            r#"<span class="tier-pill tier-rules">🔒 待解锁</span>"#.to_string()
        } else {
            format!(
                r#"<span class="tier-pill tier-smooth">进行中 {stage_done}/{}</span>"#,
                slice.len()
            )
        };
        html.push_str(&format!(
            r#"<section class="stage-card{}">
  <div class="stage-head">
    <div><h3>{}</h3><small style="color:var(--muted)">{}</small></div>
    {badge}
  </div>
  <p style="margin:8px 0 4px;font-size:13px;color:var(--muted)">{}</p>"#,
            if stage_lock.is_some() { " locked" } else { "" },
            group.title,
            group.window_label,
            group.goal_hint
        ));
        for task in slice {
            let record = checkin_map.get(task.task_id).copied();
            let task_lock = growth_task_lock_reason(active_kind, task.task_id, &done_set);
            if let Some(rec) = record {
                let done_date = format_cn_date(rec.completed_at);
                let feeling_lbl = checkin_feeling_label(&rec.feeling);
                let proof_text = if rec.proof_note.is_empty() {
                    "（历史已完成记录）".to_string()
                } else {
                    escape_html(&rec.proof_note)
                };
                html.push_str(&format!(
                    r#"<div class="stage-task done">
  <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap">
    <h4>✓ {}</h4>
    <div style="display:flex;gap:6px"><span class="tier-pill tier-high">{done_date} 完成</span><span class="tier-pill tier-smooth">{feeling_lbl}</span></div>
  </div>
  <div class="task-proof-quote"><b>完成凭证：</b>{proof_text}</div>
  <details class="checkin-drawer"><summary class="undo-trigger">误操作？撤回这条打卡</summary>
    <form method="post" action="/journal/checkin">
      <input type="hidden" name="kind" value="{active_kind}">
      <input type="hidden" name="task_id" value="{}">
      <input type="hidden" name="completed" value="0">
      <button type="submit">确认撤回本次打卡</button>
    </form>
  </details>
</div>"#,
                    escape_html(task.title),
                    task.task_id
                ));
            } else if let Some(reason) = task_lock {
                html.push_str(&format!(
                    r#"<div class="stage-task locked">
  <h4>{}</h4>
  <p><b>具体做法：</b>{}</p>
  <div class="task-lock-note">🔒 {reason}</div>
</div>"#,
                    escape_html(task.title),
                    escape_html(task.detail)
                ));
            } else {
                html.push_str(&format!(
                    r#"<div class="stage-task">
  <h4>{}</h4>
  <p><b>具体做法：</b>{}</p>
  <p><b>验收标准：</b>真实实践一次后，展开下方写下至少 {MIN_CHECKIN_PROOF_CHARS} 字的具体场景与结果即可通过打卡。</p>
  <details class="checkin-drawer">
    <summary>去打卡 · 填完成记录</summary>
    <form class="form-grid" method="post" action="/journal/checkin">
      <input type="hidden" name="kind" value="{active_kind}">
      <input type="hidden" name="task_id" value="{}">
      <input type="hidden" name="completed" value="1">
      <div class="form-field">
        <label>你具体做了什么、发生了什么？（至少 {MIN_CHECKIN_PROOF_CHARS} 个字）</label>
        <textarea name="proof_note" minlength="{MIN_CHECKIN_PROOF_CHARS}" maxlength="400" required placeholder="例如：今天把拖了一周的方案写了第一版发给同事看，收到了 2 条很具体的改进意见…"></textarea>
      </div>
      <div class="form-field">
        <label>做完后的真实体感</label>
        <select name="feeling">
          <option value="great">很有收获</option>
          <option value="stretched">有点别扭但做到了</option>
          <option value="retry">完成了一次，还想再练</option>
        </select>
      </div>
      <label class="check-inline"><input type="checkbox" name="sync_note" value="1" checked> 同时记入右侧「观察日记」留档</label>
      <button class="primary" type="submit">提交完成记录并打卡</button>
    </form>
  </details>
</div>"#,
                    escape_html(task.title),
                    escape_html(task.detail),
                    task.task_id
                ));
            }
        }
        html.push_str("</section>");
    }
    html.push_str("</article>");

    // Observation Notes
    html.push_str(r#"<article class="card"><h2>能量与行为观察日记</h2>
<form class="form-grid" method="post" action="/journal/note">
  <div class="form-row">
    <div class="form-field"><label>生活领域</label><select name="category">
      <option value="career">职业与工作</option><option value="learning">学习与知识</option>
      <option value="love">爱情与亲密</option><option value="life">生活与恢复</option>
      <option value="friendship">交友与社交</option><option value="growth">个人成长</option>
    </select></div>
    <div class="form-field"><label>当时能量状态</label><select name="energy_level">
      <option value="high">高能充能</option><option value="steady" selected>平稳如常</option><option value="drained">明显消耗</option>
    </select></div>
  </div>
  <div class="form-field"><label>场景标题</label><input name="title" maxlength="60" required placeholder="例如：跨部门需求评审会"></div>
  <div class="form-field"><label>事实与自我觉察</label><textarea name="body" required placeholder="记录发生了什么、是什么让你充能或消耗、下次可微调的一个动作…"></textarea></div>
  <button class="primary" type="submit">保存观察日记</button>
</form>
<div class="badge-row" style="margin:18px 0 10px">
  <a class="type-chip" href="/journal">全部记录</a>
  <a class="type-chip" href="/journal?category=career">职业</a>
  <a class="type-chip" href="/journal?category=learning">学习</a>
  <a class="type-chip" href="/journal?category=love">爱情</a>
  <a class="type-chip" href="/journal?category=life">生活</a>
  <a class="type-chip" href="/journal?category=friendship">交友</a>
  <a class="type-chip" href="/journal?category=growth">成长</a>
</div>
<div class="form-grid">"#);

    let notes = snapshot
        .map(|s| s.growth_notes.as_slice())
        .unwrap_or_default();
    let filtered: Vec<_> = notes
        .iter()
        .filter(|n| {
            category_filter
                .map(|c| c.is_empty() || n.category == c)
                .unwrap_or(true)
        })
        .collect();
    if filtered.is_empty() {
        html.push_str("<p>暂无观察日记。随手记下你的高能与消耗时刻，30 天后你将拥有一份最精准的个人使用说明书。</p>");
    } else {
        for note in filtered {
            html.push_str(&format!(
                r#"<div class="trait-box">
  <div style="display:flex;justify-content:space-between;align-items:center;gap:8px">
    <b>{}</b>
    <span class="tier-pill {}">{} · {}</span>
  </div>
  <p>{}</p>
  <form method="post" action="/journal/delete-note" style="margin-top:8px"><input type="hidden" name="note_id" value="{}"><button type="submit">删除</button></form>
</div>"#,
                escape_html(&note.title),
                if note.energy_level == "high" {
                    "tier-high"
                } else if note.energy_level == "drained" {
                    "tier-tension"
                } else {
                    "tier-smooth"
                },
                topic_label(&note.category),
                energy_level_label(&note.energy_level),
                escape_html(&note.body),
                escape_html(&note.id)
            ));
        }
    }
    html.push_str("</div></article></div></main>");
    html.push_str(shell_end());
    html
}

pub fn render_services_page(
    active: Option<&str>,
    snapshot: Option<&AccountSnapshot>,
    entitlement: &EntitlementSnapshot,
) -> String {
    let my_kind = snapshot
        .and_then(|s| s.best.as_ref())
        .map(|b| b.kind.as_str())
        .unwrap_or("INTP");
    let mut html = shell_start("MBTI | 工具与个人发展工作室", Some(entitlement));
    html.push_str(&format!(
        r#"<main class="content-page">
<section class="services-hero">
  <div>
    <p class="eyebrow">个人成长中心</p>
    <h1>把人格洞察变成真实世界里的行动杠杆</h1>
    <p>围绕当前档案（{my_kind}）一站直达 84+ 细分职业库、90 天分阶段成长计划、亲友关系簿、团队动力学分析与六大定制专栏。</p>
    <div class="hero-actions">
      <a class="primary" href="/journal?kind={my_kind}">打开 90 天分阶段成长计划</a>
      <a href="/careers?kind={my_kind}">浏览 {my_kind} 适配职业</a>
      <a href="/pro">查看 Pro 权益</a>
    </div>
  </div>
  <aside>
    <span>当前档案</span>
    <strong>{my_kind}</strong>
    <p>{}</p>
  </aside>
</section>
<nav class="service-tabs">
  <a href="/services">全部路线</a>
  <a href="/services/career">职业工作</a>
  <a href="/services/learning">学习方法</a>
  <a href="/services/love">爱情亲密</a>
  <a href="/services/life">生活恢复</a>
  <a href="/services/friendship">交友社交</a>
  <a href="/services/growth">个人成长</a>
</nav>"#,
        escape_html(profile_for(my_kind).tagline)
    ));

    let domains: Vec<TopicDomain> = if let Some(d) = active.and_then(TopicDomain::parse) {
        vec![d]
    } else {
        TopicDomain::ALL.to_vec()
    };
    html.push_str(r#"<section class="service-detail"><div>"#);
    for d in domains {
        let tc = topic_content(my_kind, d);
        html.push_str(&format!(
            r#"<article>
  <span>{} · {}</span>
  <h3>{}</h3>
  <p>{}</p>
  <a href="/type/{my_kind}/{}">进入 {my_kind} 完整 6 节专栏 →</a>
</article>"#,
            d.icon(),
            my_kind,
            d.label(),
            escape_html(tc.lead),
            d.slug()
        ));
    }
    html.push_str("</div></section></main>");
    html.push_str(shell_end());
    html
}

pub fn render_theory_page(entitlement: &EntitlementSnapshot) -> String {
    let mut html = shell_start("MBTI | 四维理论、N/P 辨析与荣格八维百科", Some(entitlement));
    html.push_str(r#"<main class="content-page">
<section class="editorial-hero theory-hero">
  <div>
    <p class="eyebrow">理论与方法论</p>
    <h1>理解四维偏好、20 项子维度与荣格八维</h1>
    <p>MBTI 与荣格认知功能不是用来给人贴死板标签的工具，而是帮助你识别能量流向、信息入口、决策逻辑与高压失衡模式的精密地图。</p>
  </div>
  <div class="theory-compass"><span>E / I</span><span>S / N</span><span>T / F</span><span>J / P</span></div>
</section>
<section class="theory-grid">
  <article><b>E / I</b><h2>能量流向（外向 vs 内向）</h2><p>反映注意力与恢复能量的自然朝向。拆分为 5 项子维度：社交启动、思维出口、连接半径、恢复来源与协作节奏。</p></article>
  <article><b>S / N</b><h2>信息入口（实感 vs 直觉）</h2><p>S 优先核对可观察事实、具体经验与落地步骤；N 优先捕捉隐含规律、跨界联想与长期演化趋势。</p></article>
  <article><b>T / F</b><h2>决策准则（思考 vs 情感）</h2><p>T 倾向优先检查逻辑一致、客观原则与系统效率；F 倾向优先评估价值底线、关系影响与个体真实处境。</p></article>
  <article><b>J / P</b><h2>行动节奏（判断 vs 知觉）</h2><p>J 喜欢提前规划、明确边界与及早定案闭环；P 偏好保留弹性、动态试探并在真实变化中即时调整。</p></article>
</section>
<section class="np-explainer">
  <div><p class="eyebrow">最常见混淆</p><h2>直觉 N 与知觉 P 的本质区别</h2></div>
  <article><h3>直觉 N（信息获取镜头）</h3><p>属于 S/N 维度，回答「你首先看到什么」。N 型大脑习惯把碎片压缩成模式、概念与未来趋势，与是否守时或爱做计划无关。</p></article>
  <article><h3>知觉 P（外部行动节奏）</h3><p>属于 J/P 维度，回答「你如何组织生活与决策收口」。P 型大脑希望在截止前保留探索空间与调整余地。</p></article>
  <blockquote>一句话记住：N 是看世界的望远镜，P 是行动时的灵活方向盘。NJ 可以极具直觉洞察又极其自律规划；SP 可以极其务实落地又热爱即兴应变。</blockquote>
</section>
<section class="card" style="margin-top:24px">
  <h2>荣格八维认知功能、阴影栈与 Loop / Grip</h2>
  <div class="deep-grid">
    <section><h3>意识主栈（1–4 位）</h3><p>1 主导功能（最自然高能）、2 辅助功能（平衡校准）、3 第三功能（中后期舒展）、4 劣势功能（压力薄弱区与成长突破口）。</p></section>
    <section><h3>阴影栈（5–8 位）</h3><p>5 对立面、6 批评父母、7 盲点/骗子、8 魔鬼功能，常在过度防御或极端透支时以无意识方式浮现。</p></section>
    <section><h3>Loop 内耗循环（1-3 跳过 2）</h3><p>压力下跳过健康的辅助功能，陷入第一与第三功能的封闭自我强化，破局关键在于主动重启第二辅助功能。</p></section>
    <section><h3>Grip 高压抓握（第 4 功能接管）</h3><p>长期超载耗尽主栈能量后，最不熟练的劣势功能反常接管行为，表现出与平时截然相反的失控反应，需先身体降温恢复。</p></section>
  </div>
</section>
<section class="card" style="margin-top:24px">
  <h2>20 项行为子维度完整说明（类 Step-II 剖面）</h2>
  <p>每组主维度进一步拆为 5 项日常行为侧面，用于解释为什么同为某一类型的人也会有截然不同的表达风格，并识别你的「反偏好独特亮点」。</p>
  <div class="trait-grid" style="margin-top:14px">"#);
    for f in &FACET_METAS {
        html.push_str(&format!(
            r#"<div class="trait-box"><h3>{}（{} {} vs {} {}）</h3><p>{}</p></div>"#,
            escape_html(f.name),
            f.left_char,
            escape_html(f.left_label),
            f.right_char,
            escape_html(f.right_label),
            escape_html(f.summary),
        ));
    }
    html.push_str("</div></section></main>");
    html.push_str(shell_end());
    html
}

fn gate_from_code(code: &str) -> Option<FeatureGate> {
    match code {
        "deep_assessment" => Some(FeatureGate::DeepAssessment),
        "facets_cognitive" => Some(FeatureGate::FacetsAndCognitive),
        "full_topics" => Some(FeatureGate::FullTopicGuides),
        "career_explorer" => Some(FeatureGate::CareerExplorer),
        "full_pair_playbook" => Some(FeatureGate::FullPairPlaybook),
        "circle_team_tools" => Some(FeatureGate::CircleAndTeamTools),
        "growth_journal" => Some(FeatureGate::GrowthJournal),
        "report_exports_card" => Some(FeatureGate::ReportExportsAndCard),
        "multi_profiles" => Some(FeatureGate::MultiProfiles),
        _ => None,
    }
}

pub fn render_pro_page(
    entitlement: &EntitlementSnapshot,
    config: &CommercialConfig,
    transactions: &[EntitlementTransaction],
    notice: Option<&str>,
    error: Option<&str>,
    next_path: Option<&str>,
    gate_code: Option<&str>,
) -> String {
    let is_pro = entitlement.tier == PlanTier::Pro;
    let next_target = next_path.unwrap_or("/pro");
    let mut html = shell_start("MBTI Pro | 使用权开通与时长叠加中心", Some(entitlement));
    html.push_str(r#"<main class="content-page">
<section class="content-intro">
  <p class="eyebrow">MBTI Pro 使用权 · 非自动续费 · 支持叠加购买</p>
  <h1>MBTI Pro 专业版使用权</h1>
  <p>纯时长权限购买，无自动续费、无连续扣费套路。开通后跨网页版、iOS、Android、平板与桌面全端通用：解锁 80–200+ 题递进校准、20 项子维度与荣格八维、84+ 细分职业库、96 专栏全集、256 组双向关系沟通、无限关系簿、团队分析与 22 章 PDF/Word 导出。</p>
</section>"#);

    if let Some(code) = notice {
        let (is_warn, msg) = match code {
            "activated" => (
                false,
                "✓ Pro 使用权已成功激活/叠加，全部深度功能已立即生效！",
            ),
            "restored_active" => (false, "✓ 权益状态已同步刷新，当前 Pro 使用权有效。"),
            "restored_expired" => (
                true,
                "当前 Pro 使用期已到期，历史测评与个人数据完整保留，续购天数即可继续使用。",
            ),
            "restored_revoked" => (true, "原订单已退款撤销，对应时长已收回。"),
            "restored_free" => (false, "已刷新权益状态：当前暂无有效 Pro 使用权。"),
            _ => (false, "权益状态已更新。"),
        };
        html.push_str(&format!(
            r#"<div class="notice-banner{}">{msg}</div>"#,
            if is_warn { " warn" } else { "" }
        ));
    }

    if let Some(err) = error {
        let msg = match err {
            "unconfigured_pubkey" => "⚠ 当前部署未配置兑换码验证公钥。",
            "expired_key" => "⚠ 该兑换码已过期。",
            "invalid_key" => "⚠ 兑换码格式无效或签名校验未通过（请确认完整 MBTI-PRO- 内容）。",
            other => other,
        };
        html.push_str(&format!(
            r#"<div class="notice-banner warn">⚠ {}</div>"#,
            escape_html(msg)
        ));
    }

    if let Some(gate) = gate_code.and_then(gate_from_code) {
        if !is_pro {
            html.push_str(&format!(
                r#"<div class="notice-banner">你正准备解锁：<b>{}</b> — 购买任意 Pro 时长即可全端通用开启。</div>"#,
                escape_html(gate.title())
            ));
        }
    }

    let expiry_display = match (is_pro, entitlement.expires_at) {
        (_, Some(ts)) => format!(
            "{}（剩 {} 天）",
            format_unix_date(ts),
            entitlement.remaining_days
        ),
        (true, None) => "有效（离线/默认）".to_string(),
        (false, None) => "尚未开通".to_string(),
    };
    let receipt_display = entitlement
        .receipt_ref
        .as_deref()
        .map(mask_receipt_ref)
        .unwrap_or_else(|| "—".to_string());
    let account_label = if entitlement.phone_masked.is_empty() {
        "未登录游客（建议先登录手机号绑定跨端权益）"
    } else {
        entitlement.phone_masked.as_str()
    };

    html.push_str(&format!(
        r#"<section class="card">
  <div style="display:flex;justify-content:space-between;align-items:center;gap:12px;flex-wrap:wrap">
    <div>
      <h2>当前状态：<span class="tier-pill {}">{}</span></h2>
      <p style="margin:6px 0 0">{}</p>
    </div>
    <div class="hero-actions">
      <form method="post" action="/pro/restore" style="margin:0"><button type="submit">刷新云端 / 本地权益</button></form>"#,
        entitlement.status.css_class(),
        entitlement.status.label(),
        escape_html(&entitlement.source),
    ));
    if is_pro && next_target != "/pro" {
        html.push_str(&format!(
            r#"<a class="primary" href="{}">继续回到刚才的页面 →</a>"#,
            escape_html(next_target)
        ));
    }
    html.push_str(&format!(
        r#"</div>
  </div>
  <div class="pro-status-grid">
    <div class="pro-stat"><small>绑定账号</small><b>{}</b></div>
    <div class="pro-stat"><small>当前档位</small><b>{}</b></div>
    <div class="pro-stat"><small>激活渠道与到期</small><b>{} · {}</b></div>
    <div class="pro-stat"><small>最新凭证</small><b>{}</b></div>
  </div>
</section>
<section class="plan-grid">"#,
        escape_html(account_label),
        escape_html(plan_label(&entitlement.plan_code)),
        escape_html(provider_label(&entitlement.provider)),
        escape_html(&expiry_display),
        escape_html(&receipt_display),
    ));

    for plan in commercial_plans() {
        let hi = if plan.code == SKU_PASS_365D {
            " highlight"
        } else {
            ""
        };
        let cta_html = match plan.code {
            "free" => r#"<a href="/test?questions=40">立即免费体验 40 题</a>"#.to_string(),
            SKU_PASS_30D => format!(
                r##"<button type="button" class="primary" data-pick-sku="{SKU_PASS_30D}">选择 30 天使用权 ({})</button>"##,
                escape_html(plan.price_display)
            ),
            _ => format!(
                r##"<button type="button" class="primary" data-pick-sku="{SKU_PASS_365D}">选择 365 天使用权 ({})</button>"##,
                escape_html(plan.price_display)
            ),
        };
        html.push_str(&format!(
            r#"<article class="plan-card{hi}">
  <span class="tier-pill {}">{}</span>
  <h3>{}</h3>
  <div class="plan-price">{} <small style="font-size:13px;color:var(--muted)">{}</small></div>
  <p>{}</p>
  <ul style="flex:1">{}</ul>
  <div class="hero-actions" style="margin-top:8px">{cta_html}</div>
</article>"#,
            if plan.code == "free" {
                "tier-free"
            } else {
                "tier-pro"
            },
            escape_html(plan.badge),
            escape_html(plan.name),
            escape_html(plan.price_display),
            escape_html(plan.billing_note),
            escape_html(plan.summary),
            plan.highlights
                .iter()
                .map(|h| format!("<li>{}</li>", escape_html(h)))
                .collect::<String>()
        ));
    }

    let checkout_controls = if config.server_mode.is_public() && !entitlement.cloud_linked {
        format!(
            r#"<div class="notice-banner warn">为确保购买的 Pro 天数能绑定到你的个人账号并跨端通用，请先完成手机号登录。</div>
  <div class="hero-actions" style="margin-top:12px">
    <a class="primary" href="/auth?next={}">先手机号登录，再回来购买 →</a>
  </div>"#,
            encode_query_component("/pro")
        )
    } else {
        r#"<div class="checkout-controls">
    <label class="form-field" style="min-width:220px">
      <span>选择购买时长</span>
      <select id="checkout-sku">
        <option value="pass_365d" selected>Pro 365 天使用权（¥39.9 / 份，最划算）</option>
        <option value="pass_30d">Pro 30 天使用权（¥9.9 / 份）</option>
      </select>
    </label>
    <div class="form-field">
      <span>购买份数（支持多次叠加）</span>
      <div class="qty-stepper">
        <button type="button" id="qty-dec">−</button>
        <input id="checkout-qty" type="number" min="1" max="12" value="1" readonly>
        <button type="button" id="qty-inc">+</button>
      </div>
    </div>
    <div style="margin-left:auto;text-align:right">
      <div style="font-size:12.5px;color:var(--muted)">本次叠加 <b id="summary-days">365</b> 天使用权</div>
      <div style="font-size:24px;font-weight:800;color:var(--teal-dark)" id="summary-amount">¥39.90</div>
    </div>
  </div>
  <div class="hero-actions">
    <button type="button" class="pay-btn-alipay" id="btn-pay-alipay">支付宝支付</button>
    <button type="button" class="pay-btn-wechat" id="btn-pay-wechat">微信支付</button>
  </div>"#
            .to_string()
    };

    html.push_str(&format!(
        r##"</section>
<section id="pro-checkout" class="checkout-box">
  <h2>在线购买或叠加 Pro 使用权</h2>
  <p>支持一次买 1–12 份，也可随时再次购买，天数会在你当前有效到期时间上直接向后叠加；完全不涉及自动续费扣款。</p>
  {checkout_controls}
</section>
<div id="pay-modal-backdrop" class="pay-modal-backdrop" hidden>
  <div class="pay-modal" role="dialog" aria-modal="true" aria-labelledby="pay-modal-title">
    <div style="display:flex;justify-content:space-between;align-items:center">
      <h3 id="pay-modal-title" style="margin:0">扫码或拉起支付</h3>
      <button type="button" id="pay-modal-close">关闭</button>
    </div>
    <div id="pay-modal-meta" style="font-size:13px;color:var(--muted)"></div>
    <div id="pay-qr-box" class="qr-box"></div>
    <div id="pay-modal-status" class="notice-banner" style="margin:0">等待支付确认中（每 2 秒自动检测）...</div>
    <div class="hero-actions" style="justify-content:center">
      <a id="pay-open-link" class="primary" href="#" target="_blank" rel="noopener noreferrer" hidden>跳转到收银台 →</a>
      {sandbox_btn}
    </div>
  </div>
</div>
<script>
(()=>{{
  const skuEl=document.getElementById('checkout-sku');
  const qtyEl=document.getElementById('checkout-qty');
  const daysEl=document.getElementById('summary-days');
  const amtEl=document.getElementById('summary-amount');
  const syncSummary=()=>{{
    if(!skuEl||!qtyEl)return;
    const isYear=skuEl.value==='pass_365d';
    const q=Math.max(1,Math.min(12,Number(qtyEl.value||1)));
    qtyEl.value=q;
    daysEl.textContent=String(q*(isYear?{days_year}:{days_month}));
    amtEl.textContent='¥'+((q*(isYear?3990:990))/100).toFixed(2);
  }};
  document.querySelectorAll('[data-pick-sku]').forEach(b=>b.addEventListener('click',()=>{{
    if(skuEl){{skuEl.value=b.getAttribute('data-pick-sku');syncSummary();document.getElementById('pro-checkout')?.scrollIntoView({{behavior:'smooth'}});}}
  }}));
  skuEl?.addEventListener('change',syncSummary);
  document.getElementById('qty-dec')?.addEventListener('click',()=>{{qtyEl.value=Math.max(1,Number(qtyEl.value)-1);syncSummary();}});
  document.getElementById('qty-inc')?.addEventListener('click',()=>{{qtyEl.value=Math.min(12,Number(qtyEl.value)+1);syncSummary();}});
  syncSummary();

  const modal=document.getElementById('pay-modal-backdrop');
  const qrBox=document.getElementById('pay-qr-box');
  const meta=document.getElementById('pay-modal-meta');
  const statusEl=document.getElementById('pay-modal-status');
  const openLink=document.getElementById('pay-open-link');
  const simBtn=document.getElementById('pay-sandbox-btn');
  let activeOrder=null;
  let pollTimer=null;
  const closeModal=()=>{{modal.hidden=true;if(pollTimer){{clearInterval(pollTimer);pollTimer=null;}}}};
  document.getElementById('pay-modal-close')?.addEventListener('click',closeModal);

  const createOrder=async channel=>{{
    const sku_code=skuEl.value;
    const quantity=Number(qtyEl.value||1);
    const res=await fetch('/api/pay/orders',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify({{sku_code,quantity,channel}})}});
    const d=await res.json();
    if(!res.ok||!d.order_no){{
      if(res.status===401){{location.href='/auth?next=%2Fpro&notice=need_login';return;}}
      alert(d.message||'创建订单失败');
      return;
    }}
    activeOrder=d.order_no;
    meta.textContent=`订单号：${{d.order_no}} · ¥${{(d.amount_fen/100).toFixed(2)}}（+${{d.grant_days}} 天）`;
    qrBox.innerHTML=d.qr_svg||'<p style="padding:12px">请点击下方按钮前往收银台付款</p>';
    if(d.pay_url){{openLink.hidden=false;openLink.href=d.pay_url;}}else{{openLink.hidden=true;}}
    statusEl.textContent='等待支付完成中...';
    statusEl.className='notice-banner';
    modal.hidden=false;
    if(pollTimer)clearInterval(pollTimer);
    pollTimer=setInterval(async()=>{{
      if(!activeOrder)return;
      const r=await fetch('/api/pay/orders/'+encodeURIComponent(activeOrder));
      const st=await r.json();
      const orderStatus=st.order?.status||st.status;
      if(orderStatus==='paid'){{
        statusEl.textContent='✓ 支付已确认，权益已叠加，正在刷新页面...';
        clearInterval(pollTimer);
        setTimeout(()=>location.href='/pro?notice=activated',700);
      }}
    }},2000);
  }};
  document.getElementById('btn-pay-alipay')?.addEventListener('click',()=>createOrder('alipay_page'));
  document.getElementById('btn-pay-wechat')?.addEventListener('click',()=>createOrder('wechat_native'));
  simBtn?.addEventListener('click',async()=>{{
    if(!activeOrder)return;
    const r=await fetch('/api/pay/sandbox/complete',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify({{order_no:activeOrder}})}});
    const d=await r.json();
    if(r.ok&&d.ok){{
      statusEl.textContent='✓ 模拟支付完成，正在刷新页面...';
      setTimeout(()=>location.href='/pro?notice=activated',500);
    }}else{{statusEl.textContent=d.message||'模拟支付失败';statusEl.className='notice-banner warn';}}
  }});
}})();
</script>
<details id="license-activate" class="card" style="margin-top:18px">
  <summary style="cursor:pointer;font-weight:750;font-size:16px">我有礼品/线下兑换码（Ed25519 签名验证） ▾</summary>
  <p style="margin-top:8px">将 <code>MBTI-PRO-...</code> 时长兑换码粘贴至下方，通过签名验证后将为当前账号叠加对应天数。</p>
  <form class="form-grid" method="post" action="/pro/activate" style="margin-top:12px">
    <input type="hidden" name="next" value="{next_esc}">
    <div class="form-field">
      <label for="license-key-input">Pro 时长兑换码</label>
      <textarea id="license-key-input" name="license_key" required placeholder="粘贴完整兑换码，例如：MBTI-PRO-..." style="min-height:72px"></textarea>
    </div>
    <div class="hero-actions">
      <button class="primary" type="submit">验证并叠加天数</button>
    </div>
  </form>
</details>
<section class="card" style="margin-top:18px">
  <h2>免费版 vs Pro 使用权完整对比</h2>
  <div class="compare-table">
    <div class="compare-row"><b>测评深度</b><p>免费：40 题探索 + 基础四维画像</p><p>Pro：80 / 120 / 200 题递进校准 + 持续探索</p></div>
    <div class="compare-row"><b>报告深度</b><p>免费：核心画像、4 维、4 项子维度预览</p><p>Pro：20 项子维度、荣格八维雷达与阴影栈、Loop/Grip 脱困</p></div>
    <div class="compare-row"><b>职业与专栏</b><p>免费：16 型图鉴、专栏前 2 节、职业列表</p><p>Pro：96 专栏 576 节完整指南、84+ 细分职业深度说明书</p></div>
    <div class="compare-row"><b>关系与团队</b><p>免费：基础定级与总分、关系簿限 2 人</p><p>Pro：256 组双向沟通/误解翻译/修复脚本、无限关系簿、2–8 人团队</p></div>
    <div class="compare-row"><b>账号、档案与导出</b><p>免费：1 个本机档案 + 全端手机号同步 + JSON 备份</p><p>Pro：多档案、90 天成长日记、22 章 PDF/Word 报告与高清名片</p></div>
  </div>
</section>"##,
        checkout_controls = checkout_controls,
        sandbox_btn = if config.pay_sandbox {
            r#"<button type="button" id="pay-sandbox-btn">模拟支付成功（测试环境）</button>"#
        } else {
            ""
        },
        days_year = DAYS_PASS_365D,
        days_month = DAYS_PASS_30D,
        next_esc = escape_html(next_target)
    ));

    if !transactions.is_empty() {
        html.push_str(
            r#"<section class="card" style="margin-top:18px"><h2>近期权益变更记录</h2><div class="form-grid" style="margin-top:12px">"#,
        );
        for tx in transactions {
            html.push_str(&format!(
                r#"<div class="trait-box">
  <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap">
    <b>{} · {}</b>
    <small style="color:var(--muted)">{} · {}</small>
  </div>
  <p>{}（凭证：{}）</p>
</div>"#,
                escape_html(plan_label(&tx.plan_code)),
                escape_html(&tx.action),
                escape_html(provider_label(&tx.provider)),
                format_unix_date(tx.created_at),
                escape_html(&tx.note),
                escape_html(&mask_receipt_ref(&tx.receipt_ref))
            ));
        }
        html.push_str("</div></section>");
    }

    html.push_str(r#"<section class="card" style="margin-top:18px">
  <h2>常见问题（FAQ）</h2>
  <div class="faq-list">
    <details class="faq-item"><summary>1. 会自动扣费或强制续费吗？</summary><p>绝对不会。我们只提供「30 天（¥9.9）」和「365 天（¥39.9）」两种纯时长使用权，没有连续包月/包年、也不会在到期时自动扣费。到期后可按需再买，所有个人历史记录永久保留。</p></details>
    <details class="faq-item"><summary>2. 可以一次买多份、或者换新设备继续用吗？</summary><p>可以。多次购买（或单次买多份）会自动把天数叠加在当前到期时间之后。登录同一个手机号账号后，网页版、iOS、Android、平板和电脑端会自动同步你的全部数据与剩余 Pro 天数。</p></details>
    <details class="faq-item"><summary>3. 不同平台的支付渠道有什么区别？</summary><p>网页版、Android 与桌面端支持支付宝与微信直连支付；iOS / iPadOS App 内按照 App Store 规则使用 Apple In-App Purchase 结算并直接绑定到你当前登录的平台账号（支持切换平台账号后用同一 Apple ID 再次下单）。</p></details>
    <details class="faq-item"><summary>4. 到期或退款后数据会丢失吗？</summary><p>不会删除任何历史记录。到期后仅暂停 Pro 深度功能生成，过往报告、关系簿与打卡记录仍可查看并可免费导出 JSON 备份；如发生原路退款，对应订单增加的 Pro 天数将从有效期内扣减。</p></details>
  </div>
  <div class="disclosure-box">
    <b>购买透明说明：</b>Pro 30 天使用权（¥9.9）与 Pro 365 天使用权（¥39.9）均为一次性买断指定时长，无自动续订、到期不扣费。继续购买即表示同意 <a href="/terms" style="color:var(--teal-dark);font-weight:750">《服务与退款条款》</a> 与 <a href="/privacy" style="color:var(--teal-dark);font-weight:750">《隐私与科学边界》</a>。
  </div>
</section>"#);

    if entitlement.preview_switch_enabled {
        html.push_str(&format!(
            r#"<section class="card" style="margin-top:18px">
  <h2>开发体验视角切换（已通过环境变量启用）</h2>
  <p>当前环境允许在本地快速切换 Free / Pro 视角验证门禁展示；未开启该开关的公开部署不展示此面板。</p>
  <div class="hero-actions" style="margin-top:12px">
    <form method="post" action="/pro/mode" style="margin:0"><input type="hidden" name="tier" value="pro"><button class="{}" type="submit">切换为 Pro 完整视角</button></form>
    <form method="post" action="/pro/mode" style="margin:0"><input type="hidden" name="tier" value="free"><button class="{}" type="submit">切换为 Free 免费体验视角</button></form>
    <form method="post" action="/pro/mode" style="margin:0"><input type="hidden" name="tier" value="reset"><button type="submit">恢复默认策略</button></form>
  </div>
</section>"#,
            if is_pro { "primary" } else { "" },
            if !is_pro { "primary" } else { "" },
        ));
    }

    html.push_str("</main>");
    html.push_str(shell_end());
    html
}

pub fn render_pro_gate_page(
    gate: FeatureGate,
    entitlement: &EntitlementSnapshot,
    next_path: &str,
) -> String {
    let mut html = shell_start(
        &format!("Pro 权益解锁 | {}", gate.title()),
        Some(entitlement),
    );
    html.push_str(r#"<main class="content-page"><section class="content-intro"><p class="eyebrow">Pro 专业版功能</p><h1>此深度功能属于 MBTI Pro 专业版</h1></section>"#);
    html.push_str(&pro_lock_card(gate, entitlement, next_path));
    html.push_str(r#"<p style="margin-top:16px"><a href="/" style="color:var(--teal-dark);font-weight:850">← 返回首页继续免费体验 40 题与图鉴</a></p></main>"#);
    html.push_str(shell_end());
    html
}

pub fn render_privacy_page(
    entitlement: &EntitlementSnapshot,
    support_email: Option<&str>,
) -> String {
    let contact = support_email
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("请通过应用内反馈入口或官网公开联系渠道提交请求");
    let mut html = shell_start("MBTI | 隐私政策、跨端同步与科学边界", Some(entitlement));
    html.push_str(&format!(
        r#"<main class="content-page">
<section class="content-intro">
  <p class="eyebrow">隐私政策与科学边界</p>
  <h1>隐私政策、账号安全与科学使用边界</h1>
  <p>面向全端用户公开透明的隐私、账号实名与科学应用边界声明。请同时查阅 <a href="/terms" style="color:var(--teal-dark);font-weight:850">《服务条款与退款说明》</a>。</p>
</section>
<section class="report-grid">
  <article class="card">
    <h2>1. 手机号实名账号与数据主权</h2>
    <ul>
      <li>你可以免登录免费体验 40 题探索与本机存储；若注册跨端云账号，系统要求绑定有效手机号（用于身份实名校验、账号安全找回与防刷风控），可选附加邮箱与微信登录同样须完成手机号绑定。</li>
      <li>你在网页版、iOS、Android、平板和电脑端产生的数据经 HTTPS 加密同步至你本人账号隔离空间，绝不向任何第三方广告商出售或共享心理测评内容。</li>
      <li>你可随时在「档案与同步」页面导出全量 JSON 备份，或通过短信验证执行「一键注销账号」，永久清除云端记录并立即释放绑定手机号。</li>
    </ul>
  </article>
  <article class="card">
    <h2>2. 心理测量方法论与科学使用边界</h2>
    <ul>
      <li>MBTI 四维、20 项子维度、荣格八维与跨场景稳态 -A/-T 用于个人自我觉察、职业路径探索、学习策略调整与人际沟通翻译。</li>
      <li>本应用任何测评结果与建议均不构成临床心理诊断、精神医学评估、法律意见、医疗建议或投资建议，亦不得作为企业招聘淘汰的单一硬性标准。</li>
      <li>名人与作品角色分析仅作公开风格理解参考，不代表本人或版权方官方认证；关系协调度仅反映沟通习惯差异，不预测现实关系成败。</li>
    </ul>
  </article>
  <article class="card wide">
    <h2>3. 开源字体、支付安全与联系支持</h2>
    <p>导出文档内嵌基于 SIL Open Font License 1.1 的 Noto Sans SC 中文字体子集；支付均由支付宝、微信支付或 Apple StoreKit 官方通道处理，本站不留存你的银行卡或支付密码。</p>
    <p style="margin-top:8px"><b>隐私权利行使与售后联系：</b>{}</p>
  </article>
</section></main>"#,
        escape_html(contact)
    ));
    html.push_str(shell_end());
    html
}

pub fn render_terms_page(entitlement: &EntitlementSnapshot, support_email: Option<&str>) -> String {
    let contact = support_email
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("请通过购买渠道帮助入口或发行方联系渠道提交协助请求");
    let mut html = shell_start("MBTI | 服务条款与退款说明", Some(entitlement));
    html.push_str(&format!(
        r#"<main class="content-page">
<section class="content-intro">
  <p class="eyebrow">服务条款与使用权协议</p>
  <h1>服务条款、时长叠加规则与退款说明</h1>
  <p>使用本平台账号或购买 MBTI Pro 使用权前，请仔细阅读以下透明条款。</p>
</section>
<section class="report-grid">
  <article class="card">
    <h2>1. 免费服务与 Pro 使用权方案</h2>
    <ul>
      <li><b>免费体验版：</b>永久免费开放 40 题探索测评、16 型人格基础图鉴、256 组关系基础定级、最多 2 位关系簿记录、1 个本机档案与全量 JSON 备份恢复。</li>
      <li><b>Pro 30 天使用权（¥9.9）：</b>一次性购买授予 30 天全部 Pro 深度能力与全端云同步，不设自动续费。</li>
      <li><b>Pro 365 天使用权（¥39.9）：</b>一次性购买授予 365 天全部 Pro 深度能力与全端云同步，不设自动续费；可多次购买直接向后叠加天数。</li>
    </ul>
  </article>
  <article class="card">
    <h2>2. 非续费到期与多端账号规则</h2>
    <ul>
      <li>所有 Pro 使用权到期后均不会自动扣费，系统自动切回免费体验层，历史报告、关系簿、团队与打卡数据完整保留不删。</li>
      <li>通过网页版与 Android 端（支付宝 / 微信支付）购买的使用权直接计入当前登录账号，并在网页、iOS、Android、平板、电脑全端通用。</li>
      <li>通过 iOS / iPadOS App Store 购买的 Apple 非续期商品将经后端验签后记入购买时登录的平台账号；同一交易凭据不可重复或跨账号领取。</li>
    </ul>
  </article>
  <article class="card wide">
    <h2>3. 退款处理与合规限制</h2>
    <ul>
      <li>Apple App Store 订单退款遵循 Apple 官方退款政策；支付宝与微信支付订单退款由原支付渠道退回；任一渠道退款成功后，系统将在对应账号剩余有效期内扣回对应订单赋予的天数。</li>
      <li>兑换码仅限本人合理使用，严禁批量抓取、恶意刷短信验证码、接口攻击或商业倒卖。</li>
      <li>联系支持：<b>{}</b> · 返回 <a href="/pro" style="color:var(--teal-dark);font-weight:850">Pro 权益中心</a> 或 <a href="/privacy" style="color:var(--teal-dark);font-weight:850">隐私政策</a>。</li>
    </ul>
  </article>
</section></main>"#,
        escape_html(contact)
    ));
    html.push_str(shell_end());
    html
}
