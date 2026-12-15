pub use crate::app_css::CSS;

use crate::account_store::{AccountSnapshot, EntitlementTransaction, TeamMember};
use crate::assessment::{
    continuous_questions, normalize_question_count, staged_questions_for_count, ResultModel,
    StagedQuestion, CONTINUOUS_BASE_COUNT, CONTINUOUS_BATCH_SIZE, FACET_METAS,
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
use crate::server::ClientPlatform;
use crate::ui_charts::{
    avatar_url, render_cognitive_svg, render_history_trend_svg, render_scale, snapshot_draft_json,
    snapshot_profile_json,
};
use std::collections::{HashMap, HashSet};

struct AppPane {
    label: String,
    body: String,
}

impl AppPane {
    fn new(label: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            body: body.into(),
        }
    }
}

fn app_start(title: &str) -> String {
    format!(
        r#"<!doctype html><html lang="zh-CN" class="app-native"><head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
<title>{}</title><link rel="stylesheet" href="/assets/app-native.css"></head><body>
<header class="native-topbar"><a href="/" class="native-brand"><img src="/assets/mbti-icon.svg" alt=""><span><b>MBTI</b><small>专业人格探索</small></span></a><a href="/accounts" class="native-account-entry" aria-label="切换用户档案">档案</a></header>"#,
        escape_html(title)
    )
}

fn app_tabs(active: &str) -> String {
    let item = |href: &str, key: &str, label: &str, icon: &str, index: usize| {
        format!(
            r#"<a href="{}" class="{}" data-native-nav-index="{}"><i>{}</i><span>{}</span></a>"#,
            href,
            if key == active { "active" } else { "" },
            index,
            icon,
            label
        )
    };
    format!(
        r#"<nav class="native-tabbar" aria-label="App 主导航">{}{}{}{}</nav>"#,
        item("/", "home", "首页", "⌂", 0),
        item("/types", "types", "人格", "◇", 1),
        item("/compatibility", "compatibility", "关系", "♡", 2),
        item("/services", "services", "成长", "↗", 3),
    )
}

fn app_end() -> &'static str {
    r#"<script>
(() => {
  const panes = [...document.querySelectorAll('[data-native-pane]')];
  const tabs = [...document.querySelectorAll('[data-native-page]')];
  const key = `mbti-native-pane:${location.pathname}`;
  const scrollKey = index => `mbti-native-scroll:${location.pathname}:${index}`;
  const requestedPane = new URL(location.href).searchParams.get('pane');
  const storedPane = Number(sessionStorage.getItem(key) || 0);
  let current = Math.max(0, Math.min(requestedPane === null ? storedPane : Number(requestedPane), panes.length - 1));
  const incomingDirection = Number(sessionStorage.getItem('mbti-native-route-direction') || 0);
  sessionStorage.removeItem('mbti-native-route-direction');
  if (incomingDirection) document.documentElement.classList.add(incomingDirection < 0 ? 'native-enter-back' : 'native-enter-forward');
  let paneTrail = [];
  const rememberScroll = (pane, index) => sessionStorage.setItem(scrollKey(index), String(Math.round(pane.scrollTop)));
  panes.forEach((pane, index) => {
    let queued = false;
    pane.addEventListener('scroll', () => {
      if (queued) return;
      queued = true;
      requestAnimationFrame(() => {
        rememberScroll(pane, index);
        queued = false;
      });
    }, {passive:true});
  });
  const show = (index, direction = 0) => {
    current = Math.max(0, Math.min(index, panes.length - 1));
    panes.forEach((pane, paneIndex) => {
      pane.hidden = paneIndex !== current;
      pane.classList.toggle('forward', paneIndex === current && direction > 0);
      pane.classList.toggle('back', paneIndex === current && direction < 0);
    });
    tabs.forEach((tab, tabIndex) => tab.classList.toggle('active', tabIndex === current));
    sessionStorage.setItem(key, String(current));
    tabs[current]?.scrollIntoView({inline:'center', block:'nearest'});
    const saved = Number(sessionStorage.getItem(scrollKey(current)) || 0);
    if (panes[current]) panes[current].scrollTop = saved;
  };
  const navigatePane = (index, direction, focusId = '') => {
    const target = Math.max(0, Math.min(index, panes.length - 1));
    if (target !== current) paneTrail.push(current);
    show(target, direction || (target > current ? 1 : -1));
    if (focusId) requestAnimationFrame(() => document.getElementById(focusId)?.scrollIntoView({block:'start'}));
  };
  tabs.forEach((tab, index) => tab.addEventListener('click', () => navigatePane(index)));
  document.querySelectorAll('[data-native-open]').forEach(control => control.addEventListener('click', event => {
    event.preventDefault();
    navigatePane(Number(control.dataset.nativeOpen), 1, control.dataset.nativeFocus || '');
  }));
  document.querySelectorAll('[data-native-back]').forEach(control => control.addEventListener('click', () => {
    if (paneTrail.length) {
      show(paneTrail.pop(), -1);
    } else if (history.length > 1) {
      history.back();
    } else {
      location.assign('/history');
    }
  }));
  window.__mbtiHandleBack = () => {
    const openSheet = document.querySelector('[data-dismiss-on-back]:not([hidden])');
    if (openSheet) { openSheet.hidden = true; return true; }
    if (paneTrail.length) { show(paneTrail.pop(), -1); return true; }
    return false;
  };
  const deck = document.querySelector('.native-deck');
  let startX = 0, startY = 0, startTime = 0, startPointerId = null, ignoreSwipe = true;
  const isHorizontallyScrollable = node => {
    let el = node;
    while (el && el !== deck) {
      if (el.scrollWidth > el.clientWidth + 6) {
        const overflow = getComputedStyle(el).overflowX;
        if (overflow === 'auto' || overflow === 'scroll') return true;
      }
      el = el.parentElement;
    }
    return false;
  };
  deck?.addEventListener('pointerdown', event => {
    if (event.button !== 0 || panes.length <= 1) { ignoreSwipe = true; return; }
    const interactive = event.target.closest('input, textarea, select, button, a, label, .native-svg-wrap, .svg-chart-wrap, .native-chip-scroll, .native-route-tabs, .native-pager, [data-no-swipe]');
    if (interactive || isHorizontallyScrollable(event.target)) { ignoreSwipe = true; return; }
    ignoreSwipe = false;
    startPointerId = event.pointerId;
    startX = event.clientX;
    startY = event.clientY;
    startTime = Date.now();
  });
  deck?.addEventListener('pointercancel', () => { ignoreSwipe = true; startPointerId = null; });
  deck?.addEventListener('pointerup', event => {
    if (ignoreSwipe || event.pointerId !== startPointerId) return;
    ignoreSwipe = true;
    startPointerId = null;
    const dx = event.clientX - startX;
    const dy = event.clientY - startY;
    if (Math.abs(dx) > 56 && Math.abs(dx) > Math.abs(dy) * 1.65 && (Date.now() - startTime) < 700) {
      const target = current + (dx < 0 ? 1 : -1);
      if (target >= 0 && target < panes.length) navigatePane(target, dx < 0 ? 1 : -1);
    }
  });
  let leaving = false;
  document.addEventListener('click', event => {
    if (leaving) { event.preventDefault(); return; }
    const link = event.target.closest('a[href]');
    if (!link || link.target || link.hasAttribute('download')) return;
    const target = new URL(link.href, location.href);
    if (target.origin !== location.origin || target.href === location.href) return;
    if (
      target.pathname.endsWith('/export.pdf') ||
      target.pathname.endsWith('/export.docx') ||
      target.pathname.endsWith('/backup.json') ||
      target.searchParams.has('download')
    ) return;
    event.preventDefault();
    leaving = true;
    panes.forEach(rememberScroll);
    const currentNav = document.querySelector('.native-tabbar a.active[data-native-nav-index]');
    const targetNav = link.closest('[data-native-nav-index]');
    const currentIndex = Number(currentNav?.dataset.nativeNavIndex);
    const targetIndex = Number(targetNav?.dataset.nativeNavIndex);
    const direction = Number.isFinite(currentIndex) && Number.isFinite(targetIndex) && targetIndex !== currentIndex
      ? (targetIndex > currentIndex ? 1 : -1)
      : 1;
    sessionStorage.setItem('mbti-native-route-direction', String(direction));
    document.documentElement.classList.add(direction < 0 ? 'native-leaving-back' : 'native-leaving-forward');
    setTimeout(() => location.assign(target.href), 60);
  });
  document.querySelectorAll('textarea[name="proof_note"]').forEach(ta => {
    const min = Number(ta.getAttribute('minlength') || 8);
    const hint = document.createElement('small');
    hint.className = 'proof-counter';
    const sync = () => {
      const len = ta.value.trim().length;
      if (len >= min) {
        hint.textContent = `✓ 已输入 ${len} 字（已满足至少 ${min} 字）`;
        hint.classList.add('ok');
      } else {
        hint.textContent = `已输入 ${len} 字，还差 ${min - len} 字（至少 ${min} 字）`;
        hint.classList.remove('ok');
      }
    };
    ta.after(hint);
    ta.addEventListener('input', sync);
    sync();
  });
  addEventListener('pagehide', () => panes.forEach(rememberScroll));
  show(current);
})();
</script></body></html>"#
}

fn render_page(
    title: &str,
    active: &str,
    route_tabs: Option<String>,
    panes: Vec<AppPane>,
) -> String {
    let mut html = app_start(title);
    html.push_str(&format!(
        r#"<main class="native-main{}">"#,
        if route_tabs.is_some() {
            " has-routes"
        } else {
            ""
        }
    ));
    if let Some(route_tabs) = route_tabs {
        html.push_str(&route_tabs);
    }
    if panes.len() > 1 {
        html.push_str(r#"<nav class="native-pager" aria-label="内容分页">"#);
        for (index, pane) in panes.iter().enumerate() {
            html.push_str(&format!(
                r#"<button type="button" data-native-page="{index}">{}</button>"#,
                escape_html(&pane.label)
            ));
        }
        html.push_str("</nav>");
    }
    html.push_str(r#"<div class="native-deck">"#);
    for (index, pane) in panes.iter().enumerate() {
        html.push_str(&format!(
            r#"<section class="native-window" data-native-pane="{index}"{}>{}</section>"#,
            if index == 0 { "" } else { " hidden" },
            pane.body
        ));
    }
    html.push_str("</div></main>");
    html.push_str(&app_tabs(active));
    html.push_str(app_end());
    html
}

fn app_heading(kicker: &str, title: &str, body: &str) -> String {
    format!(
        r#"<header class="native-window-head"><small>{}</small><h1>{}</h1><p>{}</p></header>"#,
        escape_html(kicker),
        escape_html(title),
        escape_html(body)
    )
}

fn avatar_image(kind: &str, class_name: &str) -> String {
    let p = profile_for(kind);
    format!(
        r#"<img class="{class_name}" src="{}" alt="{} · {}" loading="lazy" decoding="async">"#,
        avatar_url(kind),
        escape_html(kind),
        escape_html(p.avatar_name),
    )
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

fn native_pro_lock(
    gate: FeatureGate,
    entitlement: &EntitlementSnapshot,
    next_path: &str,
) -> String {
    let encoded_next = encode_query_component(next_path);
    let preview_form = if entitlement.preview_switch_enabled {
        format!(
            r#"<form method="post" action="/pro/mode" style="margin:0;flex:1">
      <input type="hidden" name="tier" value="pro">
      <input type="hidden" name="next" value="{}">
      <button class="native-secondary" style="width:100%" type="submit">切到 Pro 视角</button>
    </form>"#,
            escape_html(next_path)
        )
    } else {
        String::new()
    };
    format!(
        r#"<div class="native-lock-card">
  <span class="native-badge tier-free">Pro 专业版解锁</span>
  <b style="margin-top:6px">{}</b>
  <p>{}</p>
  <div style="display:flex;gap:8px;flex-wrap:wrap">
    <a class="native-primary" style="margin:0;flex:1" href="/pro?next={encoded_next}&amp;gate={}">升级 Pro 解锁 →</a>
    {preview_form}
  </div>
</div>"#,
        escape_html(gate.title()),
        escape_html(gate.summary()),
        gate.code()
    )
}

// ==================== Home ====================
pub fn render_home_page(
    snapshot: Option<&AccountSnapshot>,
    entitlement: &EntitlementSnapshot,
) -> String {
    let is_pro = entitlement.tier == PlanTier::Pro;
    let options = [
        (40, "核心探索", "约 6 分钟", "四维核心偏好"),
        (80, "稳定复核", "约 12 分钟", "跨场景与 20 子维度"),
        (120, "深度辨析", "约 18 分钟", "边界与八维校准"),
        (200, "完整校准", "约 30 分钟", "反向校准与持续入口"),
    ];
    let continuous_card = snapshot
        .and_then(|value| value.best.as_ref())
        .filter(|best| best.question_count >= CONTINUOUS_BASE_COUNT)
        .map(|_| r#"<a id="native-continuous-card" class="native-continuous-card" href="/test?continuous=1" hidden><small>持续探索</small><strong>∞</strong><div><b>持续探索</b><span>每完成一组新情境，立即更新人格画像。</span><em><strong id="native-continuous-count"></strong> 道已完成 · 题库持续更新中</em></div><i>继续 →</i></a>"#)
        .unwrap_or_default();

    let mut body = format!(
        r#"<div id="native-guest-home" class="native-home-state"><div class="native-home-hero"><small>今日探索 · {}</small><h1>更了解自己，<br>也更从容地理解他人。</h1><p>四层递进测评 · 20 子维度 · 84+ 职业 · 256 关系</p></div><div class="native-home-title"><b>选择测评深度</b><a href="/history">测评记录 →</a></div><div class="native-depth-list">"#,
        if is_pro {
            "Pro 专业版"
        } else {
            "免费体验"
        }
    );
    for (count, name, duration, summary) in options {
        let pro_tag = if count > 40 && !is_pro {
            "Pro →"
        } else {
            "→"
        };
        body.push_str(&format!(
            r#"<a href="/test?questions={count}" aria-label="{count} {name}"><strong>{count}</strong><span><b>{name}</b><small>{duration} · {summary}</small></span><i>{pro_tag}</i></a>"#
        ));
    }
    body.push_str(&r#"</div><div class="native-tools-strip"><a href="/careers">职业库</a><a href="/circle">关系簿</a><a href="/team">团队分析</a><a href="/journal">成长打卡</a></div></div>
<div id="native-member-home" class="native-member-home" hidden>
  <a class="native-active-account" href="/accounts"><span>当前档案</span><b id="native-account-name"></b><i>切换 ›</i></a>
  <div class="native-member-card"><a id="native-member-avatar-link" class="native-member-avatar-link" href="/history" aria-label="查看人格报告"><img id="native-member-avatar" src="" alt=""></a><div><small>我的人格</small><strong id="native-member-kind"></strong><b id="native-member-name"></b><span><i id="native-member-confidence"></i> 倾向清晰度 · <i id="native-member-count"></i> 题</span></div><a id="native-member-report" href="/history">查看报告 →</a></div>
  <div class="native-home-title"><b id="native-member-path-title">继续提高测评深度</b><a href="/history">测评记录 →</a></div>
  <div id="native-member-depths" class="native-depth-list native-member-depths">
    <a data-member-depth="40"><strong>40</strong><span><b>核心探索</b><small></small></span><i></i></a>
    <a data-member-depth="80"><strong>80</strong><span><b>稳定复核</b><small></small></span><i></i></a>
    <a data-member-depth="120"><strong>120</strong><span><b>深度辨析</b><small></small></span><i></i></a>
    <a data-member-depth="200"><strong>200</strong><span><b>完整校准</b><small></small></span><i></i></a>
  </div>
  __CONTINUOUS_CARD__
  <div class="native-tools-strip"><a id="native-member-careers" href="/careers">职业库</a><a href="/circle">关系簿</a><a href="/team">团队分析</a><a id="native-member-journal" href="/journal">成长打卡</a></div>
</div>
<script>(()=>{
const profile=__PROFILE__;
const valid=/^(INTJ|INTP|ENTJ|ENTP|INFJ|INFP|ENFJ|ENFP|ISTJ|ISFJ|ESTJ|ESFJ|ISTP|ISFP|ESTP|ESFP)$/.test(profile.kind||'');
if(!valid||!Number(profile.completedCount))return;
const completed=Number(profile.completedCount);document.getElementById('native-guest-home').hidden=true;
const member=document.getElementById('native-member-home');member.hidden=false;
document.getElementById('native-account-name').textContent=profile.accountName||'我的档案';
const mc=document.getElementById('native-member-careers');if(mc)mc.href=`/careers?kind=${profile.kind}`;
const mj=document.getElementById('native-member-journal');if(mj)mj.href=`/journal?kind=${profile.kind}`;
const avatar=document.getElementById('native-member-avatar');avatar.src=`/assets/personality-avatars/${profile.kind.toLowerCase()}.webp`;avatar.alt=`${profile.kind} 人格化身`;
document.getElementById('native-member-kind').textContent=profile.kind;document.getElementById('native-member-name').textContent=profile.name||'人格画像';const confidence=Number(profile.confidence);document.getElementById('native-member-confidence').textContent=`${Number.isFinite(confidence)?confidence:'--'}%`;document.getElementById('native-member-count').textContent=completed;
const reportPath=profile.reportPath||'/history';const overviewPath=reportPath.startsWith('/report/')?`${reportPath}?pane=0`:reportPath;
document.getElementById('native-member-report').href=overviewPath;document.getElementById('native-member-avatar-link').href=overviewPath;
const next=[40,80,120,200].find(count=>count>completed);
const draftCount=Number(profile.draftCount)||0;const hasDraft=draftCount>completed;
if(hasDraft)document.getElementById('native-member-path-title').textContent='继续未完成测评';
if(completed>=200){document.getElementById('native-member-path-title').textContent=completed>200?'持续探索进行中':'完整测评已完成';member.classList.add('complete');const card=document.getElementById('native-continuous-card');if(card){card.hidden=false;document.getElementById('native-continuous-count').textContent=completed;}}
document.querySelectorAll('[data-member-depth]').forEach(link=>{const count=Number(link.dataset.memberDepth);const detail=link.querySelector('small');const action=link.querySelector('i');if(count<=completed){link.href=overviewPath;link.classList.add('done');detail.textContent=count===completed?'当前人格基线':'已被更深结果覆盖';action.textContent='✓';}else{const isDraft=count===draftCount;const answered=Math.max(completed,Math.min(Number(profile.draftAnsweredCount)||0,count));link.href=`/test?questions=${count}&upgrade=1`;detail.textContent=isDraft?`还需补充 ${count-answered} 道新题`:`只需补充 ${count-completed} 道新题`;action.textContent=isDraft?'继续 →':count===next?'升级 →':'→';if(isDraft||count===next)link.classList.add('next');}});
})()</script>"#
        .replace("__CONTINUOUS_CARD__", continuous_card)
        .replace("__PROFILE__", &snapshot_profile_json(snapshot)));
    render_page("MBTI", "home", None, vec![AppPane::new("首页", body)])
}

// ==================== History ====================
pub fn render_history_page(
    snapshot: Option<&AccountSnapshot>,
    _entitlement: &EntitlementSnapshot,
) -> String {
    let mut body = app_heading(
        "测评记录与趋势",
        "测评记录与趋势",
        "所有记录仅保存在你的设备本地；完成 2 次以上测评将自动呈现四维演变趋势图。",
    );
    body.push_str(&format!(
        r#"<a class="native-active-account" href="/accounts"><span>当前档案</span><b>{}</b><i>切换 ›</i></a>"#,
        escape_html(snapshot.map(|v| v.active.display_name.as_str()).unwrap_or("我的档案"))
    ));
    let assessments = snapshot
        .map(|v| v.assessments.as_slice())
        .unwrap_or_default();
    if let Some(trend_svg) = render_history_trend_svg(assessments) {
        body.push_str(&format!(
            r#"<div class="native-svg-wrap">{trend_svg}</div>"#
        ));
    }
    body.push_str("<div class=\"native-history-list\">");
    for item in assessments {
        let profile = profile_for(&item.kind);
        body.push_str(&format!(
            r#"<a href="/report/{}?pane=0"><span class="native-avatar-thumb">{}<b>{}</b></span><div><b>{} · {}</b><small>{} 题 · 倾向清晰度 {}%</small><time>已保存在本地 · 点击查看深度报告</time></div><i>→</i></a>"#,
            escape_html(&item.report_id),
            avatar_image(&item.kind, "native-history-avatar"),
            escape_html(&item.kind),
            escape_html(&item.kind),
            escape_html(profile.name),
            item.question_count,
            item.confidence,
        ));
    }
    body.push_str("</div>");
    if assessments.is_empty() {
        body.push_str(r#"<div class="native-empty-state"><b>还没有测评记录</b><p>完成首次测评后，结果会自动保存在当前档案。</p><a class="native-primary" href="/test?questions=40">开始首次测评</a></div>"#);
    } else {
        body.push_str(r#"<div class="native-history-next"><div><b>建立新的观察记录</b><p>再次测评会保留为独立记录，便于比较不同阶段的倾向变化。</p></div><a class="native-primary" href="/test?questions=40&restart=1">开始新的测评</a></div>"#);
    }
    render_page(
        "测评记录",
        "home",
        Some(r#"<div class="native-history-bar"><a href="/">‹ 首页</a><span>报告不会因返回而消失</span></div>"#.to_string()),
        vec![AppPane::new("记录", body)],
    )
}

pub fn render_auth_page(
    _platform: ClientPlatform,
    entitlement: &EntitlementSnapshot,
    debug_code: bool,
    next: &str,
    ticket: Option<&str>,
    notice: Option<&str>,
    error: Option<&str>,
) -> String {
    let mut body = app_heading(
        "统一通行证",
        if ticket.is_some() {
            "绑定手机号完成登录"
        } else {
            "手机号登录与跨端同步"
        },
        "一个手机号通行网页、iOS、Android、平板与电脑，自动同步数据与 Pro 天数。",
    );

    if let Some(msg) = notice {
        let text = match msg {
            "logged_out" => "你已安全退出当前云端账号。",
            "deleted" => "账号已永久注销，手机号已释放。",
            "need_login" => "请先登录手机号账号后再开通 Pro 使用权。",
            other => other,
        };
        body.push_str(&format!(
            r#"<div class="native-notice">{}</div>"#,
            escape_html(text)
        ));
    }
    if let Some(err) = error {
        body.push_str(&format!(
            r#"<div class="native-notice warn">⚠ {}</div>"#,
            escape_html(err)
        ));
    }

    if entitlement.cloud_linked && ticket.is_none() {
        let phone = if entitlement.phone_masked.is_empty() {
            "已登录账号"
        } else {
            entitlement.phone_masked.as_str()
        };
        body.push_str(&format!(
            r#"<div class="native-cloud-card"><b>当前已登录：{}</b><p style="margin:6px 0 12px;font-size:12px;color:var(--muted)">云端数据与 Pro 时长已关联到此手机号。</p><a class="native-primary" style="margin:0" href="{}">继续访问 →</a></div>"#,
            escape_html(phone),
            escape_html(next)
        ));
        return render_page(
            "账号登录",
            "home",
            Some(r#"<div class="native-history-bar"><a href="/accounts">‹ 档案</a><span>已登录</span></div>"#.to_string()),
            vec![AppPane::new("账号", body)],
        );
    }

    if let Some(tk) = ticket.filter(|s| !s.trim().is_empty()) {
        body.push_str(&format!(
            r#"<div id="app-auth-fb" class="native-notice" hidden></div>
<div id="app-auth-dbg" class="native-code-hint" hidden></div>
<form id="app-bind-form" class="native-filter-form">
  <input type="hidden" name="ticket" value="{}">
  <label style="font-size:12px;font-weight:800">输入 11 位手机号</label>
  <input id="app-bind-phone" type="tel" required placeholder="如 13800138000">
  <div class="native-sms-row">
    <input id="app-bind-code" inputmode="numeric" maxlength="6" required placeholder="6 位短信验证码">
    <button type="button" class="native-secondary" id="app-send-bind">获取验证码</button>
  </div>
  <button class="native-primary" type="submit" style="margin-top:6px">验证并完成登录</button>
</form>
<a class="native-secondary" style="width:100%" href="/auth?next={}">← 重新选择登录方式</a>
<script>
(()=>{{
  const nextUrl={:?};
  const dbgOn={};
  const fb=document.getElementById('app-auth-fb');
  const dbg=document.getElementById('app-auth-dbg');
  const show=(m,w)=>{{fb.hidden=false;fb.textContent=m;fb.className=w?'native-notice warn':'native-notice';}};
  const btn=document.getElementById('app-send-bind');
  btn?.addEventListener('click',async()=>{{
    const phone=document.getElementById('app-bind-phone').value.trim();
    if(!phone){{show('请先输入手机号',true);return;}}
    btn.disabled=true;
    const r=await fetch('/api/auth/sms/send',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify({{phone,purpose:'bind_phone'}})}});
    const d=await r.json();
    if(!r.ok){{show(d.message||'发送失败',true);btn.disabled=false;return;}}
    show('验证码已发送，请注意查收。',false);
    if(dbgOn&&d.debug_code){{dbg.hidden=false;dbg.textContent='测试验证码：'+d.debug_code;}}
    let s=Number(d.retry_after_sec||d.cooldown_sec||60);
    const t=setInterval(()=>{{s-=1;if(s<=0){{clearInterval(t);btn.disabled=false;btn.textContent='重发';}}else{{btn.textContent=s+'s';}}}},1000);
  }});
  document.getElementById('app-bind-form')?.addEventListener('submit',async e=>{{
    e.preventDefault();
    const ticket=e.target.ticket.value;
    const phone=document.getElementById('app-bind-phone').value.trim();
    const code=document.getElementById('app-bind-code').value.trim();
    const r=await fetch('/api/auth/bind-phone',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify({{ticket,phone,code}})}});
    const d=await r.json();
    if(r.ok){{location.href=nextUrl;}}else{{show(d.message||'绑定失败',true);}}
  }});
}})();
</script>"#,
            escape_html(tk),
            encode_query_component(next),
            next,
            if debug_code { "true" } else { "false" }
        ));
        return render_page(
            "绑定手机号",
            "home",
            Some(r#"<div class="native-history-bar"><a href="/auth">‹ 返回</a><span>必选手机号校验</span></div>"#.to_string()),
            vec![AppPane::new("绑定手机", body)],
        );
    }

    body.push_str(&format!(
        r#"<div class="native-auth-tabs">
  <button type="button" class="native-auth-tab active" data-app-tab="sms">验证码登录</button>
  <button type="button" class="native-auth-tab" data-app-tab="pwd">密码登录</button>
  <button type="button" class="native-auth-tab" data-app-tab="email">邮箱入口</button>
</div>
<div id="app-auth-fb" class="native-notice" hidden></div>
<div id="app-auth-dbg" class="native-code-hint" hidden></div>
<form id="app-sms-form" class="native-filter-form native-auth-panel" data-app-panel="sms">
  <input id="app-sms-phone" type="tel" required placeholder="11 位手机号（新号码自动注册）">
  <div class="native-sms-row">
    <input id="app-sms-code" inputmode="numeric" maxlength="6" required placeholder="6 位短信验证码">
    <button type="button" class="native-secondary" id="app-send-sms">获取验证码</button>
  </div>
  <button class="native-primary" type="submit" style="margin-top:4px">登录 / 注册</button>
</form>
<form id="app-pwd-form" class="native-filter-form native-auth-panel" data-app-panel="pwd" hidden>
  <input id="app-pwd-id" required placeholder="手机号或已绑邮箱">
  <input id="app-pwd-sec" type="password" required placeholder="登录密码">
  <button class="native-primary" type="submit" style="margin-top:4px">密码登录</button>
</form>
<form id="app-email-form" class="native-filter-form native-auth-panel" data-app-panel="email" hidden>
  <input id="app-email-addr" type="email" required placeholder="邮箱地址">
  <input id="app-email-pwd" type="password" placeholder="密码（首次入口留空，下一步绑手机）">
  <button class="native-primary" type="submit" style="margin-top:4px">继续并验证手机号</button>
</form>
<div class="native-storage-note"><b>隐私与登录说明</b><p>不登录也可完整免费使用本机 40 题与单档案存储；登录后可将本机游客记录合并至个人云账号。查看 <a href="/privacy" style="color:var(--teal-dark)">隐私政策</a></p></div>
<script>
(()=>{{
  const nextUrl={:?};
  const dbgOn={};
  const fb=document.getElementById('app-auth-fb');
  const dbg=document.getElementById('app-auth-dbg');
  const show=(m,w)=>{{fb.hidden=false;fb.textContent=m;fb.className=w?'native-notice warn':'native-notice';}};
  document.querySelectorAll('[data-app-tab]').forEach(b=>b.addEventListener('click',()=>{{
    const t=b.getAttribute('data-app-tab');
    document.querySelectorAll('[data-app-tab]').forEach(x=>x.classList.toggle('active',x===b));
    document.querySelectorAll('[data-app-panel]').forEach(p=>{{p.hidden=p.getAttribute('data-app-panel')!==t;}});
  }}));
  const btn=document.getElementById('app-send-sms');
  btn?.addEventListener('click',async()=>{{
    const phone=document.getElementById('app-sms-phone').value.trim();
    if(!phone){{show('请先输入手机号',true);return;}}
    btn.disabled=true;
    const r=await fetch('/api/auth/sms/send',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify({{phone,purpose:'login'}})}});
    const d=await r.json();
    if(!r.ok){{show(d.message||'发送失败',true);btn.disabled=false;return;}}
    show('验证码已发送。',false);
    if(dbgOn&&d.debug_code){{dbg.hidden=false;dbg.textContent='测试验证码：'+d.debug_code;}}
    let s=Number(d.retry_after_sec||d.cooldown_sec||60);
    const t=setInterval(()=>{{s-=1;if(s<=0){{clearInterval(t);btn.disabled=false;btn.textContent='重发';}}else{{btn.textContent=s+'s';}}}},1000);
  }});
  document.getElementById('app-sms-form')?.addEventListener('submit',async e=>{{
    e.preventDefault();
    const phone=document.getElementById('app-sms-phone').value.trim();
    const code=document.getElementById('app-sms-code').value.trim();
    const r=await fetch('/api/auth/login/sms',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify({{phone,code}})}});
    const d=await r.json();
    if(r.ok){{location.href=nextUrl;}}else{{show(d.message||'登录失败',true);}}
  }});
  document.getElementById('app-pwd-form')?.addEventListener('submit',async e=>{{
    e.preventDefault();
    const identifier=document.getElementById('app-pwd-id').value.trim();
    const password=document.getElementById('app-pwd-sec').value;
    const r=await fetch('/api/auth/login/password',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify({{identifier,password}})}});
    const d=await r.json();
    if(r.ok){{location.href=nextUrl;}}else{{show(d.message||'登录失败',true);}}
  }});
  document.getElementById('app-email-form')?.addEventListener('submit',async e=>{{
    e.preventDefault();
    const email=document.getElementById('app-email-addr').value.trim();
    const password=document.getElementById('app-email-pwd').value;
    const r=await fetch('/api/auth/email/start',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify({{email,password:password||''}})}});
    const d=await r.json();
    if(r.ok){{
      if(d.next_step==='bind_phone'&&d.ticket){{
        location.href='/auth?ticket='+encodeURIComponent(d.ticket)+'&next='+encodeURIComponent(nextUrl);
      }}else{{location.href=nextUrl;}}
    }}else{{show(d.message||'校验失败',true);}}
  }});
}})();
</script>"#,
        next,
        if debug_code { "true" } else { "false" }
    ));

    render_page(
        "登录 / 注册",
        "home",
        Some(r#"<div class="native-history-bar"><a href="/accounts">‹ 档案</a><span>手机号跨端账号</span></div>"#.to_string()),
        vec![AppPane::new("账号登录", body)],
    )
}

// ==================== Accounts & JSON Backup ====================
pub fn render_accounts_page(
    snapshot: &AccountSnapshot,
    entitlement: &EntitlementSnapshot,
    notice: Option<&str>,
    error: Option<&str>,
) -> String {
    let is_pro = entitlement.tier == PlanTier::Pro;
    let mut body = app_heading(
        "云账号与档案",
        "跨端同步与本地档案",
        "登录手机号即可跨设备同步全部测评与 Pro 天数；本地始终保有独立数据库与全量 JSON 备份。",
    );
    if let Some(msg) = notice {
        let (is_warn, text) = match msg {
            "renamed" => (false, "档案名称已更新。"),
            "deleted" => (false, "选定档案已安全删除。"),
            "restored" => (false, "JSON 备份已校验并成功恢复。"),
            "synced" => (false, "✓ 已完成云端增量同步。"),
            "pro_limit" => (
                true,
                "免费体验版支持维护 1 个独立档案（含无限次测评与永久免费 JSON 备份）。升级 Pro 可新建多个独立档案。",
            ),
            _ => (false, "操作已完成。"),
        };
        body.push_str(&format!(
            r#"<div class="native-notice{}">{}</div>"#,
            if is_warn { " warn" } else { "" },
            text
        ));
    }
    if let Some(err) = error {
        let msg = match err {
            "invalid_backup" => "备份 JSON 格式无效或文件已损坏，未对现有数据做任何修改。",
            other => other,
        };
        body.push_str(&format!(
            r#"<div class="native-notice warn">⚠ {}</div>"#,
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
            "未绑定"
        } else {
            entitlement.email.as_str()
        };
        let pro_label = if is_pro {
            format!("Pro 剩 {} 天", entitlement.remaining_days)
        } else {
            "免费版".to_string()
        };
        body.push_str(&format!(
            r#"<section class="native-cloud-card">
  <header>
    <div><span class="native-badge tier-pro">已登录云账号</span><b style="display:block;margin-top:4px;font-size:15px">{}</b></div>
    <span class="native-badge {}">{}</span>
  </header>
  <p style="margin:6px 0 10px;font-size:11.5px;color:var(--muted)">附加邮箱：{}</p>
  <div id="app-cloud-msg" class="native-notice" hidden></div>
  <div style="display:grid;grid-template-columns:1fr 1fr;gap:8px">
    <button type="button" class="native-primary" id="app-sync-now" style="margin:0">立即同步云端</button>
    <button type="button" class="native-secondary" id="app-logout-btn">退出登录</button>
  </div>
  <details style="margin-top:10px">
    <summary style="font-size:12px;font-weight:800;color:var(--teal-dark);cursor:pointer">绑定邮箱 / 设置登录密码 ▾</summary>
    <form id="app-bind-email-form" class="native-filter-form" style="margin-top:8px">
      <div class="native-sms-row">
        <input id="app-extra-email" type="email" required placeholder="附加邮箱（可选）">
        <button type="submit" class="native-secondary">保存邮箱</button>
      </div>
    </form>
    <form id="app-set-pwd-form" class="native-filter-form">
      <div class="native-sms-row">
        <input id="app-new-pwd" type="password" minlength="8" required placeholder="新密码（至少 8 位）">
        <button type="button" class="native-secondary" id="app-send-pwd-sms">发短信</button>
      </div>
      <div class="native-sms-row">
        <input id="app-pwd-code" inputmode="numeric" maxlength="6" required placeholder="6 位验证码">
        <button type="submit" class="native-secondary">确认设密码</button>
      </div>
    </form>
  </details>
  <details class="native-danger-zone">
    <summary>一键注销云端账号（永久清除并释放手机号）</summary>
    <p style="margin:6px 0;font-size:11px;color:var(--muted)">注销后云端数据与剩余 Pro 天数将被永久清除。</p>
    <form id="app-del-form" class="native-filter-form" style="margin:0">
      <div class="native-sms-row">
        <input id="app-del-code" inputmode="numeric" maxlength="6" required placeholder="短信验证码">
        <button type="button" class="native-secondary" id="app-send-del-sms">发验证码</button>
      </div>
      <input id="app-del-phrase" required placeholder="输入口令：注销账号">
      <button type="submit" class="native-secondary" style="color:#dc2626;border-color:#fecaca">确认永久注销账号</button>
    </form>
  </details>
  <script>
  (()=>{{
    const box=document.getElementById('app-cloud-msg');
    const show=(m,w)=>{{box.hidden=false;box.textContent=m;box.className=w?'native-notice warn':'native-notice';}};
    document.getElementById('app-sync-now')?.addEventListener('click',async()=>{{
      const r=await fetch('/api/sync/now',{{method:'POST'}});
      const d=await r.json();
      if(r.ok){{show(`✓ 同步完成（+${{d.pushed_count||0}} / ↓${{d.pulled_count||0}}）`,false);}}else{{show(d.message||'同步失败',true);}}
    }});
    document.getElementById('app-logout-btn')?.addEventListener('click',async()=>{{
      await fetch('/api/auth/logout',{{method:'POST'}});
      location.href='/auth?notice=logged_out';
    }});
    document.getElementById('app-bind-email-form')?.addEventListener('submit',async e=>{{
      e.preventDefault();
      const email=document.getElementById('app-extra-email').value.trim();
      const r=await fetch('/api/auth/email/bind',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify({{email}})}});
      const d=await r.json();
      if(r.ok&&d.ok){{show('✓ 附加邮箱已绑定',false);}}else{{show(d.message||'失败',true);}}
    }});
    const sendP=async p=>{{
      const r=await fetch('/api/auth/sms/send',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify({{phone:'',use_session_phone:true,purpose:p}})}});
      const d=await r.json();
      if(r.ok){{show('验证码已发送'+(d.debug_code?'（测试：'+d.debug_code+'）':''),false);}}else{{show(d.message||'失败',true);}}
    }};
    document.getElementById('app-send-pwd-sms')?.addEventListener('click',()=>sendP('reset_pwd'));
    document.getElementById('app-set-pwd-form')?.addEventListener('submit',async e=>{{
      e.preventDefault();
      const new_password=document.getElementById('app-new-pwd').value;
      const code=document.getElementById('app-pwd-code').value.trim();
      const r=await fetch('/api/auth/password/set',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify({{new_password,code}})}});
      const d=await r.json();
      if(r.ok&&d.ok){{show('✓ 密码已更新',false);}}else{{show(d.message||'失败',true);}}
    }});
    document.getElementById('app-send-del-sms')?.addEventListener('click',()=>sendP('delete_account'));
    document.getElementById('app-del-form')?.addEventListener('submit',async e=>{{
      e.preventDefault();
      const code=document.getElementById('app-del-code').value.trim();
      const confirm_phrase=document.getElementById('app-del-phrase').value.trim();
      const r=await fetch('/api/auth/delete-account',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify({{code,confirm_phrase}})}});
      const d=await r.json();
      if(r.ok&&d.ok){{location.href='/auth?notice=deleted';}}else{{show(d.message||'验证失败',true);}}
    }});
  }})();
  </script>
</section>"#,
            escape_html(phone),
            if is_pro { "tier-pro" } else { "tier-free" },
            escape_html(&pro_label),
            escape_html(email),
        ));
    } else {
        body.push_str(
            r#"<section class="native-cloud-card">
  <b>当前为本机游客模式（未绑定云端账号）</b>
  <p style="margin:6px 0 10px;font-size:11.5px;color:var(--muted)">登录手机号即可跨端同步记录与 Pro 使用权，本机现有测评数据可无损合并入账号。</p>
  <a class="native-primary" style="margin:0" href="/auth?next=/accounts">手机号登录 / 注册 →</a>
</section>"#,
        );
    }
    body.push_str("<div class=\"native-account-list\">");
    let can_delete = snapshot.accounts.len() > 1;
    for account in &snapshot.accounts {
        let active = account.id == snapshot.active.id;
        body.push_str(&format!(
            r#"<article class="native-account-row{}"><div><span>{}</span><b>{}</b><small>{}</small></div>{}</article>"#,
            if active { " active" } else { "" },
            if active { "当前" } else { "本地" },
            escape_html(&account.display_name),
            if active { "正在使用此档案" } else { "数据相互独立" },
            if active {
                format!(r#"<form method="post" action="/accounts/rename"><input type="hidden" name="account_id" value="{}"><input name="display_name" maxlength="24" value="{}" aria-label="档案名称"><button>保存名称</button></form>"#, escape_html(&account.id), escape_html(&account.display_name))
            } else {
                let del = if can_delete {
                    format!(r#"<form method="post" action="/accounts/delete" style="margin-top:4px"><input type="hidden" name="account_id" value="{}"><button>删除</button></form>"#, escape_html(&account.id))
                } else {
                    String::new()
                };
                format!(r#"<div><form method="post" action="/accounts/switch"><input type="hidden" name="account_id" value="{}"><button>切换到此档案</button></form>{del}</div>"#, escape_html(&account.id))
            }
        ));
    }
    if is_pro || snapshot.accounts.len() < FREE_ACCOUNT_LIMIT {
        body.push_str(r#"</div><form class="native-create-account" method="post" action="/accounts/create"><label><b>新建本地档案</b><span>例如：工作状态、生活状态或家庭成员</span><input name="display_name" maxlength="24" required placeholder="输入档案名称"></label><button class="native-primary">创建并切换</button></form>"#);
    } else {
        body.push_str("</div>");
        body.push_str(&native_pro_lock(
            FeatureGate::MultiProfiles,
            entitlement,
            "/accounts",
        ));
    }

    let backup_pane = format!(
        r#"{}<a class="native-primary" href="/accounts/backup.json" download>导出全量 JSON 备份（永久免费）</a>
<form class="native-filter-form" method="post" action="/accounts/restore" style="margin-top:14px">
  <label style="font-size:12px;font-weight:850">选择本地备份文件（.json）自动读取</label>
  <input id="app-backup-file" type="file" accept=".json,application/json">
  <label style="font-size:12px;font-weight:850">或直接粘贴备份 JSON 内容导入恢复</label>
  <textarea id="app-backup-json" name="backup_json" required placeholder='{{"format":"mbti-local-backup", ...}}'></textarea>
  <button class="native-primary" type="submit">校验并安全恢复</button>
</form>
<script>document.getElementById('app-backup-file')?.addEventListener('change',e=>{{const f=e.target.files?.[0];if(!f)return;const r=new FileReader();r.onload=()=>{{const ta=document.getElementById('app-backup-json');if(ta)ta.value=String(r.result||'');}};r.readAsText(f);}});</script>
<div class="native-storage-note"><b>当前权益与数据主权</b><p>当前权益：{}。全部数据仅保存在本地设备，导出备份不与任何账号绑定。</p></div>"#,
        app_heading(
            "备份与迁移",
            "备份与迁移",
            "更换设备或重装前可导出完整 JSON，损坏文件不会破坏已有数据。"
        ),
        entitlement.tier.label()
    );

    render_page(
        "用户档案",
        "home",
        Some(r#"<div class="native-history-bar"><a href="/">‹ 首页</a><span>本地多档案与备份</span></div>"#.to_string()),
        vec![
            AppPane::new("档案", body),
            AppPane::new("备份与恢复", backup_pane),
        ],
    )
}

// ==================== Types & 96 Topics ====================
pub fn render_types_page() -> String {
    let intro = format!(
        "{}<div class=\"native-avatar-preview\">{}{}{}{}<span><b>16</b> 个原创人格化身</span></div><a class=\"native-primary\" href=\"/test?questions=40&restart=1\">开始测评</a>",
        app_heading(
            "16 型人格图谱",
            "16 种理解世界的方式",
            "类型是观察镜头，不是人生判决。每种人格都有完整的八维阴影、职业战略与六大定制专栏。"
        ),
        avatar_image("INTP", ""),
        avatar_image("INFJ", ""),
        avatar_image("ISTJ", ""),
        avatar_image("ESFP", ""),
    );
    let mut catalog = app_heading(
        "人格百科库",
        "选择一种人格",
        "支持按四大阵营快速筛选；进入后按专题与深度栏目切换。",
    );
    catalog.push_str(r#"<div class="native-chip-scroll" id="app-role-filter"><button type="button" class="active" data-role="all">全部 16 型</button><button type="button" data-role="analysts">分析家 NT</button><button type="button" data-role="diplomats">外交家 NF</button><button type="button" data-role="sentinels">守卫者 SJ</button><button type="button" data-role="explorers">探险家 SP</button></div><div class="native-type-list">"#);
    for kind in PERSONALITY_KINDS {
        let profile = profile_for(kind);
        catalog.push_str(&format!(
            r#"<a href="/type/{kind}" data-role="{}"><span class="native-avatar-thumb {}">{}<b>{kind}</b></span><div><b>{}</b><small>{} · {}</small></div><i>→</i></a>"#,
            profile.role_slug,
            role_class(kind),
            avatar_image(kind, ""),
            escape_html(profile.name),
            escape_html(profile.avatar_name),
            escape_html(profile.role)
        ));
    }
    catalog.push_str(r#"</div><script>(()=>{const btns=[...document.querySelectorAll('#app-role-filter button')];const cards=[...document.querySelectorAll('.native-type-list > a[data-role]')];btns.forEach(btn=>btn.addEventListener('click',()=>{const r=btn.dataset.role;btns.forEach(b=>b.classList.toggle('active',b===btn));cards.forEach(c=>{c.style.display=(r==='all'||c.dataset.role===r)?'':'none';});}));})();</script>"#);
    let explore = format!(
        "{}<div class=\"native-action-list\"><a href=\"/careers\"><b>84+ 细分职业探索库</b><span>10 大行业岗位说明书、个人适配与避坑预警</span></a><a href=\"/compare\"><b>双型对比与易混辨析</b><span>12 组高频易混类型对照与 5 道情景自检</span></a><a href=\"/compatibility\"><b>256 组深度关系指南</b><span>协调度定级、双向交流剧本与五场景相处</span></a><a href=\"/theory\"><b>理论、N/P 与荣格八维</b><span>理解四维、20 子维度、阴影与 Loop/Grip</span></a></div>",
        app_heading("探索工具", "深入探索工具", "从类型百科直达职业、辨析、关系与理论。")
    );
    render_page(
        "16 型人格",
        "types",
        None,
        vec![
            AppPane::new("图谱", intro),
            AppPane::new("16 型", catalog),
            AppPane::new("工具", explore),
        ],
    )
}

fn type_route_tabs(kind: &str, active: Option<&str>) -> String {
    let mut html = "<nav class=\"native-route-tabs\"><a href=\"/types\">‹ 图鉴</a>".to_string();
    for (topic, label) in [
        ("", "总览"),
        ("career", "职业"),
        ("learning", "学习"),
        ("love", "爱情"),
        ("life", "生活"),
        ("friendship", "交友"),
        ("growth", "成长"),
    ] {
        let selected = active.unwrap_or("") == topic;
        html.push_str(&format!(
            r#"<a class="{}" href="/type/{kind}{}">{label}</a>"#,
            if selected { "active" } else { "" },
            if topic.is_empty() {
                String::new()
            } else {
                format!("/{topic}")
            },
        ));
    }
    html.push_str("</nav>");
    html
}

pub fn render_type_page(
    kind: &str,
    topic: Option<&str>,
    entitlement: &EntitlementSnapshot,
) -> String {
    let is_pro = entitlement.tier == PlanTier::Pro;
    let profile = profile_for(kind);
    let card = format!(
        "{}<div class=\"native-type-hero {}\">{}<div><small>原创人格化身</small><strong>{kind}</strong><b>{}</b><span>{}</span><p>{}</p></div></div><blockquote>{}</blockquote><div class=\"native-reading-list\"><article><h2>内在驱动力</h2><p>{}</p></article><article><h2>别人眼中 vs 真实的你</h2><p><b>外在印象：</b>{}</p><p><b>内在真实：</b>{}</p></article><article><h2>高效沟通与团队角色</h2><p><b>沟通口诀：</b>{}</p><p><b>最受用：</b>{}</p><p><b>最反感：</b>{}</p><p><b>职场定位：</b>{}</p></article></div>",
        app_heading(profile.role, &format!("{kind} · {}", profile.name), profile.core_summary),
        role_class(kind),
        avatar_image(kind, "native-avatar-large"),
        escape_html(profile.avatar_name),
        escape_html(profile.role),
        escape_html(profile.avatar_story),
        escape_html(profile.tagline),
        escape_html(profile.inner_motivation),
        escape_html(profile.public_vs_private.0),
        escape_html(profile.public_vs_private.1),
        escape_html(profile.communication.motto),
        escape_html(profile.communication.resonates),
        escape_html(profile.communication.dislikes),
        escape_html(profile.workplace_role),
    );

    let mut panes = vec![AppPane::new("名片", card)];
    if let Some(domain) = topic.and_then(TopicDomain::parse) {
        let content = topic_content(kind, domain);
        panes.push(AppPane::new(
            "导语",
            format!(
                "{}<a class=\"native-primary\" href=\"/journal?kind={kind}\">前往 {kind} 30/90 天打卡台</a>",
                app_heading(domain.label(), &format!("{kind} · {}", domain.label()), content.lead)
            ),
        ));
        let visible = if is_pro { 6 } else { 2 };
        for (idx, sec) in content.sections.iter().take(visible).enumerate() {
            let acts = sec
                .actions
                .iter()
                .map(|a| format!("<li>{}</li>", escape_html(a)))
                .collect::<String>();
            panes.push(AppPane::new(
                format!("第{}节", idx + 1),
                format!(
                    "{}<div class=\"native-reading\"><p>{}</p></div><ul class=\"native-list\">{acts}</ul>",
                    app_heading("实操指南", sec.title, "逐型定制深度解析与可执行动作。"),
                    escape_html(sec.analysis)
                ),
            ));
        }
        if !is_pro {
            panes.push(AppPane::new(
                "Pro 解锁",
                native_pro_lock(
                    FeatureGate::FullTopicGuides,
                    entitlement,
                    &format!("/type/{kind}/{}", domain.slug()),
                ),
            ));
        }
    } else {
        let mut st_html = app_heading("核心优势", "五大深度优势", "自带高能场景与价值贡献。");
        st_html.push_str("<div class=\"native-reading-list\">");
        for s in profile.strengths {
            st_html.push_str(&format!(
                "<article><h2>{}</h2><p><b>高能场景：</b>{}</p><p>{}</p></article>",
                escape_html(s.title),
                escape_html(s.scene),
                escape_html(s.guidance)
            ));
        }
        st_html.push_str("</div>");
        panes.push(AppPane::new("优势", st_html));

        let mut bl_html = app_heading("盲点修正", "五大盲点与修正", "提前识别压力陷阱并微调。");
        bl_html.push_str("<div class=\"native-reading-list\">");
        for b in profile.blindspots {
            bl_html.push_str(&format!(
                "<article><h2>{}</h2><p><b>触发场景：</b>{}</p><p><b>修正动作：</b>{}</p></article>",
                escape_html(b.title),
                escape_html(b.scene),
                escape_html(b.guidance)
            ));
        }
        bl_html.push_str("</div>");
        panes.push(AppPane::new("盲区", bl_html));

        let stack_html = if is_pro {
            format!(
                "{}<div class=\"native-reading-list\"><article><h2>意识主栈 1–4</h2><p>{}</p></article><article><h2>阴影栈 5–8</h2><p>{}</p><p>{}</p></article><article><h2>Loop：{}</h2><p>{}</p><p><b>诱因：</b>{}</p><ul class=\"native-list\">{}</ul></article><article><h2>Grip：{}</h2><p>{}</p><p><b>诱因：</b>{}</p><ul class=\"native-list\">{}</ul></article></div>",
                app_heading("荣格八维", "八维与高压动力学", profile.decision_mechanism),
                escape_html(&profile.functions_conscious.join(" → ")),
                escape_html(&profile.functions_shadow.join(" → ")),
                escape_html(profile.shadow_summary),
                escape_html(profile.loop_pattern.name),
                escape_html(profile.loop_pattern.symptoms),
                escape_html(profile.loop_pattern.triggers),
                profile.loop_pattern.recovery.iter().map(|x| format!("<li>{}</li>", escape_html(x))).collect::<String>(),
                escape_html(profile.grip_pattern.name),
                escape_html(profile.grip_pattern.symptoms),
                escape_html(profile.grip_pattern.triggers),
                profile.grip_pattern.recovery.iter().map(|x| format!("<li>{}</li>", escape_html(x))).collect::<String>(),
            )
        } else {
            format!(
                "{}<div class=\"native-reading-list\"><article><h2>意识主栈 1–4</h2><p>{}</p></article></div>{}",
                app_heading("荣格八维", "八维与高压动力学", profile.decision_mechanism),
                escape_html(&profile.functions_conscious.join(" → ")),
                native_pro_lock(
                    FeatureGate::FacetsAndCognitive,
                    entitlement,
                    &format!("/type/{kind}?pane=4"),
                )
            )
        };
        panes.push(AppPane::new("八维", stack_html));

        let rec_jobs = recommended_careers_for(kind);
        let cp = career_profile_for(kind);
        let mut career_html = app_heading("职业定位", "职业战略与推荐岗位", cp.mission_statement);
        career_html.push_str("<div class=\"native-action-list\">");
        for j in rec_jobs {
            career_html.push_str(&format!(
                r#"<a href="/careers/{}"><b>{}</b><span>{}</span></a>"#,
                j.slug,
                escape_html(j.title),
                escape_html(j.one_liner)
            ));
        }
        career_html.push_str("</div>");
        if is_pro {
            career_html.push_str(&format!(
                "<h2 class=\"native-subtitle\">理想工作环境与求职战略</h2><div class=\"native-reading-list\"><article><h2>五维理想环境</h2><ul class=\"native-list\"><li><b>协作密度：</b>{}</li><li><b>自主度：</b>{}</li><li><b>反馈周期：</b>{}</li><li><b>层级容忍：</b>{}</li><li><b>变化节奏：</b>{}</li></ul></article><article><h2>领导、向上管理与面试谈薪</h2><p><b>领导风格：</b>{}</p><p><b>向上管理：</b>{}</p><p><b>简历与 STAR 面试：</b>{}</p><p><b>谈薪策略：</b>{}</p></article><article><h2>低风险转行微实验</h2><ul class=\"native-list\">{}</ul></article></div><h2 class=\"native-subtitle\">四大避坑岗位与重构</h2><div class=\"native-reading-list\">",
                escape_html(cp.ideal_work_env.collaboration_density),
                escape_html(cp.ideal_work_env.autonomy_need),
                escape_html(cp.ideal_work_env.feedback_cycle),
                escape_html(cp.ideal_work_env.hierarchy_tolerance),
                escape_html(cp.ideal_work_env.change_cadence),
                escape_html(cp.as_leader),
                escape_html(cp.upward_management),
                escape_html(cp.resume_and_interview),
                escape_html(cp.negotiation_strategy),
                cp.career_pivot_experiments.iter().map(|e| format!("<li>{}</li>", escape_html(e))).collect::<String>(),
            ));
            for pit in cp.pitfall_careers {
                career_html.push_str(&format!(
                    "<article><h2>避坑：{}</h2><p>{}</p><p><b>重构：</b>{}</p></article>",
                    escape_html(pit.title),
                    escape_html(pit.why_draining),
                    escape_html(pit.crafting_fix)
                ));
            }
            career_html.push_str("</div>");
        } else {
            career_html.push_str(&native_pro_lock(
                FeatureGate::CareerExplorer,
                entitlement,
                &format!("/type/{kind}/career"),
            ));
        }
        panes.push(AppPane::new("职业", career_html));

        let mut famous_html = app_heading(
            "代表人物",
            "代表人物解构",
            "仅作风格理解参考，不代表官方认证。",
        );
        famous_html.push_str("<div class=\"native-reading-list\">");
        for f in profile.famous_figures {
            famous_html.push_str(&format!(
                "<article><h2>{} · {}</h2><p>{}</p></article>",
                escape_html(f.name),
                escape_html(f.domain),
                escape_html(f.analysis)
            ));
        }
        famous_html.push_str("</div>");
        panes.push(AppPane::new("人物", famous_html));

        let mut domains = app_heading("专题领域", "六大定制专栏", "全部 6 域逐型精写。");
        domains.push_str("<div class=\"native-action-list\">");
        for d in TopicDomain::ALL {
            domains.push_str(&format!(
                r#"<a href="/type/{kind}/{}"><b>{} {}</b><span>进入 6 节深度专栏</span></a>"#,
                d.slug(),
                d.icon(),
                d.label()
            ));
        }
        domains.push_str("</div>");
        panes.push(AppPane::new("专题", domains));

        let mut rel_html = app_heading(
            "关系图谱",
            "16 型分层关系榜",
            "点击任意类型查看双向交流与五场景相处。",
        );
        for g in ranked_compatibility_groups(kind) {
            rel_html.push_str(&format!(
                "<h2 class=\"native-subtitle\">{}</h2><div class=\"native-action-list\">",
                g.title
            ));
            for item in g.items {
                rel_html.push_str(&format!(
                    r#"<a href="/compatibility/{kind}/{}"><b>{} · {}（{} 分）</b><span>{}</span></a>"#,
                    item.partner_kind,
                    item.partner_kind,
                    escape_html(item.partner_name),
                    item.overall_score,
                    escape_html(&item.one_liner)
                ));
            }
            rel_html.push_str("</div>");
        }
        panes.push(AppPane::new("关系", rel_html));
    }

    render_page(
        &format!("{kind} {}", profile.name),
        "types",
        Some(type_route_tabs(kind, topic)),
        panes,
    )
}

// ==================== Careers Explorer ====================
pub fn render_careers_page(
    category: Option<&str>,
    kind: Option<&str>,
    query: Option<&str>,
    snapshot: Option<&AccountSnapshot>,
    _entitlement: &EntitlementSnapshot,
) -> String {
    let entries = filter_careers(category, kind, query);
    let user_kind = snapshot
        .and_then(|s| s.best.as_ref())
        .map(|b| b.kind.as_str());
    let mut body = app_heading(
        "细分职业探索",
        &format!("{} 个细分职业库", all_careers().len()),
        "按行业、人格或关键词检索真实岗位说明书与个人适配度。",
    );
    let active_cat = category.unwrap_or("all");
    let kind_q = kind
        .filter(|s| !s.trim().is_empty())
        .map(|k| format!("&kind={}", encode_query_component(k)))
        .unwrap_or_default();
    let search_q = query
        .filter(|s| !s.trim().is_empty())
        .map(|q| format!("&q={}", encode_query_component(q)))
        .unwrap_or_default();
    body.push_str(&format!(
        r#"<div class="native-chip-scroll" aria-label="行业快捷筛选"><a class="{}" href="/careers?category=all{kind_q}{search_q}">全部行业</a>"#,
        if active_cat == "all" || active_cat.is_empty() { "active" } else { "" }
    ));
    for cat in CAREER_CATEGORIES {
        body.push_str(&format!(
            r#"<a class="{}" href="/careers?category={}{kind_q}{search_q}">{}</a>"#,
            if active_cat == cat.slug { "active" } else { "" },
            cat.slug,
            cat.label
        ));
    }
    body.push_str("</div>");
    body.push_str(r#"<form class="native-filter-form" method="get" action="/careers"><div class="native-filter-row"><select name="category"><option value="all">全部行业</option>"#);
    for cat in CAREER_CATEGORIES {
        let sel = if category == Some(cat.slug) {
            " selected"
        } else {
            ""
        };
        body.push_str(&format!(
            r#"<option value="{}"{sel}>{}</option>"#,
            cat.slug, cat.label
        ));
    }
    body.push_str(r#"</select><select name="kind"><option value="">全部人格</option>"#);
    for k in PERSONALITY_KINDS {
        let sel = if kind.map(|v| v.eq_ignore_ascii_case(k)).unwrap_or(false) {
            " selected"
        } else {
            ""
        };
        body.push_str(&format!(r#"<option value="{k}"{sel}>{k}</option>"#));
    }
    body.push_str(&format!(
        r#"</select></div><input type="search" name="q" value="{}" placeholder="搜索岗位、技能…"><button class="native-primary" style="margin:0" type="submit">筛选（{} 项）</button></form>"#,
        escape_html(query.unwrap_or_default()),
        entries.len()
    ));
    if let Some(uk) = user_kind {
        body.push_str(&format!(
            r#"<div class="native-notice">当前已测人格：{uk} · <a href="/careers?kind={uk}" style="text-decoration:underline">只看 {uk} 适配</a></div>"#
        ));
    }
    if entries.is_empty() {
        body.push_str(r#"<div class="native-notice warn">当前筛选条件下暂无匹配职业，请清空关键词或切回全部行业。<div style="margin-top:8px"><a class="native-secondary" href="/careers">重置筛选</a></div></div>"#);
    }
    body.push_str("<div class=\"native-action-list\">");
    for entry in entries {
        body.push_str(&format!(
            r#"<a href="/careers/{}"><b>{} · {}</b><span>{}（最佳：{}）</span></a>"#,
            entry.slug,
            escape_html(entry.title),
            category_label(entry.category),
            escape_html(entry.one_liner),
            entry.best_types.join("/")
        ));
    }
    body.push_str("</div>");
    render_page(
        "细分职业库",
        "types",
        Some(r#"<div class="native-history-bar"><a href="/types">‹ 人格</a><span>84+ 跨行业职业库</span></div>"#.to_string()),
        vec![AppPane::new("职业库", body)],
    )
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
    let mut overview = app_heading(category_label(entry.category), entry.title, entry.one_liner);
    overview.push_str("<div class=\"native-chip-row\">");
    for t in entry.best_types {
        overview.push_str(&format!(r#"<a href="/type/{t}/career">核心 {t}</a>"#));
    }
    for t in entry.secondary_types {
        overview.push_str(&format!(r#"<a href="/type/{t}/career">潜力 {t}</a>"#));
    }
    overview.push_str("</div>");
    if let Some(uk) = user_kind {
        let fit = career_fit_for_type(entry, uk);
        overview.push_str(&format!(
            r#"<div class="native-reading-list" style="margin-top:12px"><article><h2>与你的 {uk} 适配：{}（{} 分）</h2><p>{}</p><p>{}</p><p>{}</p></article></div>"#,
            fit.level_label,
            fit.score,
            escape_html(&fit.summary),
            escape_html(&fit.strengths_in_role),
            escape_html(&fit.watchouts_in_role)
        ));
    }

    let detail = if is_pro {
        format!(
            "<div class=\"native-reading-list\"><article><h2>典型一周日常</h2><p>{}</p></article><article><h2>认知适配原理</h2><p>{}</p></article><article><h2>双通道晋升</h2><p>{}</p></article><article><h2>消耗与劝退雷区</h2><p>{}</p></article><article><h2>入门门槛与硬技能</h2><p>{}</p></article></div>",
            escape_html(entry.daily_reality),
            escape_html(entry.cognitive_fit),
            escape_html(entry.growth_tracks),
            escape_html(entry.energy_drains),
            escape_html(entry.entry_and_skills)
        )
    } else {
        native_pro_lock(
            FeatureGate::CareerExplorer,
            entitlement,
            &format!("/careers/{}", entry.slug),
        )
    };

    render_page(
        entry.title,
        "types",
        Some(r#"<div class="native-history-bar"><a href="/careers">‹ 职业库</a><span>岗位深度说明书</span></div>"#.to_string()),
        vec![AppPane::new("适配概览", overview), AppPane::new("完整详情", detail)],
    )
}

// ==================== Compatibility ====================
pub fn render_compatibility_landing(snapshot: Option<&AccountSnapshot>) -> String {
    let default_left = snapshot
        .and_then(|s| s.best.as_ref())
        .map(|b| b.kind.as_str())
        .unwrap_or("INTP");
    let method = format!(
        "{}<div class=\"native-visual relation\"><b>256</b><span>组荣格深度关系指南</span></div>",
        app_heading(
            "256 组关系图谱",
            "看清协调与碰撞根因",
            "涵盖 5 档协调定级、A→B 与 B→A 双向沟通手册、误解翻译、职场配合与五场景法则。"
        )
    );
    let mut builder = app_heading("自由配对", "选择两种人格", "生成完整的双向交流与配合手册。");
    builder.push_str("<form id=\"native-pair-form\" class=\"native-pair-form\"><label>我的类型<select id=\"native-pair-left\">");
    for kind in PERSONALITY_KINDS {
        builder.push_str(&format!(
            "<option{}>{kind}</option>",
            if kind == default_left {
                " selected"
            } else {
                ""
            }
        ));
    }
    builder.push_str(
        "</select></label><span>×</span><label>对方类型<select id=\"native-pair-right\">",
    );
    for kind in PERSONALITY_KINDS {
        builder.push_str(&format!(
            "<option{}>{kind}</option>",
            if kind == "ENTJ" { " selected" } else { "" }
        ));
    }
    builder.push_str("</select></label><button class=\"native-primary\" type=\"submit\">生成关系指南</button></form><script>document.getElementById('native-pair-form').addEventListener('submit',event=>{event.preventDefault();location.href='/compatibility/'+document.getElementById('native-pair-left').value+'/'+document.getElementById('native-pair-right').value})</script>");

    let mut featured = app_heading(
        "高频组合",
        "典型差异与高分组合",
        "快速体验荣格型间动力学分析。",
    );
    featured.push_str("<div class=\"native-action-list\">");
    for (left, right, label) in [
        ("INTP", "ENTJ", "黄金影子互补 · 思考深度 × 推进力量"),
        ("INFJ", "ENFP", "黄金影子互补 · 洞察深度 × 灵感热度"),
        ("ISTJ", "ESFP", "对偶全互补 · 稳定秩序 × 当下体验"),
        ("ISFJ", "ENTP", "高张力对照 · 具体照料 × 新奇探索"),
        ("INTJ", "ENFJ", "启发赋能 · 长期战略 × 人际影响"),
        ("INTJ", "ESFJ", "对立碰撞镜子 · 冷静系统 × 温暖人情"),
    ] {
        featured.push_str(&format!(
            "<a href=\"/compatibility/{left}/{right}\"><b>{left} × {right}</b><span>{label}</span></a>"
        ));
    }
    featured.push_str("</div>");

    let tools = format!(
        "{}<div class=\"native-action-list\"><a href=\"/circle\"><b>亲友 / 同事关系簿</b><span>保存伴侣、朋友、上级与同事类型，速查沟通重点</span></a><a href=\"/team\"><b>2–8 人团队动力学分析仪</b><span>四维比例、八维盲区预警与队内张力对</span></a><a href=\"/compare\"><b>双型并排对比器</b><span>快速区分易混人格的底层功能差异</span></a></div>",
        app_heading("关系工具", "关系簿与团队分析", "把 256 组关系引擎直接用到真实圈子和项目组。")
    );

    render_page(
        "关系配对",
        "compatibility",
        None,
        vec![
            AppPane::new("方法", method),
            AppPane::new("配对", builder),
            AppPane::new("组合", featured),
            AppPane::new("关系簿/团队", tools),
        ],
    )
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

    let swap_chip = if left != right {
        format!(r#"<a href="/compatibility/{right}/{left}">⇄ 互换视角（{right} × {left}）</a>"#)
    } else {
        String::new()
    };
    let overview = format!(
        "{}<div class=\"native-pair-hero\"><div>{}<b>{left}</b><span>{}</span></div><strong>{}</strong><div>{}<b>{right}</b><span>{}</span></div></div><p style=\"margin:10px 0\"><span class=\"native-badge {}\">{}</span> <span class=\"native-badge\">{}</span></p><p class=\"native-lead\">{}</p><div class=\"native-quote-box\">{}</div><div class=\"native-chip-row\">{swap_chip}<a href=\"/compare/{left}/{right}\">并排对比</a></div>",
        app_heading("型间动力学", &format!("{left} × {right}"), pair.harmony_tier.verdict()),
        avatar_image(left, "native-pair-avatar"),
        escape_html(lp.name),
        pair.scores.overall,
        avatar_image(right, "native-pair-avatar"),
        escape_html(rp.name),
        pair.harmony_tier.css_class(),
        pair.harmony_tier.badge(),
        pair.relation_kind.label(),
        escape_html(&pair.summary),
        escape_html(&pair.cognitive_bridge)
    );

    let mut metrics = app_heading(
        "五维协调信号",
        "五项指标与协调/摩擦根因",
        "总分对称可解释，直指双方为何顺畅与为何踩雷。",
    );
    metrics.push_str("<div class=\"native-score-list\">");
    for (label, value, pane_idx, focus) in [
        ("沟通理解", pair.scores.conversation, 2, "pair-comm"),
        ("价值观协同", pair.scores.values, 2, "pair-comm"),
        ("日常节奏", pair.scores.daily, 4, "pair-scenarios"),
        ("能力互补", pair.scores.complement, 3, "pair-collab"),
        ("冲突修复", pair.scores.repair, 5, "pair-repair"),
    ] {
        metrics.push_str(&format!(
            "<button type=\"button\" data-native-open=\"{pane_idx}\" data-native-focus=\"{focus}\" aria-label=\"查看{label}解释\"><div><b>{label}</b><strong>{value} <small>解释 ›</small></strong></div><i><span style=\"width:{value}%\"></span></i></button>"
        ));
    }
    metrics
        .push_str("</div><h2 class=\"native-subtitle\">为何能协调</h2><ul class=\"native-list\">");
    for s in &pair.why_harmonious {
        metrics.push_str(&format!("<li>{}</li>", escape_html(s)));
    }
    metrics
        .push_str("</ul><h2 class=\"native-subtitle\">为何易碰撞</h2><ul class=\"native-list\">");
    for s in &pair.why_friction {
        metrics.push_str(&format!("<li>{}</li>", escape_html(s)));
    }
    metrics.push_str("</ul>");

    let (comm_pane, collab_pane, scenarios_pane, repair_pane) = if is_pro {
        let mut comm = app_heading(
            "双向沟通",
            "双向交流与误解翻译",
            "精确区分 A→B 与 B→A 说话重点。",
        );
        comm.push_str(&format!(
            "<div id=\"pair-comm\" class=\"native-reading-list\"><article><h2>{left} → {right} 怎么说最有效</h2><p>{}</p><p><b>避坑：</b>{}</p><div class=\"native-quote-box\">{}</div></article><article><h2>{right} → {left} 怎么说最有效</h2><p>{}</p><p><b>避坑：</b>{}</p><div class=\"native-quote-box\">{}</div></article>",
            escape_html(&pair.left_to_right_comm.effective),
            escape_html(&pair.left_to_right_comm.avoid),
            escape_html(&pair.left_to_right_comm.sample_line),
            escape_html(&pair.right_to_left_comm.effective),
            escape_html(&pair.right_to_left_comm.avoid),
            escape_html(&pair.right_to_left_comm.sample_line),
        ));
        for row in &pair.misunderstanding_pairs {
            comm.push_str(&format!(
                "<article><h2>误解翻译</h2><p><b>本意：</b>{}</p><p><b>常被误读：</b>{}</p><p><b>翻译：</b>{}</p></article>",
                escape_html(&row.actor_intent),
                escape_html(&row.misread_as),
                escape_html(&row.translation)
            ));
        }
        comm.push_str("</div>");

        let collab = format!(
            "{}<div id=\"pair-collab\" class=\"native-reading-list\"><article><h2>最佳分工</h2><p>{}</p></article><article><h2>会议与同步纪律</h2><p>{}</p></article><article><h2>上下级配合</h2><p>{}</p></article><article><h2>同事与合伙边界</h2><p>{}</p></article></div>",
            app_heading("职场协同", "职场与任务配合", "清晰界定破局、落地与拍板权。"),
            escape_html(&pair.collaboration_guide.division_of_labor),
            escape_html(&pair.collaboration_guide.meeting_rules),
            escape_html(&pair.collaboration_guide.left_boss_right_report),
            escape_html(&pair.collaboration_guide.peer_and_cofounder),
        );

        let mut scen = app_heading(
            "五大场景",
            "五大场景相处法则",
            "爱情、朋友、同事、共学、共同生活各自独立拆解。",
        );
        scen.push_str("<div id=\"pair-scenarios\" class=\"native-reading-list\">");
        for sc in &pair.scenarios {
            scen.push_str(&format!(
                "<article><h2>{}（{} 分）</h2><p><b>火花：</b>{}</p><p><b>踩雷：</b>{}</p><ul class=\"native-list\">{}</ul></article>",
                sc.label,
                sc.score,
                escape_html(&sc.spark),
                escape_html(&sc.trap),
                sc.rules.iter().map(|r| format!("<li>{}</li>", escape_html(r))).collect::<String>()
            ));
        }
        scen.push_str("</div>");

        let repair = format!(
            "{}<div id=\"pair-repair\" class=\"native-reading-list\"><article><h2>四步冲突修复协议</h2><ul class=\"native-list\">{}</ul></article><article><h2>三大冲突导火索</h2><ul class=\"native-list\">{}</ul></article><article><h2>{left} 先做第一步</h2><p>{}</p></article><article><h2>{right} 先做第一步</h2><p>{}</p></article></div>",
            app_heading("修复脚本", "专属冲突修复脚本", "先降温复述，再翻译底层需要。"),
            pair.repair_protocol.iter().map(|s| format!("<li>{}</li>", escape_html(s))).collect::<String>(),
            pair.conflict_triggers.iter().map(|s| format!("<li>{}</li>", escape_html(s))).collect::<String>(),
            escape_html(&pair.left_first_step),
            escape_html(&pair.right_first_step)
        );
        (comm, collab, scen, repair)
    } else {
        let lock = native_pro_lock(
            FeatureGate::FullPairPlaybook,
            entitlement,
            &format!("/compatibility/{left}/{right}"),
        );
        (lock.clone(), lock.clone(), lock.clone(), lock)
    };

    render_page(
        &format!("{left} × {right}"),
        "compatibility",
        None,
        vec![
            AppPane::new("定级", overview),
            AppPane::new("指标", metrics),
            AppPane::new("交流", comm_pane),
            AppPane::new("配合", collab_pane),
            AppPane::new("5场景", scenarios_pane),
            AppPane::new("修复", repair_pane),
        ],
    )
}

// ==================== Compare ====================
pub fn render_compare_page(left: Option<&str>, right: Option<&str>) -> String {
    let l = left.unwrap_or("INTP");
    let r = right.unwrap_or("INTJ");
    let cmp = compare_types(l, r);

    let mut diff_body = app_heading("双型对比", &format!("{l} vs {r}"), &cmp.headline);
    diff_body.push_str(r#"<form class="native-filter-form" method="get" action="/compare"><div class="native-filter-row"><select name="left">"#);
    for k in PERSONALITY_KINDS {
        let sel = if k == l { " selected" } else { "" };
        diff_body.push_str(&format!(r#"<option value="{k}"{sel}>{k}</option>"#));
    }
    diff_body.push_str(r#"</select><select name="right">"#);
    for k in PERSONALITY_KINDS {
        let sel = if k == r { " selected" } else { "" };
        diff_body.push_str(&format!(r#"<option value="{k}"{sel}>{k}</option>"#));
    }
    diff_body.push_str(r#"</select></div><button class="native-primary" style="margin:0" type="submit">切换对比类型</button></form><div class="native-reading-list">"#);
    for row in &cmp.rows {
        diff_body.push_str(&format!(
            "<article><h2>{}</h2><p><b>{l}：</b>{}</p><p style=\"margin-top:6px\"><b>{r}：</b>{}</p></article>",
            row.dimension,
            escape_html(&row.left_text),
            escape_html(&row.right_text)
        ));
    }
    diff_body.push_str("</div>");

    let mut check_body = app_heading(
        "情景自检",
        "5 道情景辨别自检",
        "点击每题更像真实自己的选项，实时统计偏向。",
    );
    check_body.push_str(&format!(
        r#"<div id="native-check-summary" class="native-check-summary">点击下方每道情境卡，实时对比自己更接近 {l} 还是 {r}。</div>"#
    ));
    for (idx, c) in cmp.self_checks.iter().enumerate() {
        check_body.push_str(&format!(
            r#"<div class="native-check-card"><h3>{}</h3><div class="native-check-options"><button type="button" class="native-check-choice" data-check-q="{idx}" data-side="left">{}</button><button type="button" class="native-check-choice" data-check-q="{idx}" data-side="right">{}</button></div></div>"#,
            escape_html(c.scene),
            escape_html(&c.left_signal),
            escape_html(&c.right_signal)
        ));
    }
    check_body.push_str(&format!(
        r#"<div class="native-chip-row" style="margin-top:14px"><a href="/type/{l}">查看 {l} 完整百科</a><a href="/type/{r}">查看 {r} 完整百科</a></div><script>(()=>{{const picks=new Map();const summary=document.getElementById('native-check-summary');const btns=[...document.querySelectorAll('.native-check-choice[data-check-q]')];const render=()=>{{let lc=0,rc=0;picks.forEach(v=>{{if(v==='left')lc++;else rc++;}});const n=picks.size;if(!n)return;const verdict=lc===rc?'两型接近，建议点开双方「八维与高压表现」再核对':(lc>rc?'当前更偏向 {l}':'当前更偏向 {r}');summary.textContent=`已完成 ${{n}}/5 题自检（{l} ${{lc}} 票 vs {r} ${{rc}} 票）· ${{verdict}}`;}};btns.forEach(btn=>btn.addEventListener('click',()=>{{const q=btn.dataset.checkQ;const side=btn.dataset.side;picks.set(q,side);btns.filter(b=>b.dataset.checkQ===q).forEach(b=>{{b.classList.toggle('picked-left',b===btn&&side==='left');b.classList.toggle('picked-right',b===btn&&side==='right');}});render();}}));}})();</script>"#
    ));

    let mut presets_body = app_heading(
        "高频易混组合",
        "12 组高频易混类型",
        "一键切换查看最常混淆的邻近人格差异。",
    );
    presets_body.push_str("<div class=\"native-action-list\">");
    for p in CONFUSING_PRESETS {
        presets_body.push_str(&format!(
            r#"<a href="/compare/{}/{}"><b>{}</b><span>{}</span></a>"#,
            p.left,
            p.right,
            p.title,
            escape_html(p.hook)
        ));
    }
    presets_body.push_str("</div>");

    render_page(
        &format!("{l} vs {r}"),
        "types",
        Some(r#"<div class="native-history-bar"><a href="/types">‹ 人格</a><span>双型并排对比器</span></div>"#.to_string()),
        vec![
            AppPane::new("对比", diff_body),
            AppPane::new("自检", check_body),
            AppPane::new("12组易混", presets_body),
        ],
    )
}

// ==================== Circle ====================
pub fn render_circle_page(
    snapshot: Option<&AccountSnapshot>,
    entitlement: &EntitlementSnapshot,
    notice: Option<&str>,
) -> String {
    let my_kind = snapshot
        .and_then(|s| s.best.as_ref())
        .map(|b| b.kind.as_str())
        .unwrap_or("INTP");
    let contacts = snapshot
        .map(|s| s.circle_contacts.as_slice())
        .unwrap_or_default();

    let mut list_body = app_heading(
        "亲友关系簿",
        &format!("我的关系簿（{} 人）", contacts.len()),
        &if entitlement.tier == PlanTier::Free {
            format!("基于当前已测人格 {my_kind} 实时速查协调度；免费体验版最多保存 2 位。")
        } else {
            format!("基于当前已测人格 {my_kind} 实时速查协调度与一句话沟通重点。")
        },
    );
    if notice == Some("pro_limit") {
        list_body.push_str(&format!(
            r#"<div class="native-notice warn">免费版最多保存 {FREE_CIRCLE_LIMIT} 位联系人。</div>{}"#,
            native_pro_lock(FeatureGate::CircleAndTeamTools, entitlement, "/circle")
        ));
    } else if notice == Some("added") {
        list_body.push_str(r#"<div class="native-notice">✓ 已保存到你的关系簿。</div>"#);
    }
    list_body.push_str(r#"<a class="native-secondary" style="width:100%;margin-bottom:10px" href="/team?from_circle=1">一键导入团队动力学分析仪 →</a>"#);
    if contacts.is_empty() {
        list_body.push_str(
            "<p class=\"native-note\">暂无联系人，请切到「添加」分页录入你的伴侣、朋友或同事。</p>",
        );
    } else {
        list_body.push_str("<div class=\"native-reading-list\">");
        for c in contacts {
            let pair = analyze_pair(my_kind, &c.kind);
            list_body.push_str(&format!(
                r#"<article>
  <h2>{} · {}（{}）</h2>
  <p><span class="native-badge {}">{} · {} 分</span></p>
  <p style="margin-top:6px">{}</p>
  <div style="display:flex;justify-content:space-between;align-items:center;margin-top:8px">
    <a href="/compatibility/{my_kind}/{}" style="color:var(--teal-dark);font-size:11px;font-weight:900">打开 {my_kind} × {} 指南 →</a>
    <form method="post" action="/circle/delete" style="margin:0"><input type="hidden" name="contact_id" value="{}"><button class="native-secondary" type="submit">移除</button></form>
  </div>
</article>"#,
                escape_html(&c.name),
                escape_html(&c.kind),
                relation_role_label(&c.relation_role),
                pair.harmony_tier.css_class(),
                pair.harmony_tier.badge(),
                pair.scores.overall,
                escape_html(if c.note.is_empty() { &pair.left_first_step } else { &c.note }),
                escape_html(&c.kind),
                escape_html(&c.kind),
                escape_html(&c.id)
            ));
        }
        list_body.push_str("</div>");
    }

    let mut add_body = app_heading("新增联系人", "添加联系人", "记录身边人的 MBTI 类型与备注。");
    add_body.push_str(r#"<form class="native-filter-form" method="post" action="/circle/add">
  <input name="name" maxlength="24" required placeholder="姓名或昵称">
  <div class="native-filter-row">
    <select name="relation_role"><option value="partner">伴侣</option><option value="friend">挚友</option><option value="colleague">同事</option><option value="manager">上级</option><option value="report">下属</option><option value="family">家人</option><option value="study">学习搭档</option></select>
    <select name="kind">"#);
    for k in PERSONALITY_KINDS {
        add_body.push_str(&format!(r#"<option value="{k}">{k}</option>"#));
    }
    add_body.push_str(
        r#"</select></div>
  <input name="note" maxlength="120" placeholder="相处备注（可选）">
  <button class="native-primary" type="submit">保存到关系簿</button>
</form>"#,
    );

    render_page(
        "亲友关系簿",
        "compatibility",
        Some(r#"<div class="native-history-bar"><a href="/compatibility">‹ 关系</a><span>本地关系簿</span></div>"#.to_string()),
        vec![AppPane::new("联系人", list_body), AppPane::new("添加", add_body)],
    )
}

// ==================== Team Dynamics ====================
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
                name: "架构".into(),
                role: "技术".into(),
                kind: "INTJ".into(),
            },
            TeamMember {
                name: "产品".into(),
                role: "增长".into(),
                kind: "ENTP".into(),
            },
            TeamMember {
                name: "体验".into(),
                role: "设计".into(),
                kind: "INFJ".into(),
            },
            TeamMember {
                name: "运营".into(),
                role: "交付".into(),
                kind: "ISTJ".into(),
            },
        ]
    };

    let mut diag_body = app_heading(
        "团队动力学",
        &format!("团队诊断（{} 人）", active_members.len()),
        "实时分析四维比例、八维覆盖、盲区预警与分工建议。",
    );
    if error == Some("need_two") {
        diag_body.push_str(
            r#"<div class="native-notice warn">⚠ 至少需要选择 2 位有效成员才能分析或保存团队工作区。</div>"#,
        );
    }
    if !teams.is_empty() {
        diag_body.push_str("<div class=\"native-chip-row\">");
        for t in teams {
            diag_body.push_str(&format!(
                r#"<a href="/team?id={}">{} ({}人)</a>"#,
                escape_html(&t.id),
                escape_html(&t.name),
                t.members.len()
            ));
        }
        diag_body.push_str("</div>");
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
            diag_body.push_str(&format!(
                r#"<form method="post" action="/team/delete" style="margin:8px 0 0"><input type="hidden" name="team_id" value="{}"><button class="native-secondary" type="submit">删除工作区「{}」</button></form>"#,
                escape_html(&ws.id),
                escape_html(&ws.name)
            ));
        }
    }
    if active_members.len() >= 2 {
        let an = analyze_team(&active_members);
        diag_body.push_str("<div class=\"native-dimension-list\" style=\"margin-top:10px\">");
        for ax in &an.axes {
            diag_body.push_str(&format!(
                "<article><div><b>{} {}%</b><strong>{} {}%</strong></div><i><span style=\"width:{}%\"></span></i></article>",
                ax.left_char, ax.left_percent, ax.right_char, ax.right_percent, ax.left_percent.max(5)
            ));
        }
        diag_body.push_str("</div>");
        if is_pro {
            diag_body
                .push_str("<h2 class=\"native-subtitle\">盲区预警</h2><ul class=\"native-list\">");
            for b in &an.blindspots {
                diag_body.push_str(&format!("<li>{}</li>", escape_html(b)));
            }
            diag_body.push_str("</ul><h2 class=\"native-subtitle\">会议与决策建议</h2><div class=\"native-reading-list\">");
            diag_body.push_str(&format!("<article><h2>会议</h2><p>{}</p></article><article><h2>决策</h2><p>{}</p></article></div>", escape_html(&an.meeting_advice), escape_html(&an.decision_advice)));
            diag_body
                .push_str("<h2 class=\"native-subtitle\">成员分工</h2><ul class=\"native-list\">");
            for d in &an.division_advice {
                diag_body.push_str(&format!("<li>{}</li>", escape_html(d)));
            }
            diag_body.push_str("</ul>");
        } else {
            diag_body.push_str(&native_pro_lock(
                FeatureGate::CircleAndTeamTools,
                entitlement,
                "/team",
            ));
        }
    }

    let mut form_body = app_heading(
        "成员配置",
        "配置 2–8 人成员",
        "手工选型或从关系簿一键带入。",
    );
    form_body.push_str(r#"<a class="native-secondary" style="width:100%;margin-bottom:8px" href="/team?from_circle=1">从关系簿一键带入成员 →</a><form class="native-filter-form" method="post" action="/team/analyze"><input name="team_name" maxlength="32" value="核心协作组" placeholder="工作区名称">"#);
    for idx in 1..=8 {
        let ex = active_members.get(idx - 1);
        form_body.push_str(&format!(
            r#"<div class="native-filter-row"><input name="member_name_{idx}" value="{}" placeholder="成员 {idx} 姓名"><input name="member_role_{idx}" value="{}" placeholder="角色（可选）"></div><select name="member_kind_{idx}"><option value="">— 成员 {idx} 类型（留空忽略） —</option>"#,
            escape_html(ex.map(|m| m.name.as_str()).unwrap_or("")),
            escape_html(ex.map(|m| m.role.as_str()).unwrap_or(""))
        ));
        for k in PERSONALITY_KINDS {
            let sel = if ex.map(|m| m.kind.as_str()) == Some(k) {
                " selected"
            } else {
                ""
            };
            form_body.push_str(&format!(r#"<option value="{k}"{sel}>{k}</option>"#));
        }
        form_body.push_str("</select>");
    }
    form_body.push_str(r#"<button class="native-primary" type="submit">即时分析团队</button>"#);
    if is_pro {
        form_body.push_str(
            r#"<button class="native-secondary" type="submit" formaction="/team/save">保存到本地工作区</button>"#,
        );
    }
    form_body.push_str("</form>");

    render_page(
        "团队动力学",
        "compatibility",
        Some(r#"<div class="native-history-bar"><a href="/compatibility">‹ 关系</a><span>2–8 人团队分析仪</span></div>"#.to_string()),
        vec![AppPane::new("诊断", diag_body), AppPane::new("配置成员", form_body)],
    )
}

// ==================== Growth Journal ====================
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

    let mut tasks_body = app_heading(
        "90-DAY GROWTH PLAN",
        &format!(
            "{active_kind} 90 天成长计划（{done_count}/{}）",
            tasks.len()
        ),
        "不是随便打勾的列表：按周解锁、每次打卡需写下至少 8 字真实完成记录。",
    );

    if let Some(code) = notice {
        let (is_warn, msg) = match code {
            "checked" => (false, "✓ 已保存本次打卡与完成凭证！继续保持真实实践。"),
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
        tasks_body.push_str(&format!(
            r#"<div class="native-notice{}">{msg}</div>"#,
            if is_warn { " warn" } else { "" }
        ));
    }

    if today_count >= 3 {
        tasks_body.push_str(&format!(
            r#"<div class="native-notice warn">今日已完成 {today_count} 项练习。建议留出真实消化和实践的时间，明天再推进下一项效果更稳。</div>"#
        ));
    }

    tasks_body.push_str(
        r#"<div class="native-guide-box">
  <b>怎么用这个成长计划？（3 句话看懂）</b>
  <ol>
    <li><b>怎么分阶段</b>：前 30 天拆成 4 周，<b>每周只需专注 3 件小事</b>；后 2 个月沉淀成 3 个阶段成果，合起来就是一套完整的 90 天成长路线。</li>
    <li><b>怎么防随便乱点</b>：默认只开放第 1 周，<b>完成本周至少 2 项才自动解锁下一周</b>，未解锁的未来阶段可预览但不能跨周乱点。</li>
    <li><b>怎么算打卡完成</b>：现实中做完一次后，点「填完成记录」写下<b>至少 8 个字的具体做法和感受</b>才能提交，系统会记住完成日期与文字凭证，并可自动同步进观察日记。</li>
  </ol>
</div>"#,
    );

    if let Some(p) = plan {
        let day = plan_day_number(p.started_at, now_ts);
        let start_date = format_cn_date(p.started_at);
        tasks_body.push_str(&format!(
            r#"<div class="native-plan-bar">
  <div><strong>进行中 · 第 {day} 天（总进度 {done_count}/15）</strong><small>开始日期：{start_date} · 今日已打卡 {today_count} 项</small></div>
  <details class="native-checkin-details" style="margin:0"><summary class="undo">重开计划</summary>
    <form method="post" action="/journal/reset"><input type="hidden" name="kind" value="{active_kind}"><button class="native-secondary" type="submit">确认清空并从第 1 天重来</button></form>
  </details>
</div>"#
        ));
    } else {
        tasks_body.push_str(&format!(
            r#"<div class="native-plan-bar">
  <div><strong>尚未启动 {active_kind} 成长计划</strong><small>点击开始记录第 1 天，或直接在第 1 周完成首项打卡自动开始</small></div>
  <form method="post" action="/journal/start" style="margin:0"><input type="hidden" name="kind" value="{active_kind}"><button class="native-primary" style="margin:0" type="submit">开始第 1 天</button></form>
</div>"#
        ));
    }

    tasks_body.push_str(r#"<form class="native-filter-form" method="get" action="/journal"><div class="native-filter-row"><select name="kind">"#);
    for k in PERSONALITY_KINDS {
        let sel = if k == active_kind { " selected" } else { "" };
        tasks_body.push_str(&format!(
            r#"<option value="{k}"{sel}>{k} · {}</option>"#,
            profile_for(k).name
        ));
    }
    tasks_body.push_str(
        r#"</select><button class="native-secondary" type="submit">切换人格清单</button></div></form>"#,
    );
    if !is_pro {
        tasks_body.push_str(&native_pro_lock(
            FeatureGate::GrowthJournal,
            entitlement,
            &format!("/journal?kind={active_kind}"),
        ));
        let first_group = &GROWTH_STAGE_GROUPS[0];
        let first_slice = &tasks[first_group.range_start..first_group.range_end];
        tasks_body.push_str(&format!(
            r#"<section class="native-stage-block"><div class="native-stage-head"><div><b>{}</b><small>{}</small></div><span class="native-badge tier-free">预览 3/15</span></div>"#,
            first_group.title, first_group.window_label
        ));
        for task in first_slice {
            tasks_body.push_str(&format!(
                r#"<div class="native-task-box"><h3>{}</h3><p><b>具体做法：</b>{}</p></div>"#,
                escape_html(task.title),
                escape_html(task.detail)
            ));
        }
        tasks_body.push_str("</section>");
        for group in GROWTH_STAGE_GROUPS.iter().skip(1) {
            tasks_body.push_str(&format!(
                r#"<section class="native-stage-block locked"><div class="native-stage-head"><div><b>{}</b><small>{}</small></div><span class="native-badge tier-rules">🔒 Pro</span></div><p class="native-stage-hint">{}</p></section>"#,
                group.title, group.window_label, group.goal_hint
            ));
        }
        let notes_locked = format!(
            "{}{}",
            app_heading(
                "观察日记",
                "自我观察日记",
                "记录高能充能或明显消耗的场景，沉淀个人使用说明书。"
            ),
            native_pro_lock(
                FeatureGate::GrowthJournal,
                entitlement,
                &format!("/journal?kind={active_kind}"),
            )
        );
        return render_page(
            "成长计划",
            "services",
            Some(r#"<div class="native-history-bar"><a href="/services">‹ 成长</a><span>90 天分阶段成长计划</span></div>"#.to_string()),
            vec![
                AppPane::new("成长计划", tasks_body),
                AppPane::new("观察日记", notes_locked),
            ],
        );
    }

    for group in &GROWTH_STAGE_GROUPS {
        let slice = &tasks[group.range_start..group.range_end];
        let stage_done = slice
            .iter()
            .filter(|t| done_set.contains(t.task_id))
            .count();
        let stage_lock = growth_stage_lock_reason(active_kind, group.index, &done_set);
        let stage_badge = if stage_done == slice.len() {
            format!(
                r#"<span class="native-badge tier-high">✓ 已完成 {stage_done}/{}</span>"#,
                slice.len()
            )
        } else if stage_lock.is_some() {
            r#"<span class="native-badge tier-rules">🔒 待解锁</span>"#.to_string()
        } else {
            format!(
                r#"<span class="native-badge tier-smooth">进行中 {stage_done}/{}</span>"#,
                slice.len()
            )
        };
        tasks_body.push_str(&format!(
            r#"<section class="native-stage-block{}">
  <div class="native-stage-head">
    <div><b>{}</b><small>{}</small></div>
    {stage_badge}
  </div>
  <p class="native-stage-hint">{}</p>"#,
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
                tasks_body.push_str(&format!(
                    r#"<div class="native-task-box done">
  <h3>✓ {}</h3>
  <p><span class="native-badge tier-high">{done_date} 完成</span> <span class="native-badge">{feeling_lbl}</span></p>
  <div class="native-task-proof"><b>我的完成记录：</b>{proof_text}</div>
  <details class="native-checkin-details"><summary class="undo">误操作？撤回这条打卡</summary>
    <form method="post" action="/journal/checkin">
      <input type="hidden" name="kind" value="{active_kind}">
      <input type="hidden" name="task_id" value="{}">
      <input type="hidden" name="completed" value="0">
      <button class="native-secondary" type="submit">确认撤回本次打卡</button>
    </form>
  </details>
</div>"#,
                    escape_html(task.title),
                    task.task_id
                ));
            } else if let Some(reason) = task_lock {
                tasks_body.push_str(&format!(
                    r#"<div class="native-task-box locked">
  <h3>{}</h3>
  <p><b>具体做法：</b>{}</p>
  <div class="native-task-lock">🔒 {reason}</div>
</div>"#,
                    escape_html(task.title),
                    escape_html(task.detail)
                ));
            } else {
                tasks_body.push_str(&format!(
                    r#"<div class="native-task-box">
  <h3>{}</h3>
  <p><b>具体做法：</b>{}</p>
  <p><b>验收标准：</b>真实完成一次后，在下方写下至少 {MIN_CHECKIN_PROOF_CHARS} 字的具体场景与结果即可通过打卡。</p>
  <details class="native-checkin-details">
    <summary>去打卡 · 填完成记录</summary>
    <form method="post" action="/journal/checkin">
      <input type="hidden" name="kind" value="{active_kind}">
      <input type="hidden" name="task_id" value="{}">
      <input type="hidden" name="completed" value="1">
      <textarea name="proof_note" minlength="{MIN_CHECKIN_PROOF_CHARS}" maxlength="400" required placeholder="写下你具体做了什么、对方反应或你的收获（至少 {MIN_CHECKIN_PROOF_CHARS} 个字）…"></textarea>
      <select name="feeling">
        <option value="great">体感：很有收获</option>
        <option value="stretched">体感：有点别扭但做到了</option>
        <option value="retry">体感：完成了一次，还想再练</option>
      </select>
      <label class="native-check-inline"><input type="checkbox" name="sync_note" value="1" checked> 同时写入「观察日记」留档</label>
      <button class="native-primary" style="margin:0" type="submit">提交完成记录并打卡</button>
    </form>
  </details>
</div>"#,
                    escape_html(task.title),
                    escape_html(task.detail),
                    task.task_id
                ));
            }
        }
        tasks_body.push_str("</section>");
    }

    let mut notes_body = app_heading(
        "观察日记",
        "自我观察日记",
        "记录高能充能或明显消耗的场景，沉淀个人使用说明书。",
    );
    notes_body.push_str(r#"<form class="native-filter-form" method="post" action="/journal/note">
  <div class="native-filter-row">
    <select name="category"><option value="career">职业</option><option value="learning">学习</option><option value="love">爱情</option><option value="life">生活</option><option value="friendship">交友</option><option value="growth">成长</option></select>
    <select name="energy_level"><option value="high">高能充能</option><option value="steady" selected>平稳如常</option><option value="drained">明显消耗</option></select>
  </div>
  <input name="title" maxlength="60" required placeholder="场景标题">
  <textarea name="body" required placeholder="发生了什么？什么触发了高能或消耗？"></textarea>
  <button class="native-primary" style="margin:0" type="submit">保存观察日记</button>
</form>
<div class="native-chip-row">
  <a href="/journal?pane=1">全部</a>
  <a href="/journal?category=career&pane=1">职业</a>
  <a href="/journal?category=learning&pane=1">学习</a>
  <a href="/journal?category=love&pane=1">爱情</a>
  <a href="/journal?category=life&pane=1">生活</a>
  <a href="/journal?category=friendship&pane=1">交友</a>
  <a href="/journal?category=growth&pane=1">成长</a>
</div>
<div class="native-reading-list">"#);
    let notes = snapshot
        .map(|s| s.growth_notes.as_slice())
        .unwrap_or_default();
    for note in notes.iter().filter(|n| {
        category_filter
            .map(|c| c.is_empty() || n.category == c)
            .unwrap_or(true)
    }) {
        notes_body.push_str(&format!(
            r#"<article><h2>{}</h2><p><span class="native-badge">{} · {}</span></p><p style="margin-top:6px">{}</p><form method="post" action="/journal/delete-note" style="margin-top:8px"><input type="hidden" name="note_id" value="{}"><button class="native-secondary" type="submit">删除</button></form></article>"#,
            escape_html(&note.title),
            topic_label(&note.category),
            energy_level_label(&note.energy_level),
            escape_html(&note.body),
            escape_html(&note.id)
        ));
    }
    notes_body.push_str("</div>");

    render_page(
        "成长计划",
        "services",
        Some(r#"<div class="native-history-bar"><a href="/services">‹ 成长</a><span>90 天分阶段成长计划</span></div>"#.to_string()),
        vec![AppPane::new("成长计划", tasks_body), AppPane::new("观察日记", notes_body)],
    )
}

// ==================== Services, Theory, Pro, Privacy ====================
pub fn render_services_page(
    active: Option<&str>,
    snapshot: Option<&AccountSnapshot>,
    entitlement: &EntitlementSnapshot,
) -> String {
    let my_kind = snapshot
        .and_then(|s| s.best.as_ref())
        .map(|b| b.kind.as_str())
        .unwrap_or("INTP");
    let studio = format!(
        "{}<div class=\"native-action-list\">
  <a href=\"/journal?kind={my_kind}\"><b>90 天分阶段成长计划与日记</b><span>按周解锁 {my_kind} 专属 15 项练习，附完成凭证与能量日记</span></a>
  <a href=\"/careers?kind={my_kind}\"><b>84+ 细分职业探索库</b><span>查看与 {my_kind} 匹配的岗位与避坑预警</span></a>
  <a href=\"/pro\"><b>MBTI Pro 专业版权益（{}）</b><span>升级专业版、恢复购买或管理订阅</span></a>
  <a href=\"/privacy\"><b>隐私政策与科学边界</b><span>离线数据主权、心理测量说明与开源字体许可</span></a>
  <a href=\"/terms\"><b>服务条款与自动续费说明</b><span>购买授权、订阅续期与退款规则</span></a>
</div>",
        app_heading("成长工具", "成长工具箱与咨询", "把人格洞察转化为可验证的日常行动。"),
        entitlement.tier.label()
    );
    let mut domains_body = app_heading(
        "定制专栏",
        &format!("{my_kind} 六大定制专栏"),
        "基于当前已测人格一键直达 6 节实操指南。",
    );
    domains_body.push_str("<div class=\"native-action-list\">");
    for d in TopicDomain::ALL {
        let tc = topic_content(my_kind, d);
        domains_body.push_str(&format!(
            r#"<a href="/type/{my_kind}/{}"><b>{} {}</b><span>{}</span></a>"#,
            d.slug(),
            d.icon(),
            d.label(),
            escape_html(tc.lead)
        ));
    }
    domains_body.push_str("</div>");

    let mut panes = vec![
        AppPane::new("工具箱", studio),
        AppPane::new("定制专栏", domains_body),
    ];
    if let Some(d) = active.and_then(TopicDomain::parse) {
        let tc = topic_content(my_kind, d);
        panes.insert(
            0,
            AppPane::new(
                d.short_label(),
                format!(
                    "{}<a class=\"native-primary\" href=\"/type/{my_kind}/{}\">阅读 {my_kind} 完整专栏 →</a>",
                    app_heading(d.label(), &format!("{my_kind} · {}", d.label()), tc.lead),
                    d.slug()
                ),
            ),
        );
    }
    render_page("成长与工具", "services", None, panes)
}

pub fn render_theory_page() -> String {
    let mut panes = vec![AppPane::new(
        "说明",
        format!(
            "{}<div class=\"native-reading\"><p>MBTI、20 项子维度与荣格八维用于提出自我观察与沟通假设，不构成临床诊断、招聘硬筛或命运判决。</p></div>",
            app_heading("阅读说明", "四维与荣格八维说明", "偏好没有高低之分，成熟在于扩大行为弹性。")
        ),
    )];
    for (label, title, body) in [
        (
            "E / I",
            "外向与内向",
            "能量来源：外向靠外部互动充能，内向靠安静独处整理回血。",
        ),
        (
            "S / N",
            "实感与直觉",
            "信息入口：S 重事实证据与细节步骤，N 重模式规律与未来可能。",
        ),
        (
            "T / F",
            "思考与情感",
            "判断准则：T 先看逻辑一致与公平效率，F 先看价值底线与人际处境。",
        ),
        (
            "J / P",
            "判断与知觉",
            "行动节奏：J 偏前置规划与及早定案，P 偏弹性探索与动态调整。",
        ),
    ] {
        panes.push(AppPane::new(
            label,
            format!(
                "{}<div class=\"native-reading\"><p>{body}</p></div>",
                app_heading("四维偏好", title, "四维偏好之一")
            ),
        ));
    }
    panes.push(AppPane::new(
        "N 与 P",
        format!(
            "{}<div class=\"native-reading-list\"><article><h2>直觉 N 是信息镜头</h2><p>回答「你首先注意什么」：模式、隐喻、联系与趋势。</p></article><article><h2>知觉 P 是行动节奏</h2><p>回答「你如何组织安排」：开放、灵活、保留选择。</p></article><article><h2>一句话记住</h2><p>N 是望远镜，P 是方向盘；NJ 既有直觉又善规划，SP 既务实又爱应变。</p></article></div>",
            app_heading("常见混淆", "直觉 N 与知觉 P", "最常混淆的两个字母")
        ),
    ));
    panes.push(AppPane::new(
        "八维阴影",
        format!(
            "{}<div class=\"native-reading-list\"><article><h2>意识主栈（1–4 位）</h2><p>1 主导功能（天然高能）、2 辅助功能（平衡校准）、3 第三功能（中后期舒展）、4 劣势功能（压力薄弱区与成长杠杆）。</p></article><article><h2>阴影栈（5–8 位）</h2><p>5 对立面、6 批评父母、7 盲点/骗子、8 魔鬼功能，常在过度防御或极端透支时以无意识方式浮现。</p></article><article><h2>Loop 内耗循环</h2><p>高压下跳过健康的第 2 辅助功能，陷入 1-3 封闭自证循环；破局关键是主动重启第 2 辅助功能。</p></article><article><h2>Grip 高压抓握</h2><p>长期超载耗尽主栈能量后，第 4 劣势功能反常接管行为，需先降低外界刺激与身体降温。</p></article></div>",
            app_heading("荣格八维", "荣格八维、阴影与脱困", "理解深层认知动力学")
        ),
    ));
    let mut facets_theory = app_heading(
        "20 项子维度",
        "20 项行为子维度说明",
        "每个主维度拆分为 5 项日常行为侧面，解释同类型内部差异与反偏好特征。",
    );
    facets_theory.push_str("<div class=\"native-reading-list\">");
    for f in &FACET_METAS {
        facets_theory.push_str(&format!(
            "<article><h2>{}（{} {} vs {} {}）</h2><p>{}</p></article>",
            escape_html(f.name),
            f.left_char,
            escape_html(f.left_label),
            f.right_char,
            escape_html(f.right_label),
            escape_html(f.summary)
        ));
    }
    facets_theory.push_str("</div>");
    panes.push(AppPane::new("20子维", facets_theory));
    render_page("理论说明", "types", None, panes)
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

#[allow(clippy::too_many_arguments)]
pub fn render_pro_page(
    platform: ClientPlatform,
    entitlement: &EntitlementSnapshot,
    config: &CommercialConfig,
    transactions: &[EntitlementTransaction],
    notice: Option<&str>,
    error: Option<&str>,
    next_path: Option<&str>,
    gate_code: Option<&str>,
) -> String {
    let is_pro = entitlement.tier == PlanTier::Pro;
    let is_ios = platform == ClientPlatform::Ios;
    let next_target = next_path.unwrap_or("/pro");
    let mut body = app_heading(
        "Pro 使用权",
        "MBTI Pro 使用权中心",
        "纯时长权益购买 · 非自动续费 · 跨端同步有效天数。",
    );

    if let Some(code) = notice {
        let (is_warn, msg) = match code {
            "activated" => (false, "✓ Pro 使用权已成功叠加激活！"),
            "restored_active" => (false, "✓ 已刷新权益：当前 Pro 使用权有效。"),
            "restored_expired" => (
                true,
                "当前 Pro 使用期已到期，历史测评与数据完整保留，续购天数即可继续。",
            ),
            "restored_revoked" => (true, "对应订单已退款，权益天数已相应扣回。"),
            "restored_free" => (false, "已刷新权益：当前账号暂无有效 Pro 时长。"),
            "billing_cancelled" => (false, "已取消本次支付操作。"),
            "billing_pending" => (false, "订单处理中，付款确认后将自动叠加天数。"),
            "billing_need_login" => (
                true,
                "请先登录手机号账号后再发起购买，以确保天数记入你的平台账号。",
            ),
            "billing_conflict" => (
                true,
                "该 Apple 交易凭据已绑定至其他平台账号，不可重复或跨账号领取。",
            ),
            "billing_error" => (true, "暂未完成校验或网络连接异常，请稍后重试。"),
            _ => (false, "权益状态已更新。"),
        };
        body.push_str(&format!(
            r#"<div class="native-notice{}">{msg}</div>"#,
            if is_warn { " warn" } else { "" }
        ));
    }

    if let Some(err) = error {
        let msg = match err {
            "unconfigured_pubkey" => "⚠ 当前版本未配置签名验证公钥。",
            "expired_key" => "⚠ 该兑换码已超出兑换期限。",
            "invalid_key" => "⚠ 兑换码格式无效或校验失败。",
            other => other,
        };
        body.push_str(&format!(
            r#"<div class="native-notice warn">⚠ {}</div>"#,
            escape_html(msg)
        ));
    }

    if let Some(gate) = gate_code.and_then(gate_from_code) {
        if !is_pro {
            body.push_str(&format!(
                r#"<div class="native-notice">正在解锁：<b>{}</b></div>"#,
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
        (true, None) => "有效".to_string(),
        (false, None) => "未开通".to_string(),
    };
    let receipt_display = entitlement
        .receipt_ref
        .as_deref()
        .map(mask_receipt_ref)
        .unwrap_or_else(|| "—".to_string());
    let account_label = if entitlement.phone_masked.is_empty() {
        "未登录游客"
    } else {
        entitlement.phone_masked.as_str()
    };

    body.push_str(&format!(
        r#"<div class="native-pro-status">
  <div><small>当前账号 / 状态</small><b>{} · <span class="native-badge {}">{}</span></b></div>
  <div><small>当前档位</small><b>{}</b></div>
  <div><small>渠道 / 有效期</small><b>{} · {}</b></div>
  <div><small>凭证编号</small><b>{}</b></div>
</div>"#,
        escape_html(account_label),
        entitlement.status.css_class(),
        entitlement.status.label(),
        escape_html(plan_label(&entitlement.plan_code)),
        escape_html(provider_label(&entitlement.provider)),
        escape_html(&expiry_display),
        escape_html(&receipt_display),
    ));

    if is_pro && next_target != "/pro" {
        body.push_str(&format!(
            r#"<a class="native-primary" href="{}">继续回到刚才的页面 →</a>"#,
            escape_html(next_target)
        ));
    }

    body.push_str(
        r#"<form method="post" action="/pro/restore" style="margin:0 0 10px"><button class="native-secondary" style="width:100%" type="submit">刷新云端与已购权益状态</button></form>"#,
    );

    if is_ios {
        if !entitlement.cloud_linked && config.cloud_base_url.is_some() {
            body.push_str(&format!(
                r#"<div class="native-lock-card"><b>请先登录平台手机号账号再购买</b><p>在 iOS 上通过 Apple 购买的 30 天 / 365 天使用权将绑定至你当前登录的平台账号（支持同 Apple ID 在切换账号后分别独立购买）。</p><a class="native-primary" style="margin:0" href="/auth?next={}">先去登录手机号账号 →</a></div>"#,
                encode_query_component("/pro")
            ));
        }
        for plan in commercial_plans() {
            let hi = if plan.code == SKU_PASS_365D {
                " highlight"
            } else {
                ""
            };
            let action_btn = match plan.code {
                "free" => {
                    r#"<span class="native-badge tier-smooth">当前默认基础版</span>"#.to_string()
                }
                SKU_PASS_30D | SKU_PASS_365D => {
                    if !entitlement.cloud_linked && config.cloud_base_url.is_some() {
                        format!(
                            r#"<a class="native-secondary" style="width:100%;margin-top:8px" href="/auth?next={}">登录后通过 Apple 购买（{}）</a>"#,
                            encode_query_component("/pro"),
                            escape_html(plan.price_display)
                        )
                    } else {
                        format!(
                            r#"<a class="native-primary" style="margin:10px 0 0" href="mbti-billing://purchase?sku={}">通过 Apple 购买（{}）→</a>"#,
                            plan.code,
                            escape_html(plan.price_display)
                        )
                    }
                }
                _ => String::new(),
            };
            body.push_str(&format!(
                "<article class=\"native-plan-card{hi}\"><header><b>{}</b><strong data-store-price=\"{}\">{}</strong></header><p style=\"margin:4px 0 8px;font-size:11px;color:var(--muted)\"><b>{}</b> · {}</p><ul class=\"native-list\">{}</ul>{action_btn}</article>",
                escape_html(plan.name),
                plan.code,
                escape_html(plan.price_display),
                escape_html(plan.billing_note),
                escape_html(plan.summary),
                plan.highlights.iter().map(|h| format!("<li>{}</li>", escape_html(h))).collect::<String>(),
            ));
        }
        body.push_str(
            r#"<div class="native-disclosure">
  <b>Apple App Store 购买说明：</b>Pro 30 天使用权（¥9.9）与 Pro 365 天使用权（¥39.9）均为非续期时长商品，不涉及自动续费扣款；到期后自动恢复免费层且历史记录保留。查看 <a href="/terms" style="color:var(--teal-dark);font-weight:850">《服务与退款条款》</a> · <a href="/privacy" style="color:var(--teal-dark);font-weight:850">《隐私政策》</a>
</div>"#,
        );
    } else {
        for plan in commercial_plans() {
            let hi = if plan.code == SKU_PASS_365D {
                " highlight"
            } else {
                ""
            };
            let btn = match plan.code {
                "free" => {
                    r#"<span class="native-badge tier-smooth">基础版已包含</span>"#.to_string()
                }
                SKU_PASS_30D | SKU_PASS_365D => format!(
                    r#"<button type="button" class="native-primary" style="width:100%;margin-top:8px" data-app-pick-sku="{}">选择本方案（{}）</button>"#,
                    plan.code,
                    escape_html(plan.price_display)
                ),
                _ => String::new(),
            };
            body.push_str(&format!(
                "<article class=\"native-plan-card{hi}\"><header><b>{}</b><strong>{}</strong></header><p style=\"margin:4px 0 8px;font-size:11px;color:var(--muted)\"><b>{}</b> · {}</p><ul class=\"native-list\">{}</ul>{btn}</article>",
                escape_html(plan.name),
                escape_html(plan.price_display),
                escape_html(plan.billing_note),
                escape_html(plan.summary),
                plan.highlights.iter().map(|h| format!("<li>{}</li>", escape_html(h))).collect::<String>(),
            ));
        }

        if !entitlement.cloud_linked && config.cloud_base_url.is_some() {
            body.push_str(&format!(
                r#"<div class="native-lock-card"><b>请先登录手机号账号后再下单</b><p>登录统一手机号后，在手机端开通的天数将同步至网页、平板及所有设备。</p><a class="native-primary" style="margin:0" href="/auth?next={}">手机号登录 / 注册 →</a></div>"#,
                encode_query_component("/pro")
            ));
        } else {
            body.push_str(&format!(
                r##"<section id="app-checkout" class="native-cloud-card" style="margin-top:12px">
  <b>叠加购买 Pro 使用权（支持支付宝 / 微信）</b>
  <div class="native-filter-form" style="margin:8px 0">
    <select id="app-sku-select">
      <option value="pass_365d" selected>Pro 365 天使用权（¥39.9 / 份）</option>
      <option value="pass_30d">Pro 30 天使用权（¥9.9 / 份）</option>
    </select>
  </div>
  <div class="native-qty-row">
    <div><b style="font-size:13px">购买份数（叠加）</b><br><small style="color:var(--muted)">合计 +<span id="app-sum-days">{days_year}</span> 天 · <strong id="app-sum-amt" style="color:var(--teal-dark)">¥39.90</strong></small></div>
    <div class="native-qty-stepper">
      <button type="button" id="app-qty-dec">−</button>
      <input id="app-qty-val" type="number" value="1" min="1" max="12" readonly>
      <button type="button" id="app-qty-inc">+</button>
    </div>
  </div>
  <div style="display:grid;grid-template-columns:1fr 1fr;gap:8px">
    <button type="button" class="native-primary native-pay-alipay" id="app-pay-alipay" style="margin:0">支付宝支付</button>
    <button type="button" class="native-primary native-pay-wechat" id="app-pay-wechat" style="margin:0">微信支付</button>
  </div>
</section>
<div id="app-qr-modal" class="native-qr-modal" hidden>
  <div class="native-qr-card">
    <div style="display:flex;justify-content:space-between;align-items:center"><b>完成支付叠加 Pro 天数</b><button type="button" id="app-qr-close" class="native-secondary" style="min-height:32px">关闭</button></div>
    <div id="app-qr-meta" style="font-size:12px;color:var(--muted)"></div>
    <div id="app-qr-box" class="native-qr-box"></div>
    <div id="app-qr-status" class="native-notice" style="margin:0">等待付款确认...</div>
    <a id="app-qr-launch" class="native-primary" style="margin:0" href="#" hidden>拉起支付 App 完成付款 →</a>
    {sandbox_btn}
  </div>
</div>
<script>
(()=>{{
  const sku=document.getElementById('app-sku-select');
  const qty=document.getElementById('app-qty-val');
  const dEl=document.getElementById('app-sum-days');
  const aEl=document.getElementById('app-sum-amt');
  const sync=()=>{{
    if(!sku||!qty)return;
    const yr=sku.value==='pass_365d';
    const q=Math.max(1,Math.min(12,Number(qty.value||1)));
    qty.value=q;
    dEl.textContent=String(q*(yr?{days_year}:{days_month}));
    aEl.textContent='¥'+((q*(yr?3990:990))/100).toFixed(2);
  }};
  document.querySelectorAll('[data-app-pick-sku]').forEach(b=>b.addEventListener('click',()=>{{
    sku.value=b.getAttribute('data-app-pick-sku');sync();
    document.getElementById('app-checkout')?.scrollIntoView({{behavior:'smooth'}});
  }}));
  sku?.addEventListener('change',sync);
  document.getElementById('app-qty-dec')?.addEventListener('click',()=>{{qty.value=Math.max(1,Number(qty.value)-1);sync();}});
  document.getElementById('app-qty-inc')?.addEventListener('click',()=>{{qty.value=Math.min(12,Number(qty.value)+1);sync();}});
  sync();
  const modal=document.getElementById('app-qr-modal');
  const meta=document.getElementById('app-qr-meta');
  const qrBox=document.getElementById('app-qr-box');
  const stEl=document.getElementById('app-qr-status');
  const launchEl=document.getElementById('app-qr-launch');
  let orderNo=null,timer=null;
  document.getElementById('app-qr-close')?.addEventListener('click',()=>{{modal.hidden=true;if(timer)clearInterval(timer);}});
  const create=async channel=>{{
    const res=await fetch('/api/pay/orders',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify({{sku_code:sku.value,quantity:Number(qty.value||1),channel}})}});
    const d=await res.json();
    if(!res.ok||!d.order_no){{
      if(res.status===401){{location.href='/auth?next=%2Fpro&notice=need_login';return;}}
      alert(d.message||'下单失败');return;
    }}
    orderNo=d.order_no;
    meta.textContent=`订单 ${{d.order_no}} · ¥${{(d.amount_fen/100).toFixed(2)}}（+${{d.grant_days}} 天）`;
    qrBox.innerHTML=d.qr_svg||'<p style="font-size:12px">请点击下方按钮拉起支付</p>';
    if(d.pay_url){{launchEl.hidden=false;launchEl.href='mbti-pay://launch?url='+encodeURIComponent(d.pay_url);}}else{{launchEl.hidden=true;}}
    stEl.textContent='等待付款确认...';
    modal.hidden=false;
    if(timer)clearInterval(timer);
    timer=setInterval(async()=>{{
      if(!orderNo)return;
      const r=await fetch('/api/pay/orders/'+encodeURIComponent(orderNo));
      const s=await r.json();
      const ost=s.order?.status||s.status;
      if(ost==='paid'){{clearInterval(timer);location.href='/pro?notice=activated';}}
    }},2000);
  }};
  document.getElementById('app-pay-alipay')?.addEventListener('click',()=>create('alipay_wap'));
  document.getElementById('app-pay-wechat')?.addEventListener('click',()=>create('wechat_h5'));
  document.getElementById('app-pay-sandbox')?.addEventListener('click',async()=>{{
    if(!orderNo)return;
    const r=await fetch('/api/pay/sandbox/complete',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify({{order_no:orderNo}})}});
    if(r.ok){{location.href='/pro?notice=activated';}}
  }});
}})();
</script>"##,
                days_year = DAYS_PASS_365D,
                days_month = DAYS_PASS_30D,
                sandbox_btn = if config.pay_sandbox {
                    r#"<button type="button" id="app-pay-sandbox" class="native-secondary" style="width:100%">模拟支付成功（测试环境）</button>"#
                } else {
                    ""
                }
            ));
        }

        body.push_str(&format!(
            r#"<details id="offline-license-box" class="native-faq-box" style="margin-top:12px">
  <summary>使用礼品/时长兑换码激活 ▾</summary>
  <p style="margin:6px 0 8px">如有 <code>MBTI-PRO-...</code> 时长兑换码，可粘贴至下方直接叠加对应天数。</p>
  <form class="native-filter-form" method="post" action="/pro/activate" style="margin:0">
    <input type="hidden" name="next" value="{}">
    <textarea name="license_key" required placeholder="粘贴完整 MBTI-PRO-... 兑换码"></textarea>
    <button class="native-primary" style="margin:0" type="submit">验证并叠加天数</button>
  </form>
</details>
<div class="native-disclosure">
  <b>购买透明说明：</b>Pro 30 天使用权（¥9.9）与 Pro 365 天使用权（¥39.9）均为一次性按时长购买，无自动续费、到期不扣费。支持支付宝与微信直连支付。查看 <a href="/terms" style="color:var(--teal-dark);font-weight:850">《服务与退款条款》</a> · <a href="/privacy" style="color:var(--teal-dark);font-weight:850">《隐私政策》</a>
</div>"#,
            escape_html(next_target)
        ));
    }

    if !transactions.is_empty() {
        body.push_str(
            "<h2 class=\"native-subtitle\">近期权益变更记录</h2><div class=\"native-reading-list\">",
        );
        for tx in transactions {
            body.push_str(&format!(
                "<article><h2>{} · {}</h2><p>{} · {}（凭证：{}）</p><p>{}</p></article>",
                escape_html(plan_label(&tx.plan_code)),
                escape_html(&tx.action),
                escape_html(provider_label(&tx.provider)),
                format_unix_date(tx.created_at),
                escape_html(&mask_receipt_ref(&tx.receipt_ref)),
                escape_html(&tx.note),
            ));
        }
        body.push_str("</div>");
    }

    if entitlement.preview_switch_enabled {
        body.push_str(&format!(
            r#"<div class="native-filter-form" style="margin-top:14px">
  <b style="font-size:12px;color:var(--muted)">开发视角切换（已通过环境变量启用）</b>
  <form method="post" action="/pro/mode" style="margin:0"><input type="hidden" name="tier" value="pro"><button class="{}" style="width:100%" type="submit">切换为 Pro 完整视角</button></form>
  <form method="post" action="/pro/mode" style="margin:0"><input type="hidden" name="tier" value="free"><button class="{}" style="width:100%" type="submit">切换为 Free 免费体验视角</button></form>
</div>"#,
            if is_pro { "native-primary" } else { "native-secondary" },
            if !is_pro { "native-primary" } else { "native-secondary" }
        ));
    }

    render_page(
        "Pro 使用权",
        "services",
        Some(r#"<div class="native-history-bar"><a href="/services">‹ 成长</a><span>Pro 使用权中心</span></div>"#.to_string()),
        vec![AppPane::new("Pro 方案", body)],
    )
}

pub fn render_pro_gate_page(
    gate: FeatureGate,
    entitlement: &EntitlementSnapshot,
    next_path: &str,
) -> String {
    let body = format!(
        "{}{}",
        app_heading(
            "Pro 专享",
            gate.title(),
            &format!("当前视角：{}", entitlement.tier.label())
        ),
        native_pro_lock(gate, entitlement, next_path)
    );
    render_page(
        "Pro 专业版解锁",
        "services",
        Some(r#"<div class="native-history-bar"><a href="/">‹ 首页</a><span>免费预览与 Pro 解锁</span></div>"#.to_string()),
        vec![AppPane::new("权益解锁", body)],
    )
}

pub fn render_privacy_page(support_email: Option<&str>) -> String {
    let contact = support_email
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("请通过应用内反馈入口或发行方公开联系渠道提交请求");
    let body = format!(
        "{}<div class=\"native-reading-list\">
  <article><h2>1. 手机号账号与云端数据安全</h2><p>支持免登录免费体验本机 40 题探索；登录统一手机号账号后经 HTTPS 加密跨端同步。支持随时导出全量 JSON 备份，或通过短信验证一键注销账号、彻底清除云端数据并释放手机号。</p></article>
  <article><h2>2. 心理测量科学边界</h2><p>本应用用于自我觉察、职业探索与沟通参考，不构成临床心理诊断、医疗意见、法律或财务建议，亦不得作为招聘淘汰唯一标准。</p></article>
  <article><h2>3. 开源字体与售后联系</h2><p>导出文档内嵌基于 SIL OFL 1.1 的 Noto Sans SC 裁剪中文字体子集。隐私与售后支持：{}</p></article>
</div><a class=\"native-secondary\" style=\"width:100%;margin-top:10px\" href=\"/terms\">查看服务与退款条款 →</a>",
        app_heading("隐私与边界", "隐私政策与科学边界", "公开分发透明合规声明"),
        escape_html(contact)
    );
    render_page(
        "隐私与边界",
        "services",
        Some(r#"<div class="native-history-bar"><a href="/services">‹ 成长</a><span>隐私与合规</span></div>"#.to_string()),
        vec![AppPane::new("政策声明", body)],
    )
}

pub fn render_terms_page(support_email: Option<&str>) -> String {
    let contact = support_email
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("请通过购买渠道帮助入口或发行方联系渠道提交协助请求");
    let body = format!(
        "{}<div class=\"native-reading-list\">
  <article><h2>1. 免费服务与 Pro 使用权</h2><p>免费体验版永久开放 40 题测评、基础画像、16 型图鉴、2 位关系簿、1 个本机档案与全量 JSON 备份；Pro 提供 30 天（¥9.9）与 365 天（¥39.9）纯时长购买，支持多次购买直接叠加天数，无自动续费。</p></article>
  <article><h2>2. 非续费到期与多端规则</h2><p>到期后不会自动扣费，历史测评、关系簿与打卡数据完整保留；同一平台账号购买的时长在网页、iOS、Android、平板与电脑全端同步有效。</p></article>
  <article><h2>3. 退款政策与联系支持</h2><p>Apple App Store 退款遵循 Apple 官方规则；支付宝与微信支付退款按原路退回；退款成功后系统相应扣回对应订单赋予的有效天数。联系支持：{}</p></article>
</div><a class=\"native-secondary\" style=\"width:100%;margin-top:10px\" href=\"/pro\">返回 Pro 使用权中心 →</a>",
        app_heading("服务条款", "服务条款与时长使用规则", "请在使用及购买前仔细阅读"),
        escape_html(contact)
    );
    render_page(
        "服务条款",
        "services",
        Some(r#"<div class="native-history-bar"><a href="/services">‹ 成长</a><span>服务条款</span></div>"#.to_string()),
        vec![AppPane::new("条款全文", body)],
    )
}

// ==================== Report Page (Preserves AppSmokeTest DOM Contracts) ====================
fn dimension_meta(
    left: char,
    right: char,
) -> (&'static str, &'static str, &'static str, &'static str) {
    match (left, right) {
        ('E', 'I') => (
            "dimension-ei",
            "E / I：能量方向",
            "E 更自然地通过外部互动、即时反馈和行动交换获得能量。",
            "I 更自然地通过独处、内部整理和深度思考恢复能量。",
        ),
        ('S', 'N') => (
            "dimension-sn",
            "S / N：信息入口",
            "S 更信任可观察事实、具体经验、步骤和已经验证的细节。",
            "N 更容易注意模式、隐含联系、未来可能性和概念意义。",
        ),
        ('T', 'F') => (
            "dimension-tf",
            "T / F：判断依据",
            "T 做决定时更先检查逻辑一致、因果关系和公平标准。",
            "F 做决定时更先考虑价值取向、关系影响和人的具体处境。",
        ),
        ('J', 'P') => (
            "dimension-jp",
            "J / P：外部节奏",
            "J 更偏好提前确定、建立计划、完成闭环和获得可控感。",
            "P 更偏好继续探索、根据现场调整并为新信息保留选择。",
        ),
        _ => ("dimension-other", "偏好维度", "左极偏好", "右极偏好"),
    }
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

    // Dimension explanation pane sits at index 11
    let mut overview = format!(
        "{}<div class=\"native-result-hero {}\">{}<div><small>{} · 稳态 {}%</small><strong>{}</strong><b>{}</b><span>{}</span></div><button class=\"native-confidence\" type=\"button\" data-native-open=\"1\" aria-label=\"查看置信度和深度解释\"><b>{}%</b><small>子维</small></button></div><p class=\"native-avatar-story\">{}</p><p class=\"native-lead\">{}</p>",
        app_heading("人格画像", "你的人格画像", "结果用于自我觉察与沟通参考，不构成临床诊断。"),
        role_class(&result.kind),
        avatar_image(&result.kind, "native-result-avatar"),
        escape_html(profile.avatar_name),
        result.stability_score,
        escape_html(&result.type_with_stability()),
        escape_html(profile.name),
        escape_html(profile.role),
        result.confidence,
        escape_html(profile.avatar_story),
        escape_html(profile.core_summary)
    );
    if report_id.is_some() {
        overview.push_str(
            r#"<div class="native-saved-note"><span>✓ 已保存到当前用户档案</span><a href="/history">查看测评记录 →</a></div>"#,
        );
    }
    overview.push_str("<div class=\"native-dimension-list\">");
    for dimension in result.dimensions {
        let (focus_id, title, _, _) = dimension_meta(dimension.left, dimension.right);
        overview.push_str(&format!(
            "<button class=\"native-metric-link\" type=\"button\" data-native-open=\"11\" data-native-focus=\"{focus_id}\" aria-label=\"查看{title}解释\"><div><b>{title}</b><strong>{} {}% <small>查看解释 ›</small></strong></div><i><span style=\"width:{}%\"></span></i></button>",
            dimension.winner, dimension.percent, dimension.percent
        ));
    }
    overview.push_str("</div>");
    if !result.close_types.is_empty() {
        overview.push_str("<div class=\"native-chip-row\">");
        for c in &result.close_types {
            overview.push_str(&format!(
                r#"<a href="/compare/{}/{}">边界辨析：{} vs {} ›</a>"#,
                result.kind, c.kind, result.kind, c.kind
            ));
        }
        overview.push_str("</div>");
    }
    overview.push_str("<div class=\"native-export-row\">");
    if let Some(id) = report_id {
        if is_pro {
            overview.push_str(&format!(
                "<a href=\"/report/{id}/export.pdf\" download>导出 PDF</a><a href=\"/report/{id}/export.docx\" download>导出 Word</a>"
            ));
        } else {
            overview
                .push_str("<a href=\"/pro\">Pro 解锁 PDF</a><a href=\"/pro\">Pro 解锁 Word</a>");
        }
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
        overview.push_str(&format!("<form method=\"post\" action=\"/export.pdf\">{hidden}<button>导出 PDF</button></form><form method=\"post\" action=\"/export.docx\">{hidden}<button>导出 Word</button></form>"));
    }
    overview.push_str("</div>");
    if answers.len() >= CONTINUOUS_BASE_COUNT {
        overview.push_str(&format!(
            "<a class=\"native-report-continuous\" href=\"/test?continuous=1\"><b>∞ 持续探索</b><span>已累计 {} 道 · 题库持续更新中</span><i>继续更新画像 →</i></a>",
            answers.len()
        ));
    }

    // Pane 1: 20 Facets
    let facets_pane = if is_pro {
        let mut s = app_heading(
            "20 FACETS",
            "20 项行为子维度",
            "紫色标注为你与刻板印象不同的反偏好亮点。",
        );
        s.push_str("<div class=\"native-facet-list\">");
        for f in &result.facets {
            let cls = if f.is_out_of_preference {
                "native-facet-card out-pref"
            } else {
                "native-facet-card"
            };
            let tag = if f.is_out_of_preference {
                " <span class=\"native-badge out-pref\">反偏好</span>"
            } else {
                ""
            };
            s.push_str(&format!(
                "<div class=\"{cls}\"><header><b>{}{tag}</b><strong>{} {}%</strong></header><i><span style=\"width:{}%\"></span></i><small>{}</small></div>",
                escape_html(f.meta.name),
                escape_html(f.winner_label()),
                f.percent,
                f.percent,
                escape_html(if f.note.is_empty() { f.meta.summary } else { &f.note })
            ));
        }
        s.push_str("</div>");
        s
    } else {
        let out_pref = result
            .facets
            .iter()
            .filter(|f| f.is_out_of_preference)
            .count();
        let next_url = report_id
            .map(|id| format!("/report/{id}?pane=1"))
            .unwrap_or_else(|| "/pro".to_string());
        format!(
            r#"<div class="native-notice">本次测算已算出 {out_pref} 项反偏好亮点与全部 20 项行为侧面，升级 Pro 立即可见。</div>{}"#,
            native_pro_lock(FeatureGate::FacetsAndCognitive, entitlement, &next_url)
        )
    };

    // Pane 2: Jungian 8 Cognitive Functions
    let cognitive_pane = if is_pro {
        let mut s = app_heading("荣格八维", "荣格八维与阴影栈", profile.shadow_summary);
        s.push_str(&format!(
            "<div class=\"native-svg-wrap\">{}</div><div class=\"native-reading-list\">",
            render_cognitive_svg(&result.cognitive_scores)
        ));
        for c in &result.cognitive_scores {
            s.push_str(&format!(
                "<article><h2>{} · {}（活跃 {}）</h2><p>{}</p></article>",
                escape_html(c.code),
                escape_html(c.role_in_stack),
                c.score,
                escape_html(c.description)
            ));
        }
        s.push_str("</div>");
        s
    } else {
        let next_url = report_id
            .map(|id| format!("/report/{id}?pane=2"))
            .unwrap_or_else(|| "/pro".to_string());
        native_pro_lock(FeatureGate::FacetsAndCognitive, entitlement, &next_url)
    };

    // Pane 3: Loop & Grip
    let loop_grip_pane = if is_pro {
        format!(
            "{}<div class=\"native-reading-list\"><article><h2>内耗循环：{}</h2><p>{}</p><p><b>诱因：</b>{}</p><ul class=\"native-list\">{}</ul></article><article><h2>高压抓握：{}</h2><p>{}</p><p><b>诱因：</b>{}</p><ul class=\"native-list\">{}</ul></article></div>",
            app_heading("压力与复原", "Loop 与 Grip 脱困", "识别压力前兆并按步骤复位。"),
            escape_html(profile.loop_pattern.name),
            escape_html(profile.loop_pattern.symptoms),
            escape_html(profile.loop_pattern.triggers),
            profile.loop_pattern.recovery.iter().map(|x| format!("<li>{}</li>", escape_html(x))).collect::<String>(),
            escape_html(profile.grip_pattern.name),
            escape_html(profile.grip_pattern.symptoms),
            escape_html(profile.grip_pattern.triggers),
            profile.grip_pattern.recovery.iter().map(|x| format!("<li>{}</li>", escape_html(x))).collect::<String>(),
        )
    } else {
        let next_url = report_id
            .map(|id| format!("/report/{id}?pane=3"))
            .unwrap_or_else(|| "/pro".to_string());
        native_pro_lock(FeatureGate::FacetsAndCognitive, entitlement, &next_url)
    };

    // Pane 4: Strengths
    let mut strengths_pane = app_heading("核心优势", "五大深度优势", profile.inner_motivation);
    strengths_pane.push_str("<div class=\"native-reading-list\">");
    for s in profile.strengths {
        strengths_pane.push_str(&format!(
            "<article><h2>{}</h2><p><b>高能场景：</b>{}</p><p>{}</p></article>",
            escape_html(s.title),
            escape_html(s.scene),
            escape_html(s.guidance)
        ));
    }
    strengths_pane.push_str("</div>");

    // Pane 5: Blindspots
    let mut blindspots_pane =
        app_heading("盲点修正", "五大盲点与修正", "提前识别优势过载与高压代价。");
    blindspots_pane.push_str("<div class=\"native-reading-list\">");
    for b in profile.blindspots {
        blindspots_pane.push_str(&format!(
            "<article><h2>{}</h2><p><b>触发场景：</b>{}</p><p><b>修正动作：</b>{}</p></article>",
            escape_html(b.title),
            escape_html(b.scene),
            escape_html(b.guidance)
        ));
    }
    blindspots_pane.push_str("</div>");

    // Pane 6: Career
    let mut career_pane = app_heading("职业战略", "职业规划与避坑", career_prof.mission_statement);
    career_pane.push_str("<div class=\"native-action-list\">");
    for j in rec_jobs {
        career_pane.push_str(&format!(
            r#"<a href="/careers/{}"><b>{}</b><span>{}</span></a>"#,
            j.slug,
            escape_html(j.title),
            escape_html(j.one_liner)
        ));
    }
    if is_pro {
        career_pane.push_str(&format!(
            "</div><h2 class=\"native-subtitle\">理想工作环境与求职战略</h2><div class=\"native-reading-list\"><article><h2>五维理想环境</h2><ul class=\"native-list\"><li><b>协作密度：</b>{}</li><li><b>自主度：</b>{}</li><li><b>反馈周期：</b>{}</li><li><b>层级容忍：</b>{}</li><li><b>变化节奏：</b>{}</li></ul></article><article><h2>领导、向上管理与面试谈薪</h2><p><b>领导风格：</b>{}</p><p><b>向上管理：</b>{}</p><p><b>简历与 STAR 面试：</b>{}</p><p><b>谈薪策略：</b>{}</p></article><article><h2>低风险转行微实验</h2><ul class=\"native-list\">{}</ul></article></div><h2 class=\"native-subtitle\">四大避坑岗位与重构</h2><div class=\"native-reading-list\">",
            escape_html(career_prof.ideal_work_env.collaboration_density),
            escape_html(career_prof.ideal_work_env.autonomy_need),
            escape_html(career_prof.ideal_work_env.feedback_cycle),
            escape_html(career_prof.ideal_work_env.hierarchy_tolerance),
            escape_html(career_prof.ideal_work_env.change_cadence),
            escape_html(career_prof.as_leader),
            escape_html(career_prof.upward_management),
            escape_html(career_prof.resume_and_interview),
            escape_html(career_prof.negotiation_strategy),
            career_prof
                .career_pivot_experiments
                .iter()
                .map(|e| format!("<li>{}</li>", escape_html(e)))
                .collect::<String>(),
        ));
        for pit in career_prof.pitfall_careers {
            career_pane.push_str(&format!(
                "<article><h2>避坑：{}</h2><p>{}</p><p><b>重构：</b>{}</p></article>",
                escape_html(pit.title),
                escape_html(pit.why_draining),
                escape_html(pit.crafting_fix)
            ));
        }
        career_pane.push_str(&format!(
            "</div><a class=\"native-primary\" href=\"/careers?kind={}\">进入 84+ 细分职业库 →</a>",
            result.kind
        ));
    } else {
        career_pane.push_str("</div>");
        let next_url = report_id
            .map(|id| format!("/report/{id}?pane=6"))
            .unwrap_or_else(|| "/careers".to_string());
        career_pane.push_str(&native_pro_lock(
            FeatureGate::CareerExplorer,
            entitlement,
            &next_url,
        ));
    }

    // Pane 7: Famous
    let mut famous_pane = app_heading("代表人物", "代表人物解构", "仅作风格参考，不代表官方认证。");
    famous_pane.push_str("<div class=\"native-reading-list\">");
    for f in profile.famous_figures {
        famous_pane.push_str(&format!(
            "<article><h2>{} · {}</h2><p>{}</p></article>",
            escape_html(f.name),
            escape_html(f.domain),
            escape_html(f.analysis)
        ));
    }
    famous_pane.push_str("</div>");

    // Pane 8: Relationships
    let mut rel_pane = app_heading(
        "关系图谱",
        "16 型分层关系榜",
        "点击任意类型查看双向交流、配合与五场景相处。",
    );
    for g in ranked_compatibility_groups(&result.kind) {
        rel_pane.push_str(&format!(
            "<h2 class=\"native-subtitle\">{}</h2><div class=\"native-action-list\">",
            g.title
        ));
        for item in g.items {
            rel_pane.push_str(&format!(
                r#"<a href="/compatibility/{}/{}"><b>{} · {}（{} 分）</b><span>{}</span></a>"#,
                result.kind,
                item.partner_kind,
                item.partner_kind,
                escape_html(item.partner_name),
                item.overall_score,
                escape_html(&item.one_liner)
            ));
        }
        rel_pane.push_str("</div>");
    }

    // Pane 9: Growth & 6 Topics
    let mut growth_pane = app_heading(
        "成长指南",
        "六大专栏与 90 天成长计划",
        "按周解锁、记录真实完成凭证，联动本地观察日记。",
    );
    growth_pane.push_str(&format!(
        r#"<a class="native-primary" style="margin:0 0 12px" href="/journal?kind={}">进入 {} 90 天分阶段成长计划 →</a><div class="native-action-list">"#,
        result.kind, result.kind
    ));
    for d in TopicDomain::ALL {
        growth_pane.push_str(&format!(
            r#"<a href="/type/{}/{}"><b>{} {}</b><span>查看 6 节深度指南</span></a>"#,
            result.kind,
            d.slug(),
            d.icon(),
            d.label()
        ));
    }
    growth_pane.push_str("</div>");

    // Pane 10: Share Card
    let card_pane = if let Some(id) = report_id {
        if is_pro {
            format!(
                "{}<img src=\"/report/{id}/card.svg\" alt=\"{} 人格名片\" style=\"width:100%;border-radius:12px;border:1px solid var(--line)\"><a class=\"native-primary\" href=\"/report/{id}/card.svg?download=1\" download>下载 / 分享高清名片 SVG</a>",
                app_heading("名片海报", "高清人格名片海报", "1080×1920 自包含 SVG，内嵌原创动物化身。"),
                result.kind
            )
        } else {
            native_pro_lock(
                FeatureGate::ReportExportsAndCard,
                entitlement,
                &format!("/report/{id}?pane=10"),
            )
        }
    } else {
        app_heading(
            "名片海报",
            "名片预览",
            "保存报告后可一键生成 1080×1920 高清人格名片。",
        )
    };

    // Pane 11: Dimensions explanation
    let mut dimensions_pane = format!(
        "{}<p class=\"native-note\">点击结果页中的任意指标会直接定位到对应解释。百分比反映相对分布，不是能力高低评分。</p><div class=\"native-reading-list native-dimension-explanations\">",
        app_heading("四维释义", "四个维度分别是什么意思", "每一端都是偏好，不是优点与缺点。")
    );
    for dimension in result.dimensions {
        let (focus_id, title, left_copy, right_copy) =
            dimension_meta(dimension.left, dimension.right);
        dimensions_pane.push_str(&format!(
            "<article id=\"{focus_id}\"><h2>{title}</h2><strong>本次结果：{} {}% · 另一端 {}%</strong><p>{left_copy}</p><p>{right_copy}</p><small>接近 50% 通常表示两端较均衡、场景弹性高；明显偏向一端表示偏好更稳定。</small></article>",
            dimension.winner,
            dimension.percent,
            100_u8.saturating_sub(dimension.percent),
        ));
    }
    dimensions_pane.push_str("</div>");

    let report_tools = r#"<div class="native-report-tools"><button type="button" data-native-back aria-label="返回上一个报告页面">‹</button><span><b>完整深度报告</b><small>可返回，也可左右切换全部深度栏目</small></span><a href="/history">记录</a></div>"#.to_string();
    render_page(
        &format!("{} 完整报告", result.kind),
        "types",
        Some(report_tools),
        vec![
            AppPane::new("结果", overview),
            AppPane::new("子维", facets_pane),
            AppPane::new("八维", cognitive_pane),
            AppPane::new("脱困", loop_grip_pane),
            AppPane::new("优势", strengths_pane),
            AppPane::new("盲区", blindspots_pane),
            AppPane::new("职业", career_pane),
            AppPane::new("人物", famous_pane),
            AppPane::new("关系", rel_pane),
            AppPane::new("成长", growth_pane),
            AppPane::new("名片", card_pane),
            AppPane::new("维度", dimensions_pane),
        ],
    )
}

// ==================== Assessment Flow (Preserves All Native Test Contracts) ====================
pub fn render_test_page(question_count: usize, snapshot: Option<&AccountSnapshot>) -> String {
    let question_count = normalize_question_count(Some(question_count));
    let questions = staged_questions_for_count(question_count);
    render_test_session(question_count, questions, snapshot, false)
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
    let stage_kicker = if continuous {
        "持续题库"
    } else {
        "阶段 1"
    };
    let stage_name = if continuous {
        "持续探索"
    } else {
        "核心偏好"
    };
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
        r#"<!doctype html><html lang="zh-CN" class="app-native"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover"><title>MBTI 测评</title><link rel="stylesheet" href="/assets/app-native.css"></head><body class="native-assessment">
<header class="assessment-top"><a href="/" aria-label="退出测评">←</a><div><small id="assessment-stage-kicker">{stage_kicker}</small><b id="assessment-stage-name">{stage_name}</b></div><button id="assessment-counter-btn" class="assessment-counter-btn" type="button" aria-label="打开题号速览"><span><i id="assessment-current">1</i> / {} ▾</span><small id="assessment-percent">0%</small></button></header>
<div class="assessment-progress"><span id="assessment-progress-bar"></span></div><div class="native-assessment-memory" id="native-assessment-memory" hidden></div>
<form id="native-test" class="assessment-form" method="post" action="{form_action}" data-count="{question_count}">{hidden_mode}"#,
        questions.len(),
    );
    for (index, staged) in questions.iter().enumerate() {
        let question = &staged.question;
        html.push_str(&format!(
            r#"<fieldset class="native-question{}" data-index="{index}" data-stage="{}" data-stage-name="{}" data-stage-summary="{}"{}>
<legend><small>问题 {:02}</small><em>{}</em><b>{}</b></legend>
<div class="native-poles"><article><span>A</span><p>{}</p></article><i>更像哪一边？</i><article><span>B</span><p>{}</p></article></div>
<div class="native-scale" role="radiogroup">{}</div><div class="native-scale-caption"><span>完全像 A</span><span>两边相近</span><span>完全像 B</span></div>
</fieldset>"#,
            if index == 0 { " active" } else { "" },
            staged.stage.slug(),
            staged.stage.name(),
            staged.stage.summary(),
            if index == 0 { "" } else { " hidden" },
            index + 1,
            escape_html(&question.scene),
            escape_html(&question.prompt),
            escape_html(&question.left_label),
            escape_html(&question.right_label),
            render_scale(question)
        ));
    }
    html.push_str(&r#"<div class="assessment-bottom"><div class="native-scale-active-label"><span id="assessment-selected-label">请选择偏向程度</span><label class="assessment-auto-toggle"><input id="assessment-auto-next" type="checkbox" checked> 自动下一题</label></div><footer class="assessment-actions"><button id="assessment-previous" type="button">上一题</button><p id="assessment-status">选择最接近长期自然状态的答案</p><button id="assessment-next" class="primary" type="button">下一题</button><button id="assessment-submit" class="primary" type="submit" hidden>生成报告</button></footer></div></form>
<div id="qmap-sheet" class="qmap-sheet" data-dismiss-on-back="1" hidden><div class="qmap-card"><div class="qmap-head"><b>题号速览</b><div style="display:flex;gap:6px"><button id="qmap-first-missing" type="button">跳至首道未答</button><button id="qmap-close" type="button">关闭</button></div></div><div id="qmap-grid" class="qmap-grid"></div></div></div>
<script>
(() => {
  const form = document.getElementById('native-test');
  const questions = [...document.querySelectorAll('.native-question')];
  const previous = document.getElementById('assessment-previous');
  const next = document.getElementById('assessment-next');
  const submit = document.getElementById('assessment-submit');
  const counterBtn = document.getElementById('assessment-counter-btn');
  const currentLabel = document.getElementById('assessment-current');
  const percentLabel = document.getElementById('assessment-percent');
  const progress = document.getElementById('assessment-progress-bar');
  const stageName = document.getElementById('assessment-stage-name');
  const stageKicker = document.getElementById('assessment-stage-kicker');
  const status = document.getElementById('assessment-status');
  const selectedLabel = document.getElementById('assessment-selected-label');
  const autoNextCheckbox = document.getElementById('assessment-auto-next');
  const qmapSheet = document.getElementById('qmap-sheet');
  const qmapGrid = document.getElementById('qmap-grid');
  const qmapClose = document.getElementById('qmap-close');
  const qmapFirstMissing = document.getElementById('qmap-first-missing');
  const memoryNote = document.getElementById('native-assessment-memory');
  const continuous = __CONTINUOUS__;
  const profile = __PROFILE__;
  const serverDraft = __DRAFT__;
  const requestUrl = new URL(location.href);
  const freshStart = requestUrl.searchParams.get('restart') === '1';
  if (freshStart) {
    requestUrl.searchParams.delete('restart');
    history.replaceState(null, '', requestUrl.pathname + requestUrl.search + requestUrl.hash);
  }
  const savedAuto = localStorage.getItem('mbti-auto-advance');
  if (autoNextCheckbox) {
    if (savedAuto !== null) autoNextCheckbox.checked = savedAuto !== '0';
    autoNextCheckbox.addEventListener('change', () => {
      localStorage.setItem('mbti-auto-advance', autoNextCheckbox.checked ? '1' : '0');
    });
  }
  const saved = freshStart ? {} : serverDraft;
  const inheritedAnswers = freshStart || continuous ? {} : (profile.answers || {});
  const restoredAnswers = {...inheritedAnswers, ...(saved.answers || {})};
  Object.entries(restoredAnswers).forEach(([name, value]) => {
    const input = form.querySelector(`input[name="${name}"][value="${value}"]`);
    if (input) input.checked = true;
  });
  const answeredQuestions = new Set(Object.keys(saved.answers || {}).map(name => {
    const input = form.querySelector(`input[name="${name}"]`);
    return input?.closest('.native-question')?.dataset.index;
  }).filter(index => index !== undefined));
  Object.keys(inheritedAnswers).forEach(name => {
    const input = form.querySelector(`input[name="${name}"]`);
    const index = input?.closest('.native-question')?.dataset.index;
    if (index !== undefined) answeredQuestions.add(index);
  });
  const reusedCount = questions.filter(question => question.querySelector('input:checked')).length;
  const upgradeMode = !continuous && requestUrl.searchParams.get('upgrade') === '1' && reusedCount > 0;
  const firstMissing = questions.findIndex(question => !question.querySelector('input:checked'));
  let current = upgradeMode && firstMissing >= 0 ? firstMissing : Math.max(0, Math.min(Number(saved.step) || 0, questions.length - 1));
  if (upgradeMode && reusedCount < questions.length) {
    memoryNote.hidden = false;
    memoryNote.textContent = `已复用 ${reusedCount} 题 · 本次补充 ${questions.length - reusedCount} 题`;
  }
  if (continuous) {
    memoryNote.hidden = false;
    memoryNote.textContent = '持续探索 · 完成本轮后立即更新人格画像';
    submit.textContent = '更新画像';
  }
  const answers = () => Object.fromEntries([...form.querySelectorAll('input:checked')].map(input => [input.name, input.value]));
  const selected = () => questions[current].querySelector('input:checked');
  let persistTimer = 0;
  const persist = () => {
    clearTimeout(persistTimer);
    persistTimer = window.setTimeout(() => {
      const payload = new URLSearchParams({question_count:form.dataset.count,step:String(current)});
      if (continuous) payload.set('continuous', '1');
      Object.entries(answers()).forEach(([name,value]) => payload.set(name,value));
      fetch('/api/draft',{method:'POST',headers:{'Content-Type':'application/x-www-form-urlencoded'},body:payload.toString(),keepalive:true}).catch(()=>{});
    }, 120);
  };
  const syncMap = () => {
    if (!qmapGrid) return;
    if (!qmapGrid.children.length) {
      questions.forEach((_, idx) => {
        const dot = document.createElement('button');
        dot.type = 'button';
        dot.className = 'qmap-dot';
        dot.textContent = String(idx + 1);
        dot.addEventListener('click', () => {
          qmapSheet.hidden = true;
          show(idx, idx < current ? -1 : 1);
        });
        qmapGrid.appendChild(dot);
      });
    }
    [...qmapGrid.children].forEach((dot, idx) => {
      dot.classList.toggle('done', Boolean(questions[idx].querySelector('input:checked')));
      dot.classList.toggle('current', idx === current);
    });
  };
  const show = (index, direction = 0) => {
    current = Math.max(0, Math.min(index, questions.length - 1));
    questions.forEach((question, questionIndex) => {
      const active = questionIndex === current;
      question.hidden = !active;
      question.classList.toggle('active', active);
      question.classList.toggle('forward', active && direction > 0);
      question.classList.toggle('back', active && direction < 0);
    });
    const question = questions[current];
    currentLabel.textContent = current + 1;
    const answeredCount = questions.filter(item => item.querySelector('input:checked')).length;
    const completedPercent = Math.round(answeredCount / questions.length * 100);
    progress.style.width = `${completedPercent}%`;
    percentLabel.textContent = `${completedPercent}%`;
    stageName.textContent = question.dataset.stageName;
    const stageNumber = [...new Set(questions.map(item => item.dataset.stage))].indexOf(question.dataset.stage) + 1;
    stageKicker.textContent = continuous ? '持续题库' : `阶段 ${stageNumber}`;
    const chosen = selected();
    const chosenLabel = chosen?.closest('label')?.getAttribute('aria-label');
    if (selectedLabel) {
      selectedLabel.textContent = chosenLabel ? `已选：${chosenLabel}` : '尚未作答，点击下方圆点选择';
    }
    previous.disabled = current === 0;
    next.hidden = current === questions.length - 1;
    submit.hidden = current !== questions.length - 1;
    next.disabled = !chosen;
    submit.disabled = !chosen;
    status.textContent = chosen ? `已答 ${answeredCount}/${questions.length} 题，已自动保存` : `第 ${current + 1} 题 · 请选择答案`;
    syncMap();
    persist();
  };
  form.addEventListener('change', event => {
    const question = event.target.closest('.native-question');
    if (!question) return;
    const answeredIndex = question.dataset.index;
    const wasAnswered = answeredQuestions.has(answeredIndex);
    answeredQuestions.add(answeredIndex);
    const selectedIndex = current;
    show(current);
    const autoOn = !autoNextCheckbox || autoNextCheckbox.checked;
    if (autoOn && !wasAnswered && selectedIndex < questions.length - 1) {
      status.textContent = '已记录，正在进入下一题';
      window.setTimeout(() => {
        if (current === selectedIndex) show(selectedIndex + 1, 1);
      }, 260);
    }
  });
  counterBtn?.addEventListener('click', () => { syncMap(); qmapSheet.hidden = false; });
  qmapClose?.addEventListener('click', () => { qmapSheet.hidden = true; });
  qmapSheet?.addEventListener('click', e => { if (e.target === qmapSheet) qmapSheet.hidden = true; });
  qmapFirstMissing?.addEventListener('click', () => {
    const miss = questions.findIndex(q => !q.querySelector('input:checked'));
    qmapSheet.hidden = true;
    show(miss >= 0 ? miss : questions.length - 1, 1);
  });
  let sx = 0, sy = 0, st = 0, spid = null;
  form.addEventListener('pointerdown', e => {
    if (e.button !== 0 || e.target.closest('.native-scale, button, a, input, label')) { spid = null; return; }
    spid = e.pointerId; sx = e.clientX; sy = e.clientY; st = Date.now();
  });
  form.addEventListener('pointercancel', () => { spid = null; });
  form.addEventListener('pointerup', e => {
    if (e.pointerId !== spid) return;
    spid = null;
    const dx = e.clientX - sx, dy = e.clientY - sy;
    if (Math.abs(dx) > 60 && Math.abs(dx) > Math.abs(dy) * 1.65 && (Date.now() - st) < 700) {
      if (dx > 0 && current > 0) show(current - 1, -1);
      else if (dx < 0 && selected() && current < questions.length - 1) show(current + 1, 1);
    }
  });
  window.__mbtiHandleBack = () => {
    if (qmapSheet && !qmapSheet.hidden) { qmapSheet.hidden = true; return true; }
    if (current > 0) { show(current - 1, -1); return true; }
    return false;
  };
  previous.addEventListener('click', () => show(current - 1, -1));
  next.addEventListener('click', () => { if (selected()) show(current + 1, 1); });
  form.addEventListener('submit', event => {
    const firstMissing = questions.findIndex(question => !question.querySelector('input:checked'));
    if (firstMissing >= 0) {
      event.preventDefault();
      show(firstMissing, firstMissing < current ? -1 : 1);
      status.textContent = `还有 ${questions.length - Object.keys(answers()).length} 题未作答`;
      return;
    }
    persist();
    submit.disabled = true;
    submit.textContent = continuous ? '正在更新画像…' : '正在生成报告…';
    status.textContent = continuous ? '答案已保存，正在更新人格画像' : '答案已保存，正在生成报告';
  });
  show(current);
})();
</script></body></html>"#
        .replace("__CONTINUOUS__", if continuous { "true" } else { "false" })
        .replace("__PROFILE__", &snapshot_profile_json(snapshot))
        .replace("__DRAFT__", &snapshot_draft_json(snapshot, question_count)));
    html
}
