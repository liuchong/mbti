use super::*;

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
<header class="native-topbar"><a href="/" class="native-brand"><img src="/assets/mbti-icon.svg" alt=""><span><b>MBTI</b><small>人格探索</small></span></a><a href="/accounts" class="native-account-entry" aria-label="切换用户档案">◎</a></header>"#,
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
  const paneTrail = [];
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
  let startX = 0;
  document.querySelector('.native-deck')?.addEventListener('pointerdown', event => startX = event.clientX);
  document.querySelector('.native-deck')?.addEventListener('pointerup', event => {
    const distance = event.clientX - startX;
    if (Math.abs(distance) > 64) navigatePane(current + (distance < 0 ? 1 : -1), distance < 0 ? 1 : -1);
  });
  document.addEventListener('click', event => {
    const link = event.target.closest('a[href]');
    if (!link || link.target || link.hasAttribute('download')) return;
    const target = new URL(link.href, location.href);
    if (target.origin !== location.origin || target.href === location.href) return;
    event.preventDefault();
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
    setTimeout(() => location.assign(target.href), 150);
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
                r#"<button type="button" data-native-page="{}">{}</button>"#,
                index,
                escape_html(&pane.label)
            ));
        }
        html.push_str("</nav>");
    }
    html.push_str(r#"<div class="native-deck">"#);
    for (index, pane) in panes.iter().enumerate() {
        html.push_str(&format!(
            r#"<section class="native-window" data-native-pane="{}"{}>{}</section>"#,
            index,
            if index == 0 { "" } else { " hidden" },
            pane.body
        ));
    }
    html.push_str("</div></main>");
    html.push_str(&app_tabs(active));
    html.push_str(app_end());
    html
}

fn app_list(items: &[&str]) -> String {
    let mut html = "<ul class=\"native-list\">".to_string();
    for item in items {
        html.push_str(&format!("<li>{}</li>", escape_html(item)));
    }
    html.push_str("</ul>");
    html
}

fn app_text_list<I, S>(items: I) -> String
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut html = "<ul class=\"native-list\">".to_string();
    for item in items {
        html.push_str(&format!("<li>{}</li>", escape_html(item.as_ref())));
    }
    html.push_str("</ul>");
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

fn avatar_meta(kind: &str) -> (&'static str, &'static str) {
    match kind {
        "INTJ" => (
            "战略鹰",
            "高空观察、校准方向，以蓝图与罗盘表达长期系统思考。",
        ),
        "INTP" => (
            "夜航猫头鹰",
            "安静观察并追问原理，用模型、笔记与实验拆解复杂问题。",
        ),
        "ENTJ" => (
            "统帅狮",
            "明确目标、配置资源，以稳定姿态推动团队向结果前进。",
        ),
        "ENTP" => ("灵巧狐", "快速重组想法，把辩论、原型与意外联结变成新路径。"),
        "INFJ" => ("提灯月蛾", "在安静洞察中照亮方向，以温和边界守护长期意义。"),
        "INFP" => (
            "花枝鹿",
            "保存真实价值与想象空间，用创作表达柔韧而坚定的内心。",
        ),
        "ENFJ" => (
            "导师狼",
            "敏锐感受群体需要，以有组织的鼓励帮助他人共同成长。",
        ),
        "ENFP" => (
            "灵感寻回犬",
            "捕捉新鲜可能并热情连接人，让好奇心带动真实行动。",
        ),
        "ISTJ" => (
            "钟表河狸",
            "木质与黄铜构成的可靠工匠，以规则、证据和复核守住质量。",
        ),
        "ISFJ" => ("守护象", "记住细节、提供具体照料，在稳定陪伴中建立安全感。"),
        "ESTJ" => (
            "执行犀牛",
            "把标准变成清单与责任，以直接可靠的节奏完成组织目标。",
        ),
        "ESFJ" => (
            "暖流鲸",
            "感知群体需要并照顾每位成员，让善意通过周到安排真正落地。",
        ),
        "ISTP" => ("雪豹技师", "冷静读取现场反馈，用精确工具快速解决真实问题。"),
        "ISFP" => (
            "三花猫匠",
            "尊重当下感受与个人审美，以细腻手艺表达真实自我。",
        ),
        "ESTP" => (
            "捷行猎豹",
            "即时判断机会与风险，在行动中校准并赢得真实反馈。",
        ),
        "ESFP" => ("舞台孔雀", "用表现力、温度和感官活力邀请每个人进入此刻。"),
        _ => (
            "人格化身",
            "以动作、装束、装备与表情呈现这一类型的认知节奏。",
        ),
    }
}

fn avatar_url(kind: &str) -> String {
    format!(
        "/assets/personality-avatars/{}.webp",
        kind.to_ascii_lowercase()
    )
}

fn avatar_image(kind: &str, class_name: &str) -> String {
    let (name, _) = avatar_meta(kind);
    format!(
        r#"<img class="{}" src="{}" alt="{} · {}" loading="lazy" decoding="async">"#,
        class_name,
        avatar_url(kind),
        escape_html(kind),
        escape_html(name),
    )
}

fn snapshot_profile_json(snapshot: Option<&AccountSnapshot>) -> String {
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
        .map(|(key, value)| format!("{}:{}", escape_javascript_string(key), value))
        .collect::<Vec<_>>()
        .join(",");
    let history = snapshot
        .assessments
        .iter()
        .map(|item| {
            format!(
                "{{reportPath:{},kind:{},name:{},confidence:{},completedCount:{},completedAt:{}}}",
                escape_javascript_string(&format!("/report/{}", item.report_id)),
                escape_javascript_string(&item.kind),
                escape_javascript_string(profile_for(&item.kind).name),
                item.confidence,
                item.question_count,
                item.completed_at.saturating_mul(1000),
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{version:2,accountId:{},accountName:{},kind:{},name:{},confidence:{},completedCount:{},draftCount:{},draftStep:{},draftAnsweredCount:{},answers:{{{}}},reportPath:{},history:[{}]}}",
        escape_javascript_string(&snapshot.active.id),
        escape_javascript_string(&snapshot.active.display_name),
        escape_javascript_string(&best.kind),
        escape_javascript_string(profile_for(&best.kind).name),
        best.confidence,
        best.question_count,
        draft_count,
        draft_step,
        draft_answered_count,
        answers,
        escape_javascript_string(&format!("/report/{}", best.report_id)),
        history,
    )
}

fn snapshot_draft_json(snapshot: Option<&AccountSnapshot>, question_count: usize) -> String {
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
        .map(|(key, value)| format!("{}:{}", escape_javascript_string(key), value))
        .collect::<Vec<_>>()
        .join(",");
    format!("{{step:{},answers:{{{}}}}}", draft.step, answers)
}

pub(super) fn render_home_page(snapshot: Option<&AccountSnapshot>) -> String {
    let options = [
        (40, "核心探索", "约 6 分钟", "四维核心偏好"),
        (80, "稳定复核", "约 12 分钟", "增加跨场景验证"),
        (120, "深度辨析", "约 18 分钟", "增加边界辨析"),
        (200, "完整校准", "约 30 分钟", "压力与反向校验"),
    ];
    let continuous_card = snapshot
        .and_then(|value| value.best.as_ref())
        .filter(|best| best.question_count >= CONTINUOUS_BASE_COUNT)
        .map(|_| r#"<a id="native-continuous-card" class="native-continuous-card" href="/test?continuous=1" hidden><small>CONTINUOUS DISCOVERY</small><strong>∞</strong><div><b>持续探索</b><span>每完成一组新情境，立即更新人格画像。</span><em><strong id="native-continuous-count"></strong> 道已完成 · 题库持续更新中</em></div><i>继续 →</i></a>"#)
        .unwrap_or_default();
    let mut body = r#"<div id="native-guest-home" class="native-home-state"><div class="native-home-hero"><small>今日探索</small><h1>更了解自己，<br>也更从容地理解他人。</h1><p>四层递进测评 · 7 点量表 · 完整报告</p></div><div class="native-home-title"><b>选择测评深度</b><a href="/history">测评记录 →</a></div><div class="native-depth-list">"#.to_string();
    for (count, name, duration, summary) in options {
        body.push_str(&format!(
            r#"<a href="/test?questions={}" aria-label="{} {}"><strong>{}</strong><span><b>{}</b><small>{} · {}</small></span><i>→</i></a>"#,
            count, count, name, count, name, duration, summary
        ));
    }
    body.push_str(&r#"</div></div>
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
</div>
<script>(()=>{
const profile=__PROFILE__;
const valid=/^(INTJ|INTP|ENTJ|ENTP|INFJ|INFP|ENFJ|ENFP|ISTJ|ISFJ|ESTJ|ESFJ|ISTP|ISFP|ESTP|ESFP)$/.test(profile.kind||'');
if(!valid||!Number(profile.completedCount))return;
const completed=Number(profile.completedCount);document.getElementById('native-guest-home').hidden=true;
const member=document.getElementById('native-member-home');member.hidden=false;
document.getElementById('native-account-name').textContent=profile.accountName||'我的档案';
const avatar=document.getElementById('native-member-avatar');avatar.src=`/assets/personality-avatars/${profile.kind.toLowerCase()}.webp`;avatar.alt=`${profile.kind} 人格化身`;
document.getElementById('native-member-kind').textContent=profile.kind;document.getElementById('native-member-name').textContent=profile.name||'人格画像';const confidence=Number(profile.confidence);document.getElementById('native-member-confidence').textContent=`${Number.isFinite(confidence)?confidence:'--'}%`;document.getElementById('native-member-count').textContent=completed;
const reportPath=profile.reportPath||'/history';const overviewPath=reportPath.startsWith('/report/')?`${reportPath}?pane=0`:reportPath;
document.getElementById('native-member-report').href=overviewPath;document.getElementById('native-member-avatar-link').href=overviewPath;
const next=[40,80,120,200].find(count=>count>completed);
const draftCount=Number(profile.draftCount)||0;const hasDraft=draftCount>completed;
if(hasDraft)document.getElementById('native-member-path-title').textContent='继续未完成测评';
if(completed>=200){document.getElementById('native-member-path-title').textContent=completed>200?'持续探索进行中':'完整测评已完成';member.classList.add('complete');const card=document.getElementById('native-continuous-card');card.hidden=false;document.getElementById('native-continuous-count').textContent=completed;}
document.querySelectorAll('[data-member-depth]').forEach(link=>{const count=Number(link.dataset.memberDepth);const detail=link.querySelector('small');const action=link.querySelector('i');if(count<=completed){link.href=overviewPath;link.classList.add('done');detail.textContent=count===completed?'当前人格基线':'已被更深结果覆盖';action.textContent='✓';}else{const isDraft=count===draftCount;const answered=Math.max(completed,Math.min(Number(profile.draftAnsweredCount)||0,count));link.href=`/test?questions=${count}&upgrade=1`;detail.textContent=isDraft?`还需补充 ${count-answered} 道新题`:`只需补充 ${count-completed} 道新题`;action.textContent=isDraft?'继续 →':count===next?'升级 →':'→';if(isDraft||count===next)link.classList.add('next');}});
})()</script>"#.replace("__CONTINUOUS_CARD__", continuous_card).replace("__PROFILE__", &snapshot_profile_json(snapshot)));
    render_page("MBTI", "home", None, vec![AppPane::new("首页", body)])
}

pub(super) fn render_history_page(snapshot: Option<&AccountSnapshot>) -> String {
    let mut body = app_heading(
        "LOCAL REPORT HISTORY",
        "测评记录",
        "这里只显示当前设备记录的匿名报告。重新打开不会消耗次数，也可以继续查看所有专题和导出文件。",
    );
    body.push_str(&format!(r#"<a class="native-active-account" href="/accounts"><span>当前档案</span><b>{}</b><i>切换 ›</i></a><div class="native-history-list">"#,
        escape_html(snapshot.map(|value| value.active.display_name.as_str()).unwrap_or("我的档案"))));
    let assessments = snapshot
        .map(|value| value.assessments.as_slice())
        .unwrap_or_default();
    for item in assessments {
        let profile = profile_for(&item.kind);
        body.push_str(&format!(
            r#"<a href="/report/{}?pane=0"><span class="native-avatar-thumb">{}<b>{}</b></span><div><b>{} · {}</b><small>{} 题 · 倾向清晰度 {}%</small><time>本机 SQLite 保存 · 点击查看完整报告</time></div><i>→</i></a>"#,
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

pub(super) fn render_accounts_page(snapshot: &AccountSnapshot) -> String {
    let mut body = app_heading(
        "LOCAL IDENTITIES",
        "用户档案",
        "每个档案都有独立人格、历史与升级进度。数据保存在本机 SQLite，可在未来绑定云端账号。",
    );
    body.push_str("<div class=\"native-account-list\">");
    for account in &snapshot.accounts {
        let active = account.id == snapshot.active.id;
        body.push_str(&format!(
            r#"<article class="native-account-row{}"><div><span>{}</span><b>{}</b><small>{}</small></div>{}</article>"#,
            if active { " active" } else { "" },
            if active { "当前" } else { "本地" },
            escape_html(&account.display_name),
            if active { "正在使用此档案" } else { "人格与进度相互独立" },
            if active {
                format!(r#"<form method="post" action="/accounts/rename"><input type="hidden" name="account_id" value="{}"><input name="display_name" maxlength="24" value="{}" aria-label="档案名称"><button>保存名称</button></form>"#, escape_html(&account.id), escape_html(&account.display_name))
            } else {
                format!(r#"<form method="post" action="/accounts/switch"><input type="hidden" name="account_id" value="{}"><button>切换到此档案</button></form>"#, escape_html(&account.id))
            }
        ));
    }
    body.push_str(r#"</div><form class="native-create-account" method="post" action="/accounts/create"><label><b>新建本地档案</b><span>例如：工作状态、生活状态或家庭成员</span><input name="display_name" maxlength="24" required placeholder="输入档案名称"></label><button class="native-primary">创建并切换</button></form><div class="native-storage-note"><b>可接入式存储</b><p>当前提供者：Local SQLite。账号、测评和修订记录使用稳定 ID；服务端、WebDAV 与网盘同步可通过存储适配器接入。</p></div>"#);
    render_page("用户档案", "home", Some(r#"<div class="native-history-bar"><a href="/">‹ 首页</a><span>本地虚拟账号</span></div>"#.to_string()), vec![AppPane::new("档案", body)])
}

pub(super) fn render_types_page() -> String {
    let intro = format!(
        "{}<div class=\"native-avatar-preview\">{}{}{}{}<span><b>16</b> 个原创人格化身</span></div><a class=\"native-primary\" href=\"/test?questions=80&restart=1\">开始测评</a>",
        app_heading(
            "PERSONALITY ATLAS",
            "16 种理解世界的方式",
            "类型是观察镜头，不是人生判决。每种人格都有独立的职业、关系与成长专题。"
        ),
        avatar_image("INTP", ""),
        avatar_image("INFJ", ""),
        avatar_image("ISTJ", ""),
        avatar_image("ESFP", ""),
    );
    let mut catalog = app_heading(
        "TYPE LIBRARY",
        "选择一种人格",
        "列表内部可以滚动；进入后按专题切换屏幕。",
    );
    catalog.push_str("<div class=\"native-type-list\">");
    for kind in PERSONALITY_KINDS {
        let profile = profile_for(kind);
        let (avatar_name, _) = avatar_meta(kind);
        catalog.push_str(&format!(
            r#"<a href="/type/{}"><span class="native-avatar-thumb {}">{}<b>{}</b></span><div><b>{}</b><small>{} · {}</small></div><i>→</i></a>"#,
            kind,
            role_class(kind),
            avatar_image(kind, ""),
            kind,
            escape_html(profile.name),
            escape_html(avatar_name),
            escape_html(profile.role)
        ));
    }
    catalog.push_str("</div>");
    let explore = format!(
        "{}<div class=\"native-action-list\"><a href=\"/compatibility\"><b>关系配对</b><span>查看 256 种组合的沟通与冲突模式</span></a><a href=\"/services\"><b>个人成长</b><span>职业、学习、关系与行动计划</span></a><a href=\"/theory\"><b>理论说明</b><span>理解四个维度，特别是 N 与 P 的区别</span></a></div>",
        app_heading("EXPLORE", "继续探索", "从类型画像进入真实生活问题。")
    );
    render_page(
        "16 型人格",
        "types",
        None,
        vec![
            AppPane::new("图谱", intro),
            AppPane::new("16 型", catalog),
            AppPane::new("探索", explore),
        ],
    )
}

fn type_route_tabs(kind: &str, active: Option<&str>) -> String {
    let mut html = "<nav class=\"native-route-tabs\">".to_string();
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
            r#"<a class="{}" href="/type/{}{}">{}</a>"#,
            if selected { "active" } else { "" },
            kind,
            if topic.is_empty() {
                String::new()
            } else {
                format!("/{topic}")
            },
            label
        ));
    }
    html.push_str("</nav>");
    html
}

pub(super) fn render_type_page(kind: &str, topic: Option<&str>) -> String {
    let profile = profile_for(kind);
    let (avatar_name, avatar_description) = avatar_meta(kind);
    let card = format!(
        "{}<div class=\"native-type-hero {}\">{}<div><small>原创人格化身</small><strong>{}</strong><b>{}</b><span>{}</span><p>{}</p></div></div><blockquote>{}</blockquote>",
        app_heading(profile.role, kind, profile.summary),
        role_class(kind),
        avatar_image(kind, "native-avatar-large"),
        kind,
        escape_html(avatar_name),
        escape_html(profile.role),
        escape_html(avatar_description),
        escape_html(profile.tagline)
    );
    let mut panes = vec![AppPane::new("名片", card)];
    if let Some(topic) = topic {
        let (title, intro, sections) = topic_copy(kind, topic);
        panes.push(AppPane::new(
            "专题说明",
            app_heading(&topic.to_uppercase(), &title, &intro),
        ));
        for (section_title, body) in sections {
            panes.push(AppPane::new(
                section_title.clone(),
                format!(
                    "{}<div class=\"native-reading\"><p>{}</p></div>",
                    app_heading(
                        "PRACTICAL GUIDE",
                        &section_title,
                        "把偏好翻译成可以观察和调整的具体行为。"
                    ),
                    escape_html(&body)
                ),
            ));
        }
    } else {
        panes.push(AppPane::new(
            "优势",
            format!(
                "{}{}",
                app_heading("STRENGTHS", "自然优势", "更容易进入心流的行为模式。"),
                app_list(profile.strengths)
            ),
        ));
        panes.push(AppPane::new(
            "盲区",
            format!(
                "{}{}",
                app_heading("BLIND SPOTS", "常见盲区", "优势过度使用时可能出现的代价。"),
                app_list(profile.blindspots)
            ),
        ));
        let mut deep = app_heading("DEEP PROFILE", "组合如何共同作用", &type_deep_summary(kind));
        deep.push_str("<div class=\"native-reading-list\">");
        for (title, body) in combination_sections(kind) {
            deep.push_str(&format!(
                "<article><h2>{}</h2><p>{}</p></article>",
                escape_html(&title),
                escape_html(&body)
            ));
        }
        deep.push_str("</div>");
        panes.push(AppPane::new("深度", deep));
        let mut domains = app_heading(
            "LIFE DOMAINS",
            "进入生活专题",
            "每个专题是独立路线，不在一个长页面里堆叠。",
        );
        domains.push_str("<div class=\"native-action-list\">");
        for topic in ["career", "learning", "love", "life", "friendship", "growth"] {
            domains.push_str(&format!(
                "<a href=\"/type/{}/{}\"><b>{}</b><span>进入专题</span></a>",
                kind,
                topic,
                topic_label(topic)
            ));
        }
        domains.push_str("</div>");
        panes.push(AppPane::new("专题", domains));
    }
    let relations = format!(
        "{}<a class=\"native-primary\" href=\"/compatibility/{}/ENTJ\">选择另一种人格</a>",
        app_heading(
            "RELATIONSHIP MAP",
            "查看关系地图",
            "分别理解沟通、价值观、日常节奏、互补和冲突修复。"
        ),
        kind
    );
    panes.push(AppPane::new("关系", relations));
    render_page(
        &format!("{} {}", kind, profile.name),
        "types",
        Some(type_route_tabs(kind, topic)),
        panes,
    )
}

pub(super) fn render_compatibility_landing() -> String {
    let method = format!(
        "{}<div class=\"native-visual relation\"><b>256</b><span>种双向关系指南</span></div>",
        app_heading(
            "RELATIONSHIP ATLAS",
            "匹配不是判定合不合",
            "它应该解释哪里自然顺畅、哪些差异需要翻译，以及冲突后怎样重新靠近。"
        )
    );
    let mut builder = app_heading(
        "START",
        "选择两种人格",
        "生成五项可解释指标与不同关系场景。",
    );
    builder.push_str("<form id=\"native-pair-form\" class=\"native-pair-form\"><label>我的类型<select id=\"native-pair-left\">");
    for kind in PERSONALITY_KINDS {
        builder.push_str(&format!("<option>{kind}</option>"));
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
        "POPULAR PAIRS",
        "典型差异",
        "从常见组合快速理解关系分析的工作方式。",
    );
    featured.push_str("<div class=\"native-action-list\">");
    for (left, right, label) in [
        ("INTP", "ENTJ", "思考深度 × 推进力量"),
        ("INFJ", "ENFP", "洞察深度 × 灵感热度"),
        ("ISTJ", "ESFP", "稳定秩序 × 当下体验"),
        ("ISFJ", "ENTP", "具体照料 × 新奇探索"),
        ("INTJ", "ENFJ", "长期战略 × 人际影响"),
        ("ISFP", "ESTJ", "真实体验 × 清晰标准"),
    ] {
        featured.push_str(&format!(
            "<a href=\"/compatibility/{left}/{right}\"><b>{left} × {right}</b><span>{label}</span></a>"
        ));
    }
    featured.push_str("</div>");
    render_page(
        "关系配对",
        "compatibility",
        None,
        vec![
            AppPane::new("方法", method),
            AppPane::new("配对", builder),
            AppPane::new("组合", featured),
        ],
    )
}

fn score_rows(scores: CompatibilityScores) -> String {
    let mut html = "<div class=\"native-score-list\">".to_string();
    for (label, value, focus) in [
        ("沟通理解", scores.conversation, "pair-conversation"),
        ("价值观协同", scores.values, "pair-values"),
        ("日常节奏", scores.daily, "pair-daily"),
        ("能力互补", scores.complement, "pair-complement"),
        ("冲突修复", scores.repair, "pair-repair"),
    ] {
        html.push_str(&format!(
            "<button type=\"button\" data-native-open=\"2\" data-native-focus=\"{focus}\" aria-label=\"查看{label}解释\"><div><b>{label}</b><strong>{value} <small>解释 ›</small></strong></div><i><span style=\"width:{value}%\"></span></i></button>"
        ));
    }
    html.push_str("</div>");
    html
}

pub(super) fn render_compatibility_page(left: &str, right: &str) -> String {
    let left_profile = profile_for(left);
    let right_profile = profile_for(right);
    let scores = compatibility_scores(left, right);
    let overview = format!(
        "{}<div class=\"native-pair-hero\"><div>{}<b>{}</b><span>{}</span></div><strong>{}</strong><div>{}<b>{}</b><span>{}</span></div></div><p class=\"native-lead\">{}</p>",
        app_heading("RELATIONSHIP GUIDE", &format!("{left} × {right}"), &pair_headline(left, right)),
        avatar_image(left, "native-pair-avatar"),
        left,
        escape_html(left_profile.name),
        overall_score(scores),
        avatar_image(right, "native-pair-avatar"),
        right,
        escape_html(right_profile.name),
        escape_html(&pair_summary(left, right))
    );
    let metrics = format!(
        "{}{}",
        app_heading(
            "FIVE SIGNALS",
            "五项关系指标",
            "分数描述默认沟通成本与互补潜力，不是关系成功率。"
        ),
        score_rows(scores)
    );
    let notes = [
        ("pair-conversation", "沟通", conversation_note(left, right)),
        ("pair-values", "价值观", value_note(left, right)),
        ("pair-daily", "日常", daily_note(left, right)),
        ("pair-complement", "互补", complement_note(left, right)),
        ("pair-repair", "修复", repair_note(left, right)),
    ];
    let mut scenarios = app_heading(
        "CONTEXT",
        "关系如何落进日常",
        "同一组人格在爱情、朋友、工作和共同生活中会呈现不同侧面。",
    );
    scenarios.push_str("<div class=\"native-reading-list\">");
    for (focus, title, body) in notes {
        scenarios.push_str(&format!(
            "<article id=\"{}\"><h2>{}</h2><p>{}</p></article>",
            focus,
            title,
            escape_html(&body)
        ));
    }
    scenarios.push_str("</div>");
    let repair = format!(
        "{}<div class=\"native-reading-list\"><article><h2>{} 可以先做</h2><p>{}</p></article><article><h2>{} 可以先做</h2><p>{}</p></article></div>",
        app_heading("REPAIR SCRIPT", "一次可以直接使用的修复对话", "先确认彼此需要，再处理一件具体的事。"),
        left,
        escape_html(&pair_action(left, right)),
        right,
        escape_html(&pair_action(right, left))
    );
    render_page(
        &format!("{left} × {right}"),
        "compatibility",
        None,
        vec![
            AppPane::new("概览", overview),
            AppPane::new("指标", metrics),
            AppPane::new("场景", scenarios),
            AppPane::new("修复", repair),
        ],
    )
}

fn service_route_tabs(active: Option<&str>) -> String {
    let active = active.unwrap_or("");
    let mut html = "<nav class=\"native-route-tabs\">".to_string();
    for (topic, label) in [
        ("", "总览"),
        ("career", "职业"),
        ("learning", "学习"),
        ("relationships", "关系"),
        ("growth", "成长"),
    ] {
        html.push_str(&format!(
            "<a class=\"{}\" href=\"/services{}\">{}</a>",
            if active == topic { "active" } else { "" },
            if topic.is_empty() {
                String::new()
            } else {
                format!("/{topic}")
            },
            label
        ));
    }
    html.push_str("</nav>");
    html
}

fn native_service_cards(active: &str) -> Vec<(&'static str, &'static str)> {
    match active {
        "career" => vec![
            (
                "职业满足感地图",
                "把任务结构、环境偏好、能力证据和现实限制放在一起分析。",
            ),
            (
                "岗位拆解",
                "不按职位名称贴标签，而是拆解真实任务、协作方式与反馈周期。",
            ),
            (
                "优势证据",
                "把抽象优势转成可以在简历、面试和工作中验证的行为证据。",
            ),
            (
                "环境适配",
                "识别让你更稳定发挥的自主度、节奏、规则与人际密度。",
            ),
            (
                "决策矩阵",
                "同时比较兴趣、能力、价值观、机会成本和长期成长空间。",
            ),
            ("行动计划", "形成下一周、30 天和 90 天都能执行的职业实验。"),
        ],
        "learning" => vec![
            ("理解入口", "找到更适合你的事实、案例、图景或概念入口。"),
            ("注意力节奏", "用匹配能量结构的时段和任务长度减少无效坚持。"),
            ("反馈系统", "根据偏好安排即时反馈、阶段复盘和输出检验。"),
            ("知识组织", "建立能让信息被检索、关联和迁移的个人知识结构。"),
            (
                "考试策略",
                "在理解、记忆、速度和稳定性之间建立可训练的方案。",
            ),
            ("长期成长", "把学习目标转成持续可见的能力证据。"),
        ],
        "relationships" => vec![
            ("沟通翻译", "区分意图、表达方式和对方实际接收到的信息。"),
            ("亲密关系", "识别安全感、靠近方式、冲突需求和修复节奏。"),
            ("朋友关系", "理解社交热度之外的信任、陪伴和边界需求。"),
            ("团队协作", "把决策、反馈、节奏和责任分配说清楚。"),
            (
                "组合地图",
                "用五项维度理解不同人格组合，而不是简单给出合不合。",
            ),
            ("修复脚本", "提供冲突后可以直接使用的对话结构。"),
        ],
        "growth" => vec![
            ("模式识别", "识别自然偏好、过度使用和压力反应之间的区别。"),
            ("微习惯", "从阻力最小的行为开始，让改变可以连续发生。"),
            ("30 天实验", "选择一个真实场景，用数据和复盘验证成长假设。"),
            ("90 天路线", "把能力、关系和生活系统放进同一张行动地图。"),
            ("压力校准", "识别失衡信号，并准备恢复能量和判断力的方案。"),
            ("长期复盘", "避免把人格类型变成自我限制，持续修正个人模型。"),
        ],
        _ => vec![
            ("职业规划", "从类型偏好走向任务结构、能力证据和现实选择。"),
            ("学习策略", "匹配理解入口、注意力节奏、反馈和知识组织。"),
            ("关系咨询", "分析沟通、边界、冲突与修复，不做简单匹配判断。"),
            ("个人成长", "形成 30 天与 90 天可执行、可复盘的发展计划。"),
        ],
    }
}

pub(super) fn render_services_page(active: Option<&str>) -> String {
    let key = active.unwrap_or("");
    let title = service_title(if key.is_empty() { "overview" } else { key });
    let (observe, action, evidence, related_href, related_label) = match key {
        "career" => (
            "记录最近三次高投入与三次高消耗任务，区分任务内容、协作密度、反馈周期和自主度。",
            "选择一个真实岗位，把职位名称拆成每周实际任务，再做一次低成本访谈或试做。",
            "用作品、反馈、完成质量和能量变化验证判断，不只依赖“适合/不适合”的感觉。",
            "/types",
            "按人格查看职业专题",
        ),
        "learning" => (
            "记录理解最快的材料形式、可持续专注时长，以及最容易中断的触发点。",
            "为当前学习目标设计一次输入—输出—反馈闭环，并把任务切成一周内可完成的实验。",
            "比较复述准确度、迁移应用、完成速度和一周后的保留率，持续调整方法。",
            "/types",
            "按人格查看学习专题",
        ),
        "relationships" => (
            "把一次分歧拆成事实、解释、感受、需要和请求，先看信息在哪一步发生偏差。",
            "只选择一个可讨论的问题，用对方能接住的表达方式提出具体、可回应的请求。",
            "观察理解是否更准确、边界是否更清楚、冲突后是否更容易重新合作。",
            "/compatibility",
            "进入人格关系配对",
        ),
        "growth" => (
            "识别自然偏好、优势过度使用和压力反应，找到最常重复的一种行为模式。",
            "把目标缩成一个可在七天内重复的微行为，并提前设计触发条件与失败后的恢复动作。",
            "用实际次数、阻力、结果和主观能量复盘，而不是只判断自己有没有意志力。",
            "/history",
            "从已有报告开始复盘",
        ),
        _ => (
            "先选一个真实困扰，区分人格偏好、已形成的能力、当前环境和现实约束。",
            "从职业、学习、关系或成长中只选一条路线，完成一个低成本、可逆的小实验。",
            "保留行为记录和外部反馈，让结论随证据更新，而不是被四个字母固定。",
            "/test?questions=40",
            "建立首次人格基线",
        ),
    };
    let overview = format!(
        "{}<div class=\"native-visual\"><b>4</b><span>条个人发展路线</span></div>",
        app_heading(
            "PERSONAL DEVELOPMENT",
            title,
            "把类型洞察与能力、经历、价值观和现实限制一起考虑。"
        )
    );
    let mut panes = vec![AppPane::new("方法", overview)];
    for (card_title, body) in native_service_cards(key) {
        panes.push(AppPane::new(
            card_title,
            format!(
                "{}<div class=\"native-reading-list native-consulting-guide\"><article><h2>这项分析解决什么</h2><p>{}</p></article><article><h2>先观察</h2><p>{}</p></article><article><h2>下一步行动</h2><p>{}</p></article><article><h2>怎样验证有效</h2><p>{}</p></article></div><a class=\"native-primary\" href=\"{}\">{}</a>",
                app_heading("CONSULTING MODULE", card_title, "一个屏幕只处理一个具体问题。"),
                escape_html(body),
                escape_html(observe),
                escape_html(action),
                escape_html(evidence),
                related_href,
                related_label,
            ),
        ));
    }
    render_page(
        "个人发展",
        "services",
        Some(service_route_tabs(active)),
        panes,
    )
}

pub(super) fn render_theory_page() -> String {
    let mut panes = vec![AppPane::new(
        "说明",
        format!(
            "{}<div class=\"native-reading\"><p>结果更适合用于提出自我观察假设，不适合用于招聘筛选、心理诊断或判断谁更优秀。</p></div>",
            app_heading("HOW TO READ YOUR TYPE", "四个字母描述偏好", "它们不代表能力高低，也不决定人生上限。")
        ),
    )];
    for (label, title, body) in [
        (
            "E / I",
            "外向与内向",
            "关注能量和注意力更自然地流向哪里。外向不等于健谈，内向不等于害羞。",
        ),
        (
            "S / N",
            "实感与直觉",
            "关注信息入口。S 更信任事实、经验与细节；N 更关注模式、意义与可能性。",
        ),
        (
            "T / F",
            "思考与情感",
            "关注决定时优先保护什么。T 先看逻辑一致，F 先看价值、关系与人的处境。",
        ),
        (
            "J / P",
            "判断与知觉",
            "关注如何组织外部生活。J 倾向计划和收束，P 倾向探索和保留选择。",
        ),
    ] {
        panes.push(AppPane::new(
            label,
            format!(
                "{}<div class=\"native-reading\"><p>{}</p></div>",
                app_heading("DIMENSION", title, "这是偏好维度，不是优劣排序。"),
                body
            ),
        ));
    }
    panes.push(AppPane::new(
        "N 与 P",
        format!(
            "{}<div class=\"native-reading-list\"><article><h2>直觉 N 是信息镜头</h2><p>它回答“你首先注意什么”。N 容易看到模式、隐喻、未来走势和没被说出的联系。</p></article><article><h2>知觉 P 是行动节奏</h2><p>它回答“你如何面对外部安排”。P 更愿意探索、调整和保留重新选择的空间。</p></article><article><h2>一句话区分</h2><p>N 是看世界的镜头，P 是推进事情的节奏。一个人可以是 NJ，也可以是 SP。</p></article></div>",
            app_heading("MOST CONFUSED", "直觉 N 和知觉 P", "一个处理信息，一个组织外部行动。")
        ),
    ));
    render_page("理论说明", "", None, panes)
}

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
        _ => (
            "dimension-other",
            "偏好维度",
            "左侧表示这一维度的一种自然偏好。",
            "右侧表示同一维度的另一种自然偏好。",
        ),
    }
}

pub(super) fn render_report_page(
    answers: &HashMap<String, i32>,
    result: &ResultModel,
    report_id: Option<&str>,
) -> String {
    let (avatar_name, avatar_description) = avatar_meta(&result.kind);
    let mut overview = format!(
        "{}<div class=\"native-result-hero {}\">{}<div><small>{}</small><strong>{}</strong><b>{}</b><span>{}</span></div><button class=\"native-confidence\" type=\"button\" data-native-open=\"1\" aria-label=\"查看置信度和深度解释\"><b>{}%</b><small>解释</small></button></div><p class=\"native-avatar-story\">{}</p><p class=\"native-lead\">{}</p>",
        app_heading("YOUR PERSONALITY", "你的人格画像", "结果用于提出自我观察假设，不是心理诊断。"),
        role_class(&result.kind),
        avatar_image(&result.kind, "native-result-avatar"),
        escape_html(avatar_name),
        result.kind,
        escape_html(result.profile.name),
        escape_html(result.profile.role),
        result.confidence,
        escape_html(avatar_description),
        escape_html(result.profile.summary)
    );
    if report_id.is_some() {
        overview.push_str(
            r#"<div class="native-saved-note"><span>✓ 已保存到当前用户档案的 SQLite 数据库</span><a href="/history">查看测评记录 →</a></div>"#,
        );
    }
    overview.push_str("<div class=\"native-dimension-list\">");
    for dimension in result.dimensions {
        let (focus_id, title, _, _) = dimension_meta(dimension.left, dimension.right);
        overview.push_str(&format!(
            "<button class=\"native-metric-link\" type=\"button\" data-native-open=\"10\" data-native-focus=\"{}\" aria-label=\"查看{}解释\"><div><b>{}</b><strong>{} {}% <small>查看解释 ›</small></strong></div><i><span style=\"width:{}%\"></span></i></button>",
            focus_id,
            title,
            title,
            dimension.winner,
            dimension.percent,
            dimension.percent
        ));
    }
    overview.push_str("</div><div class=\"native-export-row\">");
    if let Some(id) = report_id {
        overview.push_str(&format!(
            "<a href=\"/report/{id}/export.pdf\">导出 PDF</a><a href=\"/report/{id}/export.docx\">导出 Word</a>"
        ));
    } else {
        let hidden = answers
            .iter()
            .map(|(key, value)| {
                format!(
                    "<input type=\"hidden\" name=\"{}\" value=\"{}\">",
                    escape_html(key),
                    value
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

    let mut deep = app_heading(
        "DEEP PROFILE",
        "组合型深度分析",
        &type_deep_summary(&result.kind),
    );
    deep.push_str("<div class=\"native-reading-list\">");
    for (title, body) in combination_sections(&result.kind) {
        deep.push_str(&format!(
            "<article><h2>{}</h2><p>{}</p></article>",
            escape_html(&title),
            escape_html(&body)
        ));
    }
    deep.push_str("</div>");

    let career = format!(
        "{}<h2 class=\"native-subtitle\">匹配任务方向</h2>{}<h2 class=\"native-subtitle\">具体职业示例</h2>{}",
        app_heading("CAREER", "职业规划", "职业满足感取决于任务结构、环境与能力证据，不只是职位名称。"),
        app_list(result.profile.careers),
        app_list(precise_careers_for(&result.kind))
    );
    let communication = format!(
        "{}<div class=\"native-reading-list\"><article><h2>沟通入口</h2><p>{}</p></article><article><h2>压力状态</h2><p>{}</p></article><article><h2>团队协作</h2><p>{}</p></article></div>",
        app_heading("COMMUNICATION", "沟通与压力", "把偏好翻译成对方可以理解的行为。"),
        escape_html(&communication_for(&result.kind)),
        escape_html(&stress_for(&result.kind)),
        escape_html(team_for(&result.kind))
    );
    let relationships = format!(
        "{}{}<a class=\"native-primary\" href=\"/compatibility/{}/ENTJ\">进入关系配对</a>",
        app_heading(
            "RELATIONSHIPS",
            "个人发展与人际关系",
            "理解安全感、边界、靠近方式和修复节奏。"
        ),
        app_list(result.profile.relationships),
        result.kind
    );
    let growth = format!(
        "{}{}",
        app_heading(
            "GROWTH",
            "成长路线",
            "成长不是变成相反类型，而是扩大可选择的行为范围。"
        ),
        app_list(result.profile.growth)
    );
    let functions = format!(
        "{}{}",
        app_heading(
            "COGNITIVE RHYTHM",
            "认知功能参考",
            "用于解释注意力和判断节奏，不把功能堆栈当成诊断。"
        ),
        app_text_list(functions_for(&result.kind))
    );
    let famous = format!(
        "{}{}<p class=\"native-note\">名人仅用于帮助理解公开形象风格，不代表本人认证或心理诊断。</p>",
        app_heading("EXAMPLES", "古今中外人物与作品角色", "示例不是证明，只是辅助理解。"),
        app_list(famous_examples_for(&result.kind))
    );
    let mut dimensions = format!(
        "{}<p class=\"native-note\">点击结果页中的任意指标会直接定位到对应解释。百分比表示本次答案在同一维度两端的相对分布，不是能力、准确率或优劣评分。</p><div class=\"native-reading-list native-dimension-explanations\">",
        app_heading("FOUR DIMENSIONS", "四个维度分别是什么意思", "每一端都是偏好，不是优点与缺点。")
    );
    for dimension in result.dimensions {
        let (focus_id, title, left_copy, right_copy) =
            dimension_meta(dimension.left, dimension.right);
        dimensions.push_str(&format!(
            "<article id=\"{}\"><h2>{}</h2><strong>本次结果：{} {}% · 另一端 {}%</strong><p>{}</p><p>{}</p><small>接近 50% 通常表示两端较均衡、场景影响较大；明显偏向一端表示该偏好在本次回答中更稳定。</small></article>",
            focus_id,
            title,
            dimension.winner,
            dimension.percent,
            100_u8.saturating_sub(dimension.percent),
            left_copy,
            right_copy,
        ));
    }
    dimensions.push_str("</div>");
    let report_tools = r#"<div class="native-report-tools"><button type="button" data-native-back aria-label="返回上一个报告页面">‹</button><span><b>完整报告</b><small>可以返回，也可以随时切换栏目</small></span><a href="/history">记录</a></div>"#.to_string();
    render_page(
        &format!("{} 完整报告", result.kind),
        "types",
        Some(report_tools),
        vec![
            AppPane::new("结果", overview),
            AppPane::new("深度", deep),
            AppPane::new(
                "优势",
                format!(
                    "{}{}",
                    app_heading("STRENGTHS", "优势模式", "容易自然发挥的行为模式。"),
                    app_list(result.profile.strengths)
                ),
            ),
            AppPane::new(
                "盲区",
                format!(
                    "{}{}",
                    app_heading("BLIND SPOTS", "常见盲区", "优势过度使用时可能出现的代价。"),
                    app_list(result.profile.blindspots)
                ),
            ),
            AppPane::new("功能", functions),
            AppPane::new("职业", career),
            AppPane::new("人物", famous),
            AppPane::new("关系", relationships),
            AppPane::new("成长", growth),
            AppPane::new("沟通", communication),
            AppPane::new("维度", dimensions),
        ],
    )
}

pub(super) fn render_test_page(
    question_count: usize,
    snapshot: Option<&AccountSnapshot>,
) -> String {
    let question_count = normalize_question_count(Some(question_count));
    let questions = staged_questions_for_count(question_count);
    render_test_session(question_count, questions, snapshot, false)
}

pub(super) fn render_continuous_test_page(snapshot: Option<&AccountSnapshot>) -> Option<String> {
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
<header class="assessment-top"><a href="/" aria-label="退出测评">←</a><div><small id="assessment-stage-kicker">{}</small><b id="assessment-stage-name">{}</b></div><strong><span><i id="assessment-current">1</i> / {}</span><small id="assessment-percent">0%</small></strong></header>
<div class="assessment-progress"><span id="assessment-progress-bar"></span></div><div class="native-assessment-memory" id="native-assessment-memory" hidden></div>
<form id="native-test" class="assessment-form" method="post" action="{}" data-count="{}">{}"#,
        stage_kicker,
        stage_name,
        questions.len(),
        form_action,
        question_count,
        hidden_mode,
    );
    for (index, staged) in questions.iter().enumerate() {
        let question = &staged.question;
        html.push_str(&format!(
            r#"<fieldset class="native-question{}" data-index="{}" data-stage="{}" data-stage-name="{}" data-stage-summary="{}"{}>
<legend><small>问题 {:02}</small><em>{}</em><b>{}</b></legend>
<div class="native-poles"><article><span>A</span><p>{}</p></article><i>更像哪一边？</i><article><span>B</span><p>{}</p></article></div>
<div class="native-scale" role="radiogroup">{}</div><div class="native-scale-caption"><span>完全像 A</span><span>两边相近</span><span>完全像 B</span></div>
</fieldset>"#,
            if index == 0 { " active" } else { "" },
            index,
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
    html.push_str(&r#"<footer class="assessment-actions"><button id="assessment-previous" type="button">上一题</button><p id="assessment-status">选择最接近长期自然状态的答案</p><button id="assessment-next" class="primary" type="button">下一题</button><button id="assessment-submit" class="primary" type="submit" hidden>生成报告</button></footer></form>
<script>
(() => {
  const form = document.getElementById('native-test');
  const questions = [...document.querySelectorAll('.native-question')];
  const previous = document.getElementById('assessment-previous');
  const next = document.getElementById('assessment-next');
  const submit = document.getElementById('assessment-submit');
  const currentLabel = document.getElementById('assessment-current');
  const percentLabel = document.getElementById('assessment-percent');
  const progress = document.getElementById('assessment-progress-bar');
  const stageName = document.getElementById('assessment-stage-name');
  const stageKicker = document.getElementById('assessment-stage-kicker');
  const status = document.getElementById('assessment-status');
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
  const selected = () => Boolean(questions[current].querySelector('input:checked'));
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
    stageKicker.textContent = `阶段 ${stageNumber}`;
    previous.disabled = current === 0;
    next.hidden = current === questions.length - 1;
    submit.hidden = current !== questions.length - 1;
    next.disabled = !selected();
    submit.disabled = !selected();
    status.textContent = selected() ? '已记录，可以继续' : '请选择答案';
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
    if (!wasAnswered && selectedIndex < questions.length - 1) {
      status.textContent = '已记录，正在进入下一题';
      window.setTimeout(() => {
        if (current === selectedIndex) show(selectedIndex + 1, 1);
      }, 180);
    }
  });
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

pub(super) const CSS: &str = r#"
:root {
  --ink: #1f2633;
  --muted: #687386;
  --teal: #2f8f83;
  --teal-dark: #1f6f66;
  --violet: #7a5cff;
  --line: #d9e2df;
  --surface: #fff;
  --canvas: #f5f7f5;
}
* { box-sizing: border-box; }
html, body { width: 100%; height: 100%; margin: 0; overflow: hidden; }
body {
  display: grid;
  grid-template-rows: 58px minmax(0, 1fr) 64px;
  color: var(--ink);
  background: var(--canvas);
  font-family: Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
  -webkit-tap-highlight-color: transparent;
}
a { color: inherit; text-decoration: none; }
button, select { font: inherit; }
.native-topbar {
  min-width: 0;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 7px 16px;
  border-bottom: 1px solid var(--line);
  background: rgba(250,252,250,.97);
}
.native-brand { display: flex; align-items: center; gap: 9px; }
.native-brand img { width: 35px; height: 35px; }
.native-brand span { display: grid; line-height: 1; }
.native-brand b { font-size: 16px; letter-spacing: -.02em; }
.native-brand small { margin-top: 4px; color: #7b8582; font-size: 9px; font-weight: 750; }
.native-info { width: 32px; height: 32px; display: grid; place-items: center; border: 1px solid #cfe0dc; border-radius: 8px; color: var(--teal-dark); background: #eaf3f0; font: 800 16px Georgia,serif; }
.native-main { min-width: 0; min-height: 0; display: flex; flex-direction: column; overflow: hidden; }
.native-route-tabs, .native-pager {
  min-width: 0;
  flex: 0 0 auto;
  display: flex;
  gap: 2px;
  padding: 5px 10px;
  overflow-x: auto;
  border-bottom: 1px solid var(--line);
  background: #f1f5f3;
  scrollbar-width: none;
}
.native-route-tabs::-webkit-scrollbar, .native-pager::-webkit-scrollbar, .native-window::-webkit-scrollbar { display: none; }
.native-route-tabs a { flex: 0 0 auto; padding: 7px 10px; border-radius: 7px; color: #78827f; font-size: 11px; font-weight: 800; }
.native-route-tabs a.active { color: var(--teal-dark); background: #dfeeea; }
.native-pager { min-height: 43px; gap: 20px; align-items: end; padding-block: 0; background: var(--surface); }
.native-pager button {
  position: relative;
  min-width: max-content;
  height: 42px;
  padding: 0 1px 10px;
  border: 0;
  color: #7d8784;
  background: transparent;
  font-size: 11px;
  font-weight: 850;
}
.native-pager button.active { color: var(--teal-dark); }
.native-pager button.active:after { content:""; position:absolute; right:0; bottom:0; left:0; height:3px; background:var(--teal); }
.native-deck { position: relative; min-width: 0; min-height: 0; flex: 1 1 auto; overflow: hidden; background: var(--surface); }
.native-window {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  padding: 18px 17px;
  overflow-x: hidden;
  overflow-y: auto;
  overscroll-behavior-y: contain;
  background: var(--surface);
  scrollbar-width: none;
}
.native-window[hidden] { display: none; }
.native-window.forward { animation: native-forward .21s cubic-bezier(.2,.75,.25,1) both; }
.native-window.back { animation: native-back .21s cubic-bezier(.2,.75,.25,1) both; }
@keyframes native-forward { from { opacity:0; transform:translateX(26px); } to { opacity:1; transform:none; } }
@keyframes native-back { from { opacity:0; transform:translateX(-26px); } to { opacity:1; transform:none; } }
.native-leaving-forward .native-main { opacity:0; transform:translateX(-20px); transition:.15s ease; }
.native-leaving-back .native-main { opacity:0; transform:translateX(20px); transition:.15s ease; }
.native-enter-forward .native-main { animation:native-route-enter-forward .2s cubic-bezier(.2,.75,.25,1) both; }
.native-enter-back .native-main { animation:native-route-enter-back .2s cubic-bezier(.2,.75,.25,1) both; }
@keyframes native-route-enter-forward { from { opacity:0; transform:translateX(20px); } to { opacity:1; transform:none; } }
@keyframes native-route-enter-back { from { opacity:0; transform:translateX(-20px); } to { opacity:1; transform:none; } }
.native-tabbar {
  min-width: 0;
  display: grid;
  grid-template-columns: repeat(4, minmax(0,1fr));
  border-top: 1px solid var(--line);
  background: #fff;
}
.native-tabbar a { position:relative; min-width:0; display:grid; grid-template-rows:28px auto; place-items:center; padding:7px 2px 5px; color:#7d8784; line-height:1; }
.native-tabbar i { font-size: 22px; font-style: normal; }
.native-tabbar span { font-size: 10px; font-weight: 800; }
.native-tabbar a.active { color: var(--teal-dark); }
.native-tabbar a.active:before { content:""; position:absolute; top:-1px; width:24px; height:3px; background:var(--teal); }
.native-window-head { margin: 0 0 17px; }
.native-window-head small { color: var(--teal-dark); font-size: 10px; font-weight: 900; letter-spacing: .1em; }
.native-window-head h1 { margin: 8px 0 8px; font-size: clamp(1.75rem, 7vw, 2.25rem); line-height: 1.07; letter-spacing: -.04em; }
.native-window-head p, .native-lead { margin:0; color:var(--muted); font-size: 13px; line-height: 1.6; }
.native-home-hero {
  flex: 0 0 152px;
  padding: 18px;
  border-left: 4px solid var(--teal);
  background: linear-gradient(110deg,#e8f4f1 0%,#f7f5ff 100%);
}
.native-home-hero small { color:var(--teal-dark); font-size:10px; font-weight:900; letter-spacing:.1em; }
.native-home-hero h1 { margin:9px 0 8px; font-size:1.75rem; line-height:1.06; letter-spacing:-.045em; }
.native-home-hero p { margin:0; color:#536663; font-size:11px; font-weight:750; }
.native-home-title { flex:0 0 49px; display:flex; align-items:end; justify-content:space-between; padding:9px 2px 8px; }
.native-home-title b { font-size:16px; }
.native-home-title span,.native-home-title a { color:var(--teal-dark); font-size:9px; font-weight:850; }
.native-window:has(.native-home-hero) { display:flex; flex-direction:column; padding:12px 14px 9px; overflow:hidden; }
.native-home-state,.native-member-home { min-height:0; height:100%; display:flex; flex-direction:column; }.native-home-state[hidden],.native-member-home[hidden] { display:none; }
.native-depth-list { min-height:0; flex:1 1 auto; display:grid; grid-template-rows:repeat(4,minmax(0,1fr)); border-top:1px solid var(--line); }
.native-depth-list a { min-height:0; display:grid; grid-template-columns:48px minmax(0,1fr) auto; gap:10px; align-items:center; padding:6px 4px; border-bottom:1px solid var(--line); }
.native-depth-list > a > strong { color:var(--teal-dark); font-size:1.55rem; }
.native-depth-list > a > span { display:grid; gap:3px; }
.native-depth-list b { font-size:13px; }
.native-depth-list small { color:var(--muted); font-size:9px; }
.native-depth-list i { min-width:max-content; color:var(--teal-dark); font-style:normal; font-weight:900; white-space:nowrap; }
.native-member-card { flex:0 0 174px; display:grid; grid-template-columns:128px minmax(0,1fr); grid-template-rows:minmax(0,1fr) 36px; gap:0 12px; overflow:hidden; background:#e8f4f1; }
.native-member-avatar-link { grid-row:1 / 3; width:128px; height:174px; display:block!important; padding:0!important; overflow:hidden; border:0!important; }
.native-member-avatar-link > img { width:100%; height:100%; object-fit:cover; object-position:center 35%; transition:transform .18s ease; }
.native-member-avatar-link:active > img { transform:scale(.98); }
.native-member-card > div { min-width:0; display:grid; align-content:center; gap:3px; padding:10px 10px 4px 0; }
.native-member-card small { color:var(--teal-dark); font-size:9px; font-weight:900; letter-spacing:.08em; }.native-member-card strong { font-size:1.8rem; line-height:1; }.native-member-card b { overflow:hidden; font-size:12px; text-overflow:ellipsis; white-space:nowrap; }.native-member-card span { color:var(--muted); font-size:9px; }.native-member-card span i { color:var(--teal-dark); font-style:normal; font-weight:900; }
.native-member-card > a:not(.native-member-avatar-link) { display:flex; align-items:center; align-self:stretch; padding-right:10px; border-top:1px solid #c8ddd8; color:var(--teal-dark); font-size:10px; font-weight:900; }
.native-account-entry { width:34px; height:34px; display:grid; place-items:center; border:1px solid #c9ddd8; border-radius:50%; color:var(--teal-dark); background:#e8f4f1; font-size:18px; font-weight:900; }
.native-active-account { flex:0 0 38px; display:grid; grid-template-columns:auto minmax(0,1fr) auto; gap:8px; align-items:center; padding:7px 10px; border-bottom:1px solid #c9ddd8; color:#315f59; background:#edf7f4; }
.native-active-account span,.native-active-account i { font-size:9px; font-style:normal; }.native-active-account b { overflow:hidden; font-size:11px; text-overflow:ellipsis; white-space:nowrap; }
.native-account-list { margin-top:14px; border-top:1px solid var(--line); }
.native-account-row { display:grid; grid-template-columns:minmax(0,1fr) auto; gap:10px; align-items:center; padding:13px 3px; border-bottom:1px solid var(--line); }
.native-account-row.active { margin-inline:-8px; padding-inline:11px; background:#edf7f4; box-shadow:inset 3px 0 var(--teal); }
.native-account-row > div { min-width:0; display:grid; gap:3px; }.native-account-row > div span { color:var(--teal-dark); font-size:8px; font-weight:900; letter-spacing:.08em; }.native-account-row > div b { overflow:hidden; font-size:14px; text-overflow:ellipsis; white-space:nowrap; }.native-account-row > div small { color:var(--muted); font-size:9px; }
.native-account-row form { display:flex; gap:5px; align-items:center; }.native-account-row input,.native-create-account input { width:112px; min-height:36px; padding:7px 9px; border:1px solid #cbd9d6; border-radius:7px; color:var(--ink); background:#fff; }.native-account-row button,.native-create-account button { min-height:36px; padding:7px 10px; border:1px solid #bfd5d0; border-radius:7px; color:var(--teal-dark); background:#fff; font-size:9px; font-weight:900; }
.native-create-account { display:grid; grid-template-columns:minmax(0,1fr) auto; gap:10px; align-items:end; margin-top:22px; padding:15px; background:#f2f0f8; }.native-create-account label { display:grid; gap:5px; }.native-create-account label b { font-size:13px; }.native-create-account label span { color:var(--muted); font-size:9px; }.native-create-account input { width:100%; }.native-create-account .native-primary { margin:0; color:#fff; background:var(--teal); }
.native-storage-note { margin-top:14px; padding:13px 15px; border-left:3px solid var(--violet); background:#f7f6fb; }.native-storage-note b { font-size:11px; }.native-storage-note p { margin:5px 0 0; color:var(--muted); font-size:9px; line-height:1.5; }
.native-member-depths a.done { opacity:.66; }.native-member-depths a.next { margin-inline:-4px; padding-inline:8px; background:#f1eefa; box-shadow:inset 3px 0 #7656a6; }
.native-continuous-card { min-height:0; flex:0 0 116px; display:grid; grid-template-columns:44px minmax(0,1fr) auto; grid-template-rows:auto minmax(0,1fr); gap:4px 10px; align-items:center; padding:11px 14px; border-left:4px solid var(--violet); background:linear-gradient(135deg,#edf7f4,#f2eef9); }
.native-continuous-card[hidden] { display:none; }.native-continuous-card > small { grid-column:1 / -1; align-self:end; color:#68509a; font-size:8px; font-weight:900; letter-spacing:.1em; }.native-continuous-card > strong { color:var(--teal-dark); font-size:2.35rem; line-height:1; }.native-continuous-card > div { min-width:0; display:grid; gap:2px; }.native-continuous-card b { font-size:15px; }.native-continuous-card span { overflow:hidden; color:var(--muted); font-size:9px; line-height:1.35; text-overflow:ellipsis; white-space:nowrap; }.native-continuous-card em { color:#68509a; font-size:8px; font-style:normal; font-weight:850; }.native-continuous-card em strong { font-size:13px; }.native-continuous-card > i { min-width:max-content; color:var(--teal-dark); font-size:10px; font-style:normal; font-weight:900; white-space:nowrap; }
.native-visual { min-height:190px; display:grid; place-content:center; margin-top:18px; border-left:5px solid var(--teal); background:linear-gradient(120deg,#e7f4f1,#f1edfb); text-align:center; }
.native-visual b { color:var(--teal-dark); font-size:4.35rem; line-height:1; }
.native-visual span { margin-top:10px; color:var(--muted); font-weight:800; }
.native-visual.relation { min-height:175px; }
.native-visual.relation b { font-size:3.8rem; }
.native-avatar-preview { position:relative; min-height:205px; display:grid; grid-template-columns:repeat(4,minmax(0,1fr)); align-items:end; margin-top:14px; overflow:hidden; border-left:5px solid var(--teal); background:linear-gradient(115deg,#e8f4f1,#f2edf8); }
.native-avatar-preview > img { width:138%; max-width:none; aspect-ratio:1; object-fit:cover; transform:translateX(-14%) scale(1.08); transform-origin:center 40%; }
.native-avatar-preview > span { position:absolute; right:12px; bottom:10px; left:12px; display:flex; align-items:baseline; justify-content:center; gap:6px; padding:7px 10px; color:#fff; background:rgba(31,38,51,.86); font-size:11px; font-weight:800; backdrop-filter:blur(8px); }
.native-avatar-preview > span b { font-size:17px; }
.native-primary { min-height:44px; display:grid; place-items:center; margin-top:18px; padding:10px 15px; border:0; border-radius:9px; color:#fff; background:var(--teal); font-weight:850; }
.native-type-list, .native-action-list, .native-reading-list, .native-score-list, .native-dimension-list { border-top:1px solid var(--line); }
.native-type-list > a { min-height:78px; display:grid; grid-template-columns:68px minmax(0,1fr) 18px; gap:11px; align-items:center; border-bottom:1px solid var(--line); }
.native-avatar-thumb { position:relative; width:62px; height:62px; display:block; overflow:hidden; background:#e9f2ef; }
.native-avatar-thumb > img { width:100%; height:100%; object-fit:cover; transform:scale(1.46); transform-origin:center 34%; }
.native-avatar-thumb > b { position:absolute; right:3px; bottom:3px; left:3px; padding:2px 3px; color:#fff; background:rgba(31,38,51,.78); font-size:8px; letter-spacing:.06em; text-align:center; }
.native-type-mark { width:56px; height:43px; display:grid; place-items:center; color:#fff; background:var(--teal); font-size:13px; font-weight:900; }
.native-type-mark.analyst { background:#8059a5; }.native-type-mark.diplomat { background:#318b5e; }.native-type-mark.sentinel { background:#397e9b; }.native-type-mark.explorer { background:#bd8a29; }
.native-type-list div { display:grid; gap:4px; }.native-type-list b { font-size:14px; }.native-type-list small { color:var(--muted); font-size:10px; }.native-type-list i { color:var(--teal-dark); font-style:normal; }
.native-action-list a { min-height:67px; display:grid; align-content:center; gap:4px; padding:10px 3px; border-bottom:1px solid var(--line); }
.native-action-list b { font-size:14px; }.native-action-list span { color:var(--muted); font-size:11px; }
.native-history-bar,.native-report-tools { min-height:42px; flex:0 0 auto; display:grid; grid-template-columns:auto minmax(0,1fr) auto; gap:9px; align-items:center; padding:5px 12px; border-bottom:1px solid var(--line); background:#f2f6f4; }
.native-history-bar a,.native-report-tools > button,.native-report-tools > a { min-width:34px; min-height:30px; display:grid; place-items:center; padding:5px 8px; border:1px solid #ccddd9; border-radius:7px; color:var(--teal-dark); background:#fff; font-size:10px; font-weight:900; }
.native-history-bar span { color:var(--muted); font-size:10px; text-align:right; }.native-report-tools > button { font-size:19px; line-height:1; }.native-report-tools > span { min-width:0; display:grid; line-height:1.1; }.native-report-tools > span b { font-size:11px; }.native-report-tools > span small { margin-top:3px; overflow:hidden; color:var(--muted); font-size:8px; text-overflow:ellipsis; white-space:nowrap; }
.native-empty-state { min-height:calc(100% - 110px); display:grid; place-content:center; justify-items:center; text-align:center; }.native-empty-state > b { font-size:18px; }.native-empty-state > p { max-width:260px; color:var(--muted); font-size:12px; line-height:1.6; }.native-history-list { border-top:1px solid var(--line); }.native-history-list > a { min-height:82px; display:grid; grid-template-columns:68px minmax(0,1fr) 18px; gap:11px; align-items:center; border-bottom:1px solid var(--line); }.native-history-list > a > div { min-width:0; display:grid; gap:3px; }.native-history-list > a > div > b { font-size:13px; }.native-history-list small,.native-history-list time { color:var(--muted); font-size:9px; font-style:normal; }.native-history-list i { color:var(--teal-dark); font-style:normal; }
.native-history-next { display:grid; grid-template-columns:minmax(0,1fr) auto; gap:12px; align-items:center; margin-top:16px; padding:13px 14px; border-left:3px solid var(--violet); background:#f5f2fa; }.native-history-next > div { min-width:0; }.native-history-next b { font-size:12px; }.native-history-next p { margin:4px 0 0; color:var(--muted); font-size:9px; line-height:1.45; }.native-history-next .native-primary { min-height:38px; margin:0; padding:8px 12px; font-size:10px; white-space:nowrap; }
.native-type-hero { min-height:225px; display:grid; grid-template-columns:minmax(0,46%) minmax(0,54%); align-items:center; overflow:hidden; border-left:5px solid var(--teal); background:#e8f4f1; }
.native-type-hero.analyst { border-color:#8059a5; background:#f2ecf7; }.native-type-hero.diplomat { border-color:#318b5e; background:#eaf5ee; }.native-type-hero.sentinel { border-color:#397e9b; background:#e9f2f6; }.native-type-hero.explorer { border-color:#bd8a29; background:#fbf3e2; }
.native-type-hero > img { width:100%; height:100%; max-width:100%; object-fit:cover; object-position:center; }
.native-type-hero > div { position:relative; z-index:1; min-width:0; display:grid; align-content:center; padding:15px 14px 15px 10px; }
.native-type-hero small { color:var(--teal-dark); font-size:8px; font-weight:900; letter-spacing:.08em; }.native-type-hero strong { margin-top:5px; font-size:2.35rem; line-height:1; }.native-type-hero b { margin-top:7px; font-size:1rem; }.native-type-hero span { margin-top:4px; color:var(--muted); font-size:10px; }.native-type-hero p { margin:9px 0 0; color:#52605e; font-size:9px; line-height:1.45; }
blockquote { margin:15px 0 0; padding:13px 14px; border-left:3px solid var(--violet); color:#4f5866; background:#f5f3fb; font-size:12px; line-height:1.55; }
.native-list { margin:0; padding:0; list-style:none; border-top:1px solid var(--line); }.native-list li { padding:13px 4px; border-bottom:1px solid var(--line); font-size:13px; line-height:1.5; }
.native-reading { min-height:calc(100% - 120px); display:flex; flex-direction:column; justify-content:center; }.native-reading > p { color:#37414e; font-size:1rem; line-height:1.9; }
.native-reading-list article { padding:15px 3px; border-bottom:1px solid var(--line); }.native-reading-list h2 { margin:0 0 7px; font-size:15px; }.native-reading-list p { margin:0; color:var(--muted); font-size:12px; line-height:1.65; }
.native-pair-form { display:grid; gap:14px; margin-top:24px; }.native-pair-form label { display:grid; gap:7px; color:var(--muted); font-size:11px; font-weight:800; }.native-pair-form select { width:100%; min-height:48px; padding:8px 12px; border:1px solid var(--line); border-radius:8px; color:var(--ink); background:#f8faf8; font-weight:850; }.native-pair-form > span { text-align:center; color:var(--teal); font-weight:900; }
.native-pair-hero { min-height:190px; display:grid; grid-template-columns:1fr auto 1fr; gap:8px; place-items:center; overflow:hidden; background:linear-gradient(110deg,#eaf4f1,#f2effa); }.native-pair-hero div { min-width:0; display:grid; justify-items:center; gap:3px; }.native-pair-avatar { width:86px; height:86px; object-fit:cover; }.native-pair-hero b { font-size:1.25rem; }.native-pair-hero span { color:var(--muted); font-size:9px; }.native-pair-hero > strong { width:52px; height:52px; display:grid; place-items:center; color:#fff; background:var(--teal); font-size:1.35rem; }
.native-score-list article,.native-score-list button,.native-dimension-list article,.native-dimension-list button { width:100%; padding:13px 3px; border:0; border-bottom:1px solid var(--line); color:inherit; background:transparent; text-align:left; }.native-score-list :is(article,button) > div,.native-dimension-list :is(article,button) > div { display:flex; justify-content:space-between; align-items:center; }.native-score-list strong,.native-dimension-list strong { color:var(--teal-dark); }.native-score-list i,.native-dimension-list i { height:5px; display:block; margin-top:9px; overflow:hidden; background:#e9eeec; }.native-score-list i span,.native-dimension-list i span { height:100%; display:block; background:linear-gradient(90deg,var(--teal),var(--violet)); }.native-metric-link { cursor:pointer; }.native-metric-link strong { display:flex; gap:6px; align-items:center; }.native-metric-link strong small { color:var(--muted); font-size:8px; font-weight:750; }
.native-result-hero { min-height:166px; display:grid; grid-template-columns:108px minmax(0,1fr) 56px; gap:10px; align-items:center; overflow:hidden; padding:12px 12px 8px 4px; background:#e8f4f1; }.native-result-avatar { width:100%; max-width:100%; aspect-ratio:1; object-fit:cover; }.native-result-hero div { min-width:0; display:grid; gap:3px; }.native-result-hero small { color:var(--teal-dark); font-size:9px; font-weight:900; }.native-result-hero strong { font-size:2rem; }.native-result-hero span { color:var(--muted); font-size:10px; }.native-confidence { width:54px; height:54px; display:grid; place-content:center; gap:1px; padding:0; border:0; color:#fff; background:var(--teal); font-style:normal; }.native-confidence b { font-size:1rem; }.native-confidence small { color:rgba(255,255,255,.82); font-size:7px; }.native-avatar-story { margin:10px 0 7px; color:#52605e; font-size:10px; line-height:1.5; }.native-saved-note { display:flex; align-items:center; justify-content:space-between; gap:8px; margin-top:10px; padding:8px 10px; color:#29675e; background:#e8f4f1; font-size:9px; font-weight:800; }.native-saved-note a { color:var(--teal-dark); font-weight:900; }.native-dimension-explanations article { scroll-margin-top:8px; }.native-dimension-explanations article > strong { display:block; margin-bottom:7px; color:var(--teal-dark); font-size:11px; }.native-dimension-explanations article > small { display:block; margin-top:8px; color:#7b8582; font-size:9px; line-height:1.5; }
.native-export-row { display:grid; grid-template-columns:1fr 1fr; gap:8px; margin-top:14px; }.native-export-row a,.native-export-row button { min-height:42px; display:grid; place-items:center; border:1px solid #bfd6d1; border-radius:8px; color:var(--teal-dark); background:#eef7f4; font-weight:850; }.native-export-row form { margin:0; }
.native-report-continuous { display:grid; grid-template-columns:minmax(0,1fr) auto; gap:5px 10px; align-items:center; margin-top:10px; padding:12px 14px; border-left:3px solid var(--violet); background:#f2eef9; }.native-report-continuous b { font-size:13px; }.native-report-continuous span { grid-column:1; color:var(--muted); font-size:9px; }.native-report-continuous i { grid-column:2; grid-row:1 / 3; color:var(--teal-dark); font-size:9px; font-style:normal; font-weight:900; }
.native-subtitle { margin:19px 0 9px; font-size:15px; }.native-note { color:var(--muted); font-size:10px; line-height:1.5; }

body.native-assessment { grid-template-rows:58px 4px minmax(0,1fr); background:#fff; }
.assessment-top { display:grid; grid-template-columns:52px minmax(0,1fr) 70px; align-items:center; padding:7px 12px; border-bottom:1px solid var(--line); }.assessment-top > a { font-size:22px; }.assessment-top > div { display:grid; justify-items:center; line-height:1.1; }.assessment-top small { color:var(--teal-dark); font-size:9px; font-weight:900; }.assessment-top b { margin-top:4px; font-size:13px; }.assessment-top > strong { justify-self:end; display:grid; justify-items:end; gap:1px; font-size:11px; line-height:1; }.assessment-top > strong span { font-size:15px; }.assessment-top > strong i { font-size:18px; font-style:normal; }.assessment-top > strong small { font-size:8px; }
.assessment-progress { overflow:hidden; background:#e9eeec; }.assessment-progress span { height:100%; display:block; width:0; background:linear-gradient(90deg,var(--teal),var(--violet)); transition:width .2s; }
.native-assessment-memory { position:absolute; z-index:3; top:55px; left:50%; max-width:calc(100% - 28px); padding:5px 10px; color:#29675e; background:#e8f4f1; border:1px solid #c9dfda; font-size:9px; font-weight:850; transform:translateX(-50%); white-space:nowrap; }
.assessment-form { min-height:0; display:grid; grid-template-rows:minmax(0,1fr) 62px; overflow:hidden; }.native-question { min-width:0; min-height:0; margin:0; padding:16px; overflow-y:auto; border:0; background:#fff; }.native-question[hidden] { display:none; }.native-question.forward { animation:native-forward .2s both; }.native-question.back { animation:native-back .2s both; }
.native-question legend { width:100%; display:grid; gap:4px; }.native-question legend small { color:var(--teal-dark); font-size:10px; font-weight:900; }.native-question legend em { color:var(--muted); font-size:10px; font-style:normal; }.native-question legend b { margin-top:4px; font-size:1.15rem; line-height:1.25; }
.native-poles { display:grid; gap:7px; margin-top:14px; }.native-poles article { min-height:62px; display:grid; grid-template-columns:30px minmax(0,1fr); gap:9px; align-items:center; padding:10px; border-left:3px solid var(--teal); background:#f1f5f3; }.native-poles article:last-child { border-color:var(--violet); background:#f5f2fb; }.native-poles article span { width:28px; height:28px; display:grid; place-items:center; color:#fff; background:var(--teal); font-size:11px; font-weight:900; }.native-poles article:last-child span { background:var(--violet); }.native-poles p { margin:0; font-size:12px; line-height:1.45; }.native-poles > i { color:var(--muted); font-size:9px; font-style:normal; text-align:center; }
.native-scale { display:grid; grid-template-columns:repeat(7,1fr); margin-top:15px; }.native-scale .dot-option { min-width:0; display:grid; place-items:center; }.native-scale input { position:absolute; opacity:0; }.native-scale .dot-option span { width:24px; height:24px; display:grid; place-items:center; border:2px solid #aebbb7; border-radius:50%; color:transparent; font-size:0; }.native-scale .strong span { width:31px; height:31px; }.native-scale .medium span { width:27px; height:27px; }.native-scale .left span { border-color:var(--teal); }.native-scale .right span { border-color:var(--violet); }.native-scale input:checked + span { border-width:7px; background:#fff; }.native-scale small { display:none; }.native-scale-caption { display:grid; grid-template-columns:1fr 1fr 1fr; margin-top:6px; color:var(--muted); font-size:8px; }.native-scale-caption span:nth-child(2){text-align:center}.native-scale-caption span:last-child{text-align:right}
.assessment-actions { display:grid; grid-template-columns:82px minmax(0,1fr) 96px; gap:7px; align-items:center; padding:8px 10px; border-top:1px solid var(--line); background:#fff; }.assessment-actions button { min-height:42px; border:1px solid var(--line); border-radius:8px; color:var(--ink); background:#f6f8f6; font-size:11px; font-weight:850; }.assessment-actions button.primary { border:0; color:#fff; background:var(--teal); }.assessment-actions button:disabled { opacity:.35; }.assessment-actions p { overflow:hidden; margin:0; color:var(--muted); font-size:9px; text-align:center; text-overflow:ellipsis; white-space:nowrap; }
@media (max-height:650px) { .native-home-hero { flex-basis:118px; padding:12px 16px; }.native-home-hero h1 { margin:6px 0; font-size:1.45rem; }.native-home-title { flex-basis:39px; }.native-window { padding-block:12px; }.native-question { padding-block:10px; }.native-poles { margin-top:9px; }.native-poles article { min-height:52px; padding:7px 9px; }.native-scale { margin-top:9px; } }
@media (min-width:720px) {
  body:not(.native-assessment) {
    grid-template-columns:92px minmax(0,1fr);
    grid-template-rows:68px minmax(0,1fr);
    background:#edf2f0;
  }
  .native-topbar {
    grid-column:1 / -1;
    grid-row:1;
    padding:9px 26px;
    background:#fbfcfb;
  }
  .native-brand { gap:11px; }
  .native-brand img { width:40px; height:40px; }
  .native-brand b { font-size:18px; }
  .native-brand small { font-size:10px; }
  .native-info { width:38px; height:38px; border-radius:10px; }
  .native-main {
    grid-column:2;
    grid-row:2;
    padding:18px 22px 22px;
  }
  .native-tabbar {
    grid-column:1;
    grid-row:2;
    grid-template-columns:1fr;
    grid-template-rows:repeat(4,minmax(0,1fr));
    padding:14px 8px;
    border-top:0;
    border-right:1px solid var(--line);
    background:#f8faf9;
  }
  .native-tabbar a {
    grid-template-rows:34px auto;
    align-content:center;
    gap:6px;
    padding:10px 4px;
    border-radius:10px;
  }
  .native-tabbar i { font-size:25px; }
  .native-tabbar span { font-size:11px; }
  .native-tabbar a.active { background:#e5f1ee; }
  .native-tabbar a.active:before { top:14px; bottom:14px; left:-8px; width:4px; height:auto; }
  .native-deck {
    border:1px solid #d3dfdc;
    border-radius:12px;
    background:#fff;
    box-shadow:0 1px 2px rgba(31,38,51,.06);
  }
  .native-window { padding:26px 30px; }
  .native-window-head h1 { font-size:clamp(2rem,4vw,2.65rem); }
  .native-window:has(.native-home-hero) { padding:18px; }
  .native-home-state {
    display:grid;
    grid-template-columns:minmax(250px,.82fr) minmax(340px,1.18fr);
    grid-template-rows:64px minmax(0,1fr);
    column-gap:20px;
  }
  .native-home-hero {
    grid-column:1;
    grid-row:1 / 3;
    display:flex;
    flex:none;
    flex-direction:column;
    justify-content:center;
    padding:30px;
    border-left-width:5px;
  }
  .native-home-hero h1 { margin:12px 0 14px; font-size:2rem; }
  .native-home-hero p { max-width:260px; font-size:12px; line-height:1.6; }
  .native-home-title {
    grid-column:2;
    grid-row:1;
    flex:none;
    padding:8px 4px 12px;
  }
  .native-home-title b { font-size:18px; }
  .native-home-title span,.native-home-title a { font-size:10px; }
  .native-depth-list {
    grid-column:2;
    grid-row:2;
    grid-template-rows:repeat(4,minmax(0,1fr));
  }
  .native-depth-list a {
    grid-template-columns:64px minmax(0,1fr) auto;
    gap:14px;
    padding:10px 8px;
  }
  .native-depth-list > a > strong { font-size:2rem; }
  .native-depth-list b { font-size:15px; }
  .native-depth-list small { font-size:10px; }
  .native-member-home {
    display:grid;
    grid-template-columns:minmax(250px,.82fr) minmax(340px,1.18fr);
    grid-template-rows:42px 58px minmax(0,1fr);
    column-gap:20px;
  }
  .native-member-home.complete { grid-template-rows:42px 58px minmax(0,1fr) 116px; }
  .native-active-account { grid-column:1 / -1; grid-row:1; }
  .native-member-card {
    grid-column:1;
    grid-row:2 / 4;
    height:100%;
    grid-template-columns:1fr;
    grid-template-rows:minmax(0,1fr) auto 44px;
  }
  .native-member-home.complete .native-member-card { grid-row:2 / 5; }
  .native-member-avatar-link { grid-column:1; grid-row:1; width:100%; height:100%; min-height:0; }
  .native-member-card > div { grid-column:1; grid-row:2; padding:16px 18px; }
  .native-member-card > a:not(.native-member-avatar-link) { grid-column:1; grid-row:3; padding:0 18px; }
  .native-member-card + .native-home-title { grid-column:2; grid-row:2; }
  .native-member-depths { grid-column:2; grid-row:3; }
  .native-continuous-card { grid-column:2; grid-row:4; }
  .native-type-list {
    display:grid;
    grid-template-columns:repeat(2,minmax(0,1fr));
    border-left:1px solid var(--line);
  }
  .native-type-list > a { padding:6px 12px; border-right:1px solid var(--line); }
  .native-action-list,.native-reading-list {
    display:grid;
    grid-template-columns:repeat(2,minmax(0,1fr));
    border-left:1px solid var(--line);
  }
  .native-action-list a,.native-reading-list article { padding-inline:14px; border-right:1px solid var(--line); }
  .native-avatar-preview { min-height:250px; }
  .native-type-hero { min-height:280px; }

  body.native-assessment {
    grid-template-columns:minmax(0,1fr);
    grid-template-rows:68px 5px minmax(0,1fr);
    padding:18px 0 22px;
    background:#edf2f0;
  }
  .assessment-top,.assessment-progress,.assessment-form {
    width:min(720px,calc(100% - 48px));
    justify-self:center;
  }
  .assessment-top {
    padding:10px 18px;
    border:1px solid var(--line);
    border-bottom:0;
    border-radius:12px 12px 0 0;
    background:#fff;
  }
  .assessment-progress { border-inline:1px solid var(--line); }
  .assessment-form {
    border:1px solid var(--line);
    border-top:0;
    border-radius:0 0 12px 12px;
    background:#fff;
    box-shadow:0 1px 2px rgba(31,38,51,.06);
  }
  .native-question { padding:32px 42px; }
  .native-question legend b { margin-top:8px; font-size:1.45rem; line-height:1.35; }
  .native-poles {
    grid-template-columns:minmax(0,1fr) 34px minmax(0,1fr);
    align-items:stretch;
    gap:12px;
    margin-top:24px;
  }
  .native-poles article { min-height:108px; padding:16px; }
  .native-poles > i { display:grid; place-items:center; }
  .native-scale { max-width:590px; margin:30px auto 0; }
  .native-scale .dot-option span { width:30px; height:30px; }
  .native-scale .medium span { width:35px; height:35px; }
  .native-scale .strong span { width:40px; height:40px; }
  .native-scale-caption { max-width:590px; margin:10px auto 0; font-size:10px; }
  .assessment-actions { padding:10px 14px; }
}
@media (prefers-reduced-motion:reduce) { * { animation:none!important; transition:none!important; } }
"#;
