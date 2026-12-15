pub const CSS: &str = r#"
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
  grid-template-rows: 58px minmax(0, 1fr) auto;
  color: var(--ink);
  background: var(--canvas);
  font-family: Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
  -webkit-tap-highlight-color: transparent;
}
a { color: inherit; text-decoration: none; }
button, select { font: inherit; }
.native-primary:active,
.native-secondary:active,
.native-depth-list a:active,
.native-type-list > a:active,
.native-action-list a:active,
.native-tools-strip a:active,
.native-tabbar a:active,
.native-chip-row a:active,
.native-chip-scroll a:active,
.native-check-choice:active,
.assessment-counter-btn:active {
  opacity: .88;
  transform: scale(.985);
}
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
.native-brand small { margin-top: 4px; color: #687370; font-size: 11px; font-weight: 750; }
.native-info { width: 34px; height: 34px; display: grid; place-items: center; border: 1px solid #cfe0dc; border-radius: 8px; color: var(--teal-dark); background: #eaf3f0; font: 800 16px Georgia,serif; }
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
.native-route-tabs::-webkit-scrollbar, .native-pager::-webkit-scrollbar, .native-window::-webkit-scrollbar, .native-chip-scroll::-webkit-scrollbar { display: none; }
.native-route-tabs a { flex: 0 0 auto; padding: 8px 11px; border-radius: 7px; color: #67726f; font-size: 12px; font-weight: 800; }
.native-route-tabs a.active { color: var(--teal-dark); background: #dfeeea; }
.native-pager { min-height: 44px; gap: 20px; align-items: end; padding-block: 0; background: var(--surface); }
.native-pager button {
  position: relative;
  min-width: max-content;
  height: 44px;
  padding: 0 2px 10px;
  border: 0;
  color: #6d7875;
  background: transparent;
  font-size: 12.5px;
  font-weight: 850;
  cursor: pointer;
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
  min-height: 64px;
  display: grid;
  grid-template-columns: repeat(4, minmax(0,1fr));
  padding-bottom: var(--app-bottom-inset, env(safe-area-inset-bottom, 0px));
  border-top: 1px solid var(--line);
  background: #fff;
}
.native-tabbar a { position:relative; min-width:0; display:grid; grid-template-rows:26px auto; place-items:center; padding:7px 2px 6px; color:#6d7875; line-height:1; transition:transform .12s ease, opacity .12s ease; }
.native-tabbar i { font-size: 21px; font-style: normal; }
.native-tabbar span { font-size: 11px; font-weight: 800; }
.native-tabbar a.active { color: var(--teal-dark); }
.native-tabbar a.active:before { content:""; position:absolute; top:-1px; width:24px; height:3px; background:var(--teal); }
.native-window-head { margin: 0 0 17px; }
.native-window-head small { color: var(--teal-dark); font-size: 11px; font-weight: 900; letter-spacing: .06em; }
.native-window-head h1 { margin: 7px 0 8px; font-size: clamp(1.65rem, 6.6vw, 2.2rem); line-height: 1.12; letter-spacing: -.035em; }
.native-window-head p, .native-lead { margin:0; color:var(--muted); font-size: 13.5px; line-height: 1.65; }
.native-home-hero {
  flex: 0 0 auto;
  padding: 16px 18px;
  border-left: 4px solid var(--teal);
  background: linear-gradient(110deg,#e8f4f1 0%,#f7f5ff 100%);
}
.native-home-hero small { color:var(--teal-dark); font-size:11px; font-weight:900; letter-spacing:.06em; }
.native-home-hero h1 { margin:8px 0 7px; font-size:1.65rem; line-height:1.12; letter-spacing:-.04em; }
.native-home-hero p { margin:0; color:#536663; font-size:12px; font-weight:750; line-height:1.45; }
.native-home-title { flex:0 0 auto; display:flex; align-items:end; justify-content:space-between; padding:10px 2px 8px; }
.native-home-title b { font-size:16px; }
.native-home-title span,.native-home-title a { color:var(--teal-dark); font-size:11.5px; font-weight:850; }
.native-window:has(.native-home-hero) { display:flex; flex-direction:column; padding:12px 14px 14px; overflow-y:auto; }
.native-home-state,.native-member-home { min-height:100%; display:flex; flex-direction:column; }.native-home-state[hidden],.native-member-home[hidden] { display:none; }
.native-depth-list { min-height:0; flex:1 1 auto; display:grid; grid-template-rows:repeat(4,minmax(54px,1fr)); border-top:1px solid var(--line); }
.native-depth-list a { min-height:54px; display:grid; grid-template-columns:48px minmax(0,1fr) auto; gap:10px; align-items:center; padding:8px 4px; border-bottom:1px solid var(--line); transition:transform .12s ease, background .12s ease; }
.native-depth-list > a > strong { color:var(--teal-dark); font-size:1.5rem; }
.native-depth-list > a > span { display:grid; gap:3px; }
.native-depth-list b { font-size:14px; }
.native-depth-list small { color:var(--muted); font-size:11.5px; line-height:1.35; }
.native-depth-list i { min-width:max-content; color:var(--teal-dark); font-size:12px; font-style:normal; font-weight:900; white-space:nowrap; }
.native-member-card { flex:0 0 auto; min-height:158px; display:grid; grid-template-columns:120px minmax(0,1fr); grid-template-rows:minmax(0,1fr) 40px; gap:0 12px; overflow:hidden; background:#e8f4f1; }
.native-member-avatar-link { grid-row:1 / 3; width:120px; height:158px; display:block!important; padding:0!important; overflow:hidden; border:0!important; }
.native-member-avatar-link > img { width:100%; height:100%; object-fit:cover; object-position:center 35%; transition:transform .18s ease; }
.native-member-avatar-link:active > img { transform:scale(.98); }
.native-member-card > div { min-width:0; display:grid; align-content:center; gap:3px; padding:10px 10px 4px 0; }
.native-member-card small { color:var(--teal-dark); font-size:11px; font-weight:900; letter-spacing:.06em; }.native-member-card strong { font-size:1.75rem; line-height:1; }.native-member-card b { overflow:hidden; font-size:13px; text-overflow:ellipsis; white-space:nowrap; }.native-member-card span { color:var(--muted); font-size:11px; }.native-member-card span i { color:var(--teal-dark); font-style:normal; font-weight:900; }
.native-member-card > a:not(.native-member-avatar-link) { display:flex; align-items:center; align-self:stretch; padding-right:10px; border-top:1px solid #c8ddd8; color:var(--teal-dark); font-size:12px; font-weight:900; }
.native-account-entry { min-width:44px; min-height:36px; display:inline-flex; align-items:center; justify-content:center; padding:0 12px; border:1px solid #c9ddd8; border-radius:999px; color:var(--teal-dark); background:#e8f4f1; font-size:12px; font-weight:900; }
.native-active-account { flex:0 0 auto; min-height:42px; display:grid; grid-template-columns:auto minmax(0,1fr) auto; gap:8px; align-items:center; padding:8px 10px; border-bottom:1px solid #c9ddd8; color:#315f59; background:#edf7f4; }
.native-active-account span,.native-active-account i { font-size:11.5px; font-style:normal; }.native-active-account b { overflow:hidden; font-size:13px; text-overflow:ellipsis; white-space:nowrap; }
.native-account-list { margin-top:14px; border-top:1px solid var(--line); }
.native-account-row { display:grid; grid-template-columns:minmax(0,1fr) auto; gap:10px; align-items:center; padding:13px 3px; border-bottom:1px solid var(--line); }
.native-account-row.active { margin-inline:-8px; padding-inline:11px; background:#edf7f4; box-shadow:inset 3px 0 var(--teal); }
.native-account-row > div { min-width:0; display:grid; gap:3px; }.native-account-row > div span { color:var(--teal-dark); font-size:11px; font-weight:900; letter-spacing:.06em; }.native-account-row > div b { overflow:hidden; font-size:14px; text-overflow:ellipsis; white-space:nowrap; }.native-account-row > div small { color:var(--muted); font-size:11.5px; }
.native-account-row form { display:flex; gap:5px; align-items:center; }.native-account-row input,.native-create-account input { width:116px; min-height:40px; padding:7px 9px; border:1px solid #cbd9d6; border-radius:7px; color:var(--ink); background:#fff; }.native-account-row button,.native-create-account button { min-height:40px; padding:7px 11px; border:1px solid #bfd5d0; border-radius:7px; color:var(--teal-dark); background:#fff; font-size:12px; font-weight:900; }
.native-create-account { display:grid; grid-template-columns:minmax(0,1fr) auto; gap:10px; align-items:end; margin-top:22px; padding:15px; background:#f2f0f8; }.native-create-account label { display:grid; gap:5px; }.native-create-account label b { font-size:13.5px; }.native-create-account label span { color:var(--muted); font-size:11.5px; }.native-create-account input { width:100%; }.native-create-account .native-primary { margin:0; color:#fff; background:var(--teal); }
.native-storage-note { margin-top:14px; padding:13px 15px; border-left:3px solid var(--violet); background:#f7f6fb; }.native-storage-note b { font-size:12.5px; }.native-storage-note p { margin:5px 0 0; color:var(--muted); font-size:12px; line-height:1.55; }
.native-member-depths a.done { opacity:.74; }.native-member-depths a.next { margin-inline:-4px; padding-inline:8px; background:#f1eefa; box-shadow:inset 3px 0 #7656a6; }
.native-continuous-card { min-height:0; flex:0 0 auto; display:grid; grid-template-columns:44px minmax(0,1fr) auto; grid-template-rows:auto minmax(0,1fr); gap:4px 10px; align-items:center; padding:12px 14px; margin-top:6px; border-left:4px solid var(--violet); background:linear-gradient(135deg,#edf7f4,#f2eef9); }
.native-continuous-card[hidden] { display:none; }.native-continuous-card > small { grid-column:1 / -1; align-self:end; color:#68509a; font-size:11px; font-weight:900; letter-spacing:.06em; }.native-continuous-card > strong { color:var(--teal-dark); font-size:2.15rem; line-height:1; }.native-continuous-card > div { min-width:0; display:grid; gap:2px; }.native-continuous-card b { font-size:15px; }.native-continuous-card span { overflow:hidden; color:var(--muted); font-size:11.5px; line-height:1.4; text-overflow:ellipsis; white-space:nowrap; }.native-continuous-card em { color:#68509a; font-size:11px; font-style:normal; font-weight:850; }.native-continuous-card em strong { font-size:13px; }.native-continuous-card > i { min-width:max-content; color:var(--teal-dark); font-size:12px; font-style:normal; font-weight:900; white-space:nowrap; }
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
.native-type-list div { display:grid; gap:4px; }.native-type-list b { font-size:14px; }.native-type-list small { color:var(--muted); font-size:12px; }.native-type-list i { color:var(--teal-dark); font-style:normal; }
.native-action-list a { min-height:67px; display:grid; align-content:center; gap:4px; padding:12px 3px; border-bottom:1px solid var(--line); }
.native-action-list b { font-size:14.5px; }.native-action-list span { color:var(--muted); font-size:12px; line-height:1.5; }
.native-history-bar,.native-report-tools { min-height:44px; flex:0 0 auto; display:grid; grid-template-columns:auto minmax(0,1fr) auto; gap:9px; align-items:center; padding:5px 12px; border-bottom:1px solid var(--line); background:#f2f6f4; }
.native-history-bar a,.native-report-tools > button,.native-report-tools > a { min-width:38px; min-height:34px; display:inline-grid; place-items:center; padding:6px 10px; border:1px solid #ccddd9; border-radius:7px; color:var(--teal-dark); background:#fff; font-size:12px; font-weight:900; }
.native-history-bar span { color:var(--muted); font-size:12px; text-align:right; }.native-report-tools > button { font-size:19px; line-height:1; }.native-report-tools > span { min-width:0; display:grid; line-height:1.15; }.native-report-tools > span b { font-size:12.5px; }.native-report-tools > span small { margin-top:3px; overflow:hidden; color:var(--muted); font-size:11px; text-overflow:ellipsis; white-space:nowrap; }
.native-empty-state { min-height:calc(100% - 110px); display:grid; place-content:center; justify-items:center; text-align:center; }.native-empty-state > b { font-size:18px; }.native-empty-state > p { max-width:260px; color:var(--muted); font-size:13px; line-height:1.65; }.native-history-list { border-top:1px solid var(--line); }.native-history-list > a { min-height:82px; display:grid; grid-template-columns:68px minmax(0,1fr) 18px; gap:11px; align-items:center; padding-block:6px; border-bottom:1px solid var(--line); }.native-history-list > a > div { min-width:0; display:grid; gap:4px; }.native-history-list > a > div > b { font-size:14px; }.native-history-list small,.native-history-list time { color:var(--muted); font-size:11.5px; font-style:normal; }.native-history-list i { color:var(--teal-dark); font-style:normal; }
.native-history-next { display:grid; grid-template-columns:minmax(0,1fr) auto; gap:12px; align-items:center; margin-top:16px; padding:13px 14px; border-left:3px solid var(--violet); background:#f5f2fa; }.native-history-next > div { min-width:0; }.native-history-next b { font-size:13.5px; }.native-history-next p { margin:4px 0 0; color:var(--muted); font-size:12px; line-height:1.5; }.native-history-next .native-primary { min-height:42px; margin:0; padding:8px 14px; font-size:12px; white-space:nowrap; }
.native-type-hero { min-height:225px; display:grid; grid-template-columns:minmax(0,46%) minmax(0,54%); align-items:center; overflow:hidden; border-left:5px solid var(--teal); background:#e8f4f1; }
.native-type-hero.analyst { border-color:#8059a5; background:#f2ecf7; }.native-type-hero.diplomat { border-color:#318b5e; background:#eaf5ee; }.native-type-hero.sentinel { border-color:#397e9b; background:#e9f2f6; }.native-type-hero.explorer { border-color:#bd8a29; background:#fbf3e2; }
.native-type-hero > img { width:100%; height:100%; max-width:100%; object-fit:cover; object-position:center; }
.native-type-hero > div { position:relative; z-index:1; min-width:0; display:grid; align-content:center; padding:15px 14px 15px 10px; }
.native-type-hero small { color:var(--teal-dark); font-size:11px; font-weight:900; letter-spacing:.06em; }.native-type-hero strong { margin-top:5px; font-size:2.35rem; line-height:1; }.native-type-hero b { margin-top:7px; font-size:1.05rem; }.native-type-hero span { margin-top:4px; color:var(--muted); font-size:12px; }.native-type-hero p { margin:9px 0 0; color:#52605e; font-size:12px; line-height:1.5; }
blockquote { margin:15px 0 0; padding:13px 14px; border-left:3px solid var(--violet); color:#4f5866; background:#f5f3fb; font-size:13px; line-height:1.6; }
.native-list { margin:0; padding:0; list-style:none; border-top:1px solid var(--line); }.native-list li { padding:13px 4px; border-bottom:1px solid var(--line); font-size:13.5px; line-height:1.6; }
.native-reading { min-height:calc(100% - 120px); display:flex; flex-direction:column; justify-content:center; }.native-reading > p { color:#37414e; font-size:1rem; line-height:1.85; }
.native-reading-list article { padding:15px 3px; border-bottom:1px solid var(--line); }.native-reading-list h2 { margin:0 0 7px; font-size:15.5px; }.native-reading-list p { margin:0; color:var(--muted); font-size:13px; line-height:1.68; }
.native-pair-form { display:grid; gap:14px; margin-top:24px; }.native-pair-form label { display:grid; gap:7px; color:var(--muted); font-size:12px; font-weight:800; }.native-pair-form select { width:100%; min-height:48px; padding:8px 12px; border:1px solid var(--line); border-radius:8px; color:var(--ink); background:#f8faf8; font-weight:850; }.native-pair-form > span { text-align:center; color:var(--teal); font-weight:900; }
.native-pair-hero { min-height:190px; display:grid; grid-template-columns:1fr auto 1fr; gap:8px; place-items:center; overflow:hidden; background:linear-gradient(110deg,#eaf4f1,#f2effa); }.native-pair-hero div { min-width:0; display:grid; justify-items:center; gap:3px; }.native-pair-avatar { width:86px; height:86px; object-fit:cover; }.native-pair-hero b { font-size:1.25rem; }.native-pair-hero span { color:var(--muted); font-size:11.5px; }.native-pair-hero > strong { width:52px; height:52px; display:grid; place-items:center; color:#fff; background:var(--teal); font-size:1.35rem; }
.native-score-list article,.native-score-list button,.native-dimension-list article,.native-dimension-list button { width:100%; padding:13px 3px; border:0; border-bottom:1px solid var(--line); color:inherit; background:transparent; text-align:left; }.native-score-list :is(article,button) > div,.native-dimension-list :is(article,button) > div { display:flex; justify-content:space-between; align-items:center; }.native-score-list strong,.native-dimension-list strong { color:var(--teal-dark); }.native-score-list i,.native-dimension-list i { height:5px; display:block; margin-top:9px; overflow:hidden; background:#e9eeec; }.native-score-list i span,.native-dimension-list i span { height:100%; display:block; background:linear-gradient(90deg,var(--teal),var(--violet)); }.native-metric-link { cursor:pointer; }.native-metric-link strong { display:flex; gap:6px; align-items:center; }.native-metric-link strong small { color:var(--muted); font-size:11px; font-weight:750; }
.native-result-hero { min-height:166px; display:grid; grid-template-columns:108px minmax(0,1fr) 56px; gap:10px; align-items:center; overflow:hidden; padding:12px 12px 8px 4px; background:#e8f4f1; }.native-result-avatar { width:100%; max-width:100%; aspect-ratio:1; object-fit:cover; }.native-result-hero div { min-width:0; display:grid; gap:3px; }.native-result-hero small { color:var(--teal-dark); font-size:11px; font-weight:900; }.native-result-hero strong { font-size:2rem; }.native-result-hero span { color:var(--muted); font-size:12px; }.native-confidence { width:56px; height:56px; display:grid; place-content:center; gap:1px; padding:0; border:0; color:#fff; background:var(--teal); font-style:normal; }.native-confidence b { font-size:1rem; }.native-confidence small { color:rgba(255,255,255,.88); font-size:10px; }.native-avatar-story { margin:10px 0 7px; color:#52605e; font-size:12px; line-height:1.55; }.native-saved-note { display:flex; align-items:center; justify-content:space-between; gap:8px; margin-top:10px; padding:10px 12px; color:#29675e; background:#e8f4f1; font-size:12px; font-weight:800; }.native-saved-note a { color:var(--teal-dark); font-weight:900; }.native-dimension-explanations article { scroll-margin-top:8px; }.native-dimension-explanations article > strong { display:block; margin-bottom:7px; color:var(--teal-dark); font-size:12.5px; }.native-dimension-explanations article > small { display:block; margin-top:8px; color:#6d7875; font-size:11.5px; line-height:1.55; }
.native-export-row { display:grid; grid-template-columns:1fr 1fr; gap:8px; margin-top:14px; }.native-export-row a,.native-export-row button { min-height:44px; display:grid; place-items:center; border:1px solid #bfd6d1; border-radius:8px; color:var(--teal-dark); background:#eef7f4; font-size:12.5px; font-weight:850; }.native-export-row form { margin:0; }
.native-report-continuous { display:grid; grid-template-columns:minmax(0,1fr) auto; gap:5px 10px; align-items:center; margin-top:10px; padding:12px 14px; border-left:3px solid var(--violet); background:#f2eef9; }.native-report-continuous b { font-size:14px; }.native-report-continuous span { grid-column:1; color:var(--muted); font-size:12px; }.native-report-continuous i { grid-column:2; grid-row:1 / 3; color:var(--teal-dark); font-size:12px; font-style:normal; font-weight:900; }
.native-subtitle { margin:19px 0 9px; font-size:15.5px; }.native-note { color:var(--muted); font-size:12px; line-height:1.55; }

body.native-assessment { grid-template-rows:58px 4px minmax(0,1fr); background:#fff; }
.assessment-top { display:grid; grid-template-columns:48px minmax(0,1fr) auto; align-items:center; padding:7px 12px; border-bottom:1px solid var(--line); }.assessment-top > a { min-width:44px; min-height:44px; display:grid; place-items:center; font-size:22px; }.assessment-top > div { display:grid; justify-items:center; line-height:1.15; }.assessment-top small { color:var(--teal-dark); font-size:11px; font-weight:900; }.assessment-top b { margin-top:2px; font-size:13.5px; }
.assessment-counter-btn { display:inline-grid; justify-items:end; gap:1px; padding:6px 10px; border:1px solid #cfe0dc; border-radius:9px; background:#f2f8f6; color:var(--teal-dark); cursor:pointer; }
.assessment-counter-btn span { font-size:13px; font-weight:850; }
.assessment-counter-btn i { font-size:15px; font-style:normal; }
.assessment-counter-btn small { font-size:10.5px; color:var(--muted); }
.assessment-progress { overflow:hidden; background:#e9eeec; }.assessment-progress span { height:100%; display:block; width:0; background:linear-gradient(90deg,var(--teal),var(--violet)); transition:width .2s; }
.native-assessment-memory { position:relative; z-index:2; margin:8px 14px 0; padding:6px 12px; border-radius:8px; color:#29675e; background:#e8f4f1; border:1px solid #c9dfda; font-size:11.5px; font-weight:850; text-align:center; }
.assessment-form { min-height:0; display:grid; grid-template-rows:minmax(0,1fr) auto; overflow:hidden; }.native-question { min-width:0; min-height:0; margin:0; padding:16px; overflow-y:auto; border:0; background:#fff; }.native-question[hidden] { display:none; }.native-question.forward { animation:native-forward .18s both; }.native-question.back { animation:native-back .18s both; }
.native-question legend { width:100%; display:grid; gap:4px; }.native-question legend small { color:var(--teal-dark); font-size:11.5px; font-weight:900; }.native-question legend em { color:var(--muted); font-size:12px; font-style:normal; }.native-question legend b { margin-top:4px; font-size:1.18rem; line-height:1.35; }
.native-poles { display:grid; gap:8px; margin-top:14px; }.native-poles article { min-height:60px; display:grid; grid-template-columns:30px minmax(0,1fr); gap:10px; align-items:center; padding:10px 11px; border-left:3px solid var(--teal); background:#f1f5f3; border-radius:0 8px 8px 0; }.native-poles article:last-child { border-color:var(--violet); background:#f5f2fb; }.native-poles article span { width:28px; height:28px; display:grid; place-items:center; border-radius:6px; color:#fff; background:var(--teal); font-size:12px; font-weight:900; }.native-poles article:last-child span { background:var(--violet); }.native-poles p { margin:0; font-size:13px; line-height:1.5; }.native-poles > i { color:var(--muted); font-size:11.5px; font-style:normal; text-align:center; }
.native-scale { display:grid; grid-template-columns:repeat(7,1fr); gap:3px; margin-top:14px; }
.native-scale .dot-option { min-width:0; min-height:54px; padding:6px 2px; border-radius:10px; display:grid; place-items:center; cursor:pointer; transition:background .15s ease; }
.native-scale input { position:absolute; opacity:0; pointer-events:none; }
.native-scale .dot-option span { width:26px; height:26px; display:grid; place-items:center; border:2px solid #9daaa6; border-radius:50%; background:#fff; color:transparent; font-size:0; transition:transform .14s ease, box-shadow .14s ease, background .14s ease; }
.native-scale .strong span { width:34px; height:34px; }
.native-scale .medium span { width:30px; height:30px; }
.native-scale .left span { border-color:var(--teal); }
.native-scale .right span { border-color:var(--violet); }
.native-scale .left:has(input:checked) { background:rgba(47,143,131,.11); }
.native-scale .left input:checked + span { border-color:var(--teal-dark); background:radial-gradient(circle, var(--teal) 0 46%, #fff 50%); box-shadow:0 0 0 3px rgba(47,143,131,.16); transform:scale(1.06); }
.native-scale .right:has(input:checked) { background:rgba(122,92,255,.11); }
.native-scale .right input:checked + span { border-color:var(--violet); background:radial-gradient(circle, var(--violet) 0 46%, #fff 50%); box-shadow:0 0 0 3px rgba(122,92,255,.16); transform:scale(1.06); }
.native-scale .neutral:has(input:checked) { background:rgba(104,115,134,.1); }
.native-scale .neutral input:checked + span { border-color:#535d6e; background:radial-gradient(circle, #535d6e 0 46%, #fff 50%); box-shadow:0 0 0 3px rgba(83,93,110,.15); transform:scale(1.06); }
.native-scale small { display:none; }
.native-scale-caption { display:grid; grid-template-columns:1fr 1fr 1fr; margin-top:6px; color:var(--muted); font-size:11px; }.native-scale-caption span:nth-child(2){text-align:center}.native-scale-caption span:last-child{text-align:right}
.native-scale-active-label { min-height:24px; margin:8px auto 0; display:flex; justify-content:center; align-items:center; gap:10px; font-size:12px; font-weight:850; color:var(--teal-dark); }
.assessment-auto-toggle { display:inline-flex; align-items:center; gap:5px; padding:3px 9px; border-radius:999px; border:1px solid var(--line); background:#f7faf9; color:var(--muted); font-size:11px; font-weight:750; cursor:pointer; }
.assessment-auto-toggle input { width:auto; min-height:0; accent-color:var(--teal); }
.assessment-actions { display:grid; grid-template-columns:84px minmax(0,1fr) 98px; gap:8px; align-items:center; padding:8px 10px calc(8px + var(--app-bottom-inset, env(safe-area-inset-bottom, 0px))); border-top:1px solid var(--line); background:#fff; }.assessment-actions button { min-height:44px; border:1px solid var(--line); border-radius:9px; color:var(--ink); background:#f6f8f6; font-size:13px; font-weight:850; }.assessment-actions button.primary { border:0; color:#fff; background:var(--teal); }.assessment-actions button:disabled { opacity:.35; }.assessment-actions p { overflow:hidden; margin:0; color:var(--muted); font-size:11.5px; text-align:center; text-overflow:ellipsis; white-space:nowrap; }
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

/* ===== Commercial Pro Suite App Extensions ===== */
.native-tools-strip {
  flex: 0 0 auto;
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 6px;
  margin-top: 8px;
}
.native-tools-strip a {
  display: grid; place-items: center; gap: 2px;
  min-height: 44px; padding: 8px 4px;
  border: 1px solid var(--line); border-radius: 9px; background: #f8fbfa;
  font-size: 12px; font-weight: 850; color: var(--teal-dark); text-align: center;
}
.native-badge {
  display: inline-flex; align-items: center; padding: 4px 9px; border-radius: 999px;
  font-size: 11px; font-weight: 900; background: #e6f4f1; color: var(--teal-dark);
}
.native-badge.tier-pro { background: #e5f4f1; color: var(--teal-dark); }
.native-badge.tier-free { background: #f7eed6; color: #7d5b16; }
.native-badge.tier-high { background: #e3f4ec; color: #1d6b47; }
.native-badge.tier-smooth { background: #e5f3f1; color: var(--teal-dark); }
.native-badge.tier-translate { background: #efe9f8; color: #5e3f8f; }
.native-badge.tier-rules { background: #f8efd8; color: #7d5b16; }
.native-badge.tier-tension { background: #fbeae5; color: #9c3d24; }
.native-badge.out-pref { background: #ede7fb; color: #5b3b8c; }

.native-facet-list { display: grid; gap: 10px; margin-top: 10px; }
.native-facet-card {
  padding: 11px 12px; border: 1px solid var(--line); border-radius: 10px; background: #fbfcfb;
}
.native-facet-card.out-pref { border-color: #b7a2e8; background: #f5f1fc; }
.native-facet-card header { display: flex; justify-content: space-between; align-items: center; gap: 6px; font-size: 12px; }
.native-facet-card strong { color: var(--teal-dark); }
.native-facet-card i { display: block; height: 5px; margin: 7px 0; background: #e5ecea; border-radius: 999px; overflow: hidden; }
.native-facet-card i span { display: block; height: 100%; background: linear-gradient(90deg, var(--teal), var(--violet)); }
.native-facet-card small { display: block; color: var(--muted); font-size: 10px; line-height: 1.45; }

.native-filter-form { display: grid; gap: 8px; margin: 10px 0 14px; }
.native-filter-form input, .native-filter-form select, .native-filter-form textarea {
  width: 100%; min-height: 40px; padding: 8px 10px; border: 1px solid var(--line);
  border-radius: 8px; background: #f9fbfa; color: var(--ink); font: inherit; font-size: 12px;
}
.native-filter-form textarea { min-height: 76px; }
.native-filter-row { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
.native-secondary {
  min-height: 40px; display: inline-grid; place-items: center; padding: 8px 12px;
  border: 1px solid #bfd6d1; border-radius: 8px; color: var(--teal-dark); background: #eef7f4;
  font-size: 11px; font-weight: 850;
}
.native-lock-card {
  margin-top: 12px; padding: 14px; border-left: 4px solid var(--violet);
  border-radius: 10px; background: linear-gradient(135deg, #f3effb, #ebf6f3);
}
.native-lock-card b { display: block; font-size: 14px; color: #3d2c70; }
.native-lock-card p { margin: 6px 0 10px; color: var(--muted); font-size: 11px; line-height: 1.5; }
.native-checkin-card {
  display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 10px; align-items: center;
  padding: 12px 6px; border-bottom: 1px solid var(--line);
}
.native-checkin-card.done { background: #edf7f4; padding-inline: 8px; }
.native-checkin-card b { display: block; font-size: 13px; }
.native-checkin-card small { display: block; color: var(--muted); font-size: 10px; line-height: 1.45; margin-top: 3px; }
.native-checkin-card button {
  min-height: 36px; padding: 6px 10px; border-radius: 8px; border: 1px solid #bfd6d1;
  background: #fff; color: var(--teal-dark); font-size: 11px; font-weight: 900;
}
.native-checkin-card.done button { background: var(--teal); color: #fff; border-color: var(--teal); }
.native-svg-wrap, .svg-chart-wrap { width: 100%; overflow-x: auto; margin: 10px 0; }
.native-svg-wrap svg, .svg-chart-wrap svg { width: 100%; max-width: 100%; height: auto; display: block; }
.native-notice {
  margin: 10px 0; padding: 10px 12px; border-radius: 8px;
  background: #e8f4f1; color: var(--teal-dark); font-size: 11px; font-weight: 850;
}
.native-notice.warn { background: #fbf1d8; color: #7a5812; }
.native-chip-row { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 8px; }
.native-chip-row a, .native-chip-row span {
  padding: 5px 8px; border-radius: 7px; border: 1px solid var(--line);
  background: #f8fbfa; font-size: 10px; font-weight: 850; color: var(--teal-dark);
}
.native-quote-box {
  margin: 8px 0; padding: 10px 12px; border-left: 3px solid var(--teal);
  background: #edf7f4; color: #204640; font-size: 11px; line-height: 1.55;
}
.native-guide-box {
  margin: 10px 0 12px; padding: 12px; border-radius: 10px;
  border: 1px solid #cce0db; background: #f2f9f7;
}
.native-guide-box b { display: block; font-size: 12px; color: var(--teal-dark); margin-bottom: 6px; }
.native-guide-box ol { margin: 0; padding-left: 18px; display: grid; gap: 5px; font-size: 11px; color: var(--ink); line-height: 1.5; }
.native-plan-bar {
  display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 8px;
  margin: 10px 0; padding: 11px 12px; border-radius: 10px;
  border: 1px solid var(--line); background: #fff;
}
.native-plan-bar strong { font-size: 13px; color: var(--teal-dark); display: block; }
.native-plan-bar small { font-size: 10px; color: var(--muted); display: block; margin-top: 2px; }
.native-stage-block {
  margin: 14px 0; padding: 12px; border: 1px solid var(--line); border-radius: 12px; background: #fff;
}
.native-stage-block.locked { background: #f6f7f6; opacity: .88; }
.native-stage-head {
  display: flex; justify-content: space-between; align-items: flex-start; gap: 8px;
  padding-bottom: 8px; border-bottom: 1px solid var(--line);
}
.native-stage-head b { font-size: 13px; color: var(--ink); display: block; }
.native-stage-head small { font-size: 10px; color: var(--muted); display: block; margin-top: 2px; }
.native-stage-hint { margin: 8px 0 6px; font-size: 10.5px; color: var(--muted); line-height: 1.5; }
.native-task-box {
  margin-top: 10px; padding: 10px; border: 1px solid var(--line); border-radius: 9px; background: #fbfcfb;
}
.native-task-box.done { background: #edf7f4; border-color: #b7dcd3; }
.native-task-box.locked { background: #f3f4f4; border-style: dashed; }
.native-task-box h3 { margin: 0; font-size: 12.5px; color: var(--ink); }
.native-task-box p { margin: 5px 0 0; font-size: 11px; color: var(--muted); line-height: 1.5; }
.native-task-proof {
  margin-top: 8px; padding: 8px 10px; border-left: 3px solid var(--teal);
  border-radius: 6px; background: #fff; font-size: 11px; color: var(--ink); line-height: 1.5;
}
.native-task-lock {
  margin-top: 8px; padding: 6px 9px; border-radius: 7px;
  background: #eceeed; color: #5c6664; font-size: 10.5px; font-weight: 800;
}
.native-checkin-details { margin-top: 8px; }
.native-checkin-details summary {
  list-style: none; cursor: pointer; display: inline-flex; align-items: center; justify-content: center;
  min-height: 36px; padding: 6px 12px; border-radius: 8px;
  background: var(--teal); color: #fff; font-size: 11px; font-weight: 900;
}
.native-checkin-details summary.undo {
  background: transparent; color: var(--muted); border: 1px solid var(--line); min-height: 30px; font-size: 10px;
}
.native-checkin-details form { margin-top: 8px; display: grid; gap: 7px; }
.native-checkin-details textarea, .native-checkin-details select {
  width: 100%; padding: 8px 10px; border: 1px solid var(--line); border-radius: 8px;
  background: #fff; color: var(--ink); font: inherit; font-size: 11.5px;
}
.native-checkin-details textarea { min-height: 68px; }
.native-check-inline {
  display: flex; align-items: center; gap: 6px; font-size: 11px; color: var(--muted);
}
.native-check-inline input { width: auto; min-height: 0; }
.native-pro-status {
  display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px;
  margin: 10px 0 12px; padding: 12px; border: 1px solid var(--line); border-radius: 10px; background: #fff;
}
.native-pro-status div small { display: block; font-size: 10px; color: var(--muted); }
.native-pro-status div b { display: block; margin-top: 2px; font-size: 12px; color: var(--ink); word-break: break-word; }
.native-plan-card {
  margin-top: 12px; padding: 14px; border: 1px solid var(--line); border-radius: 12px; background: #fff;
}
.native-plan-card.highlight { border-color: var(--teal); background: #f3faf8; }
.native-plan-card header { display: flex; justify-content: space-between; align-items: baseline; gap: 8px; }
.native-plan-card strong { font-size: 18px; color: var(--teal-dark); font-weight: 950; }
.native-faq-box { margin: 10px 0; border: 1px solid var(--line); border-radius: 10px; padding: 10px 12px; background: #fbfcfb; }
.native-faq-box summary { cursor: pointer; font-size: 12px; font-weight: 850; color: var(--ink); list-style: none; }
.native-faq-box p { margin: 6px 0 0; font-size: 11px; color: var(--muted); line-height: 1.55; }
.native-disclosure {
  margin-top: 12px; padding: 12px; border-radius: 10px; border: 1px solid var(--line);
  background: #f6f8f7; font-size: 11.5px; color: var(--muted); line-height: 1.65;
}
.native-chip-scroll {
  display: flex; gap: 6px; overflow-x: auto; padding: 2px 0 8px; margin: 6px 0 8px;
  scrollbar-width: none;
}
.native-chip-scroll a, .native-chip-scroll button {
  flex: 0 0 auto; min-height: 36px; display: inline-flex; align-items: center; padding: 6px 12px;
  border-radius: 999px; border: 1px solid var(--line); background: #f8fbfa;
  color: var(--muted); font-size: 12px; font-weight: 800; cursor: pointer;
}
.native-chip-scroll a.active, .native-chip-scroll button.active {
  border-color: var(--teal); background: #e5f4f1; color: var(--teal-dark); font-weight: 900;
}
.qmap-sheet {
  position: fixed; inset: 0; z-index: 40; display: grid; align-items: end;
  background: rgba(31,38,51,.42);
}
.qmap-sheet[hidden] { display: none; }
.qmap-card {
  max-height: 76vh; display: flex; flex-direction: column; gap: 10px;
  padding: 16px 16px calc(16px + var(--app-bottom-inset, env(safe-area-inset-bottom, 0px)));
  border-radius: 16px 16px 0 0; background: #fff; box-shadow: 0 -6px 24px rgba(0,0,0,.12);
}
.qmap-head { display: flex; justify-content: space-between; align-items: center; gap: 8px; }
.qmap-head b { font-size: 15px; }
.qmap-head button { min-height: 36px; padding: 6px 12px; border-radius: 8px; border: 1px solid var(--line); background: #f6f8f6; font-size: 12px; font-weight: 850; }
.qmap-grid {
  overflow-y: auto; display: grid; grid-template-columns: repeat(auto-fill, minmax(42px, 1fr)); gap: 6px; padding: 4px 0;
}
.qmap-dot {
  min-height: 38px; border-radius: 8px; border: 1px solid var(--line); background: #f8faf9;
  color: var(--muted); font-size: 12px; font-weight: 800; cursor: pointer;
}
.qmap-dot.done { border-color: #9ecfc6; background: #eaf6f3; color: var(--teal-dark); }
.qmap-dot.current { border-color: var(--violet); background: #efeafc; color: #54379b; font-weight: 950; }
.native-check-card {
  margin-top: 12px; padding: 13px; border: 1px solid var(--line); border-radius: 12px; background: #fbfcfb;
}
.native-check-card h3 { margin: 0 0 10px; font-size: 14px; line-height: 1.5; }
.native-check-options { display: grid; gap: 8px; }
.native-check-choice {
  width: 100%; text-align: left; padding: 11px 12px; border: 1px solid var(--line); border-radius: 9px;
  background: #fff; color: var(--ink); font-size: 13px; line-height: 1.55; cursor: pointer;
}
.native-check-choice.picked-left { border-color: var(--teal); background: #eaf6f3; color: #194d46; font-weight: 700; }
.native-check-choice.picked-right { border-color: var(--violet); background: #f2eefb; color: #3d2875; font-weight: 700; }
.native-check-summary {
  margin: 12px 0; padding: 12px 14px; border-left: 4px solid var(--teal); border-radius: 8px;
  background: #edf7f4; font-size: 13px; line-height: 1.55; color: var(--teal-dark); font-weight: 800;
}
.proof-counter {
  font-size: 11.5px; font-weight: 800; color: var(--muted);
}
.proof-counter.ok { color: var(--teal-dark); }

/* ===== Unified Cloud Account, Auth & Tablet Viewport Rules ===== */
body {
  font-family: "PingFang SC", "Hiragino Sans GB", "Microsoft YaHei", "Noto Sans SC", -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
}
.native-cloud-card {
  margin: 0 0 14px;
  padding: 14px;
  border: 1px solid var(--line);
  border-radius: 12px;
  background: #f8fbfa;
}
.native-cloud-card header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 8px;
}
.native-auth-tabs {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 6px;
  padding: 4px;
  margin: 12px 0;
  border-radius: 9px;
  background: #eef2f0;
}
.native-auth-tab {
  min-height: 36px;
  border: 0;
  border-radius: 7px;
  background: transparent;
  color: var(--muted);
  font-size: 12px;
  font-weight: 750;
}
.native-auth-tab.active {
  background: #fff;
  color: var(--teal-dark);
  box-shadow: 0 1px 2px rgba(0,0,0,.06);
}
.native-auth-panel[hidden] { display: none; }
.native-sms-row {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  gap: 8px;
}
.native-code-hint {
  margin: 8px 0;
  padding: 9px 12px;
  border-radius: 8px;
  background: #ecfdf5;
  color: #065f46;
  font-size: 12px;
  font-weight: 750;
}
.native-danger-zone {
  margin-top: 12px;
  padding: 12px;
  border: 1px solid #fecaca;
  border-radius: 10px;
  background: #fffafa;
}
.native-danger-zone summary {
  cursor: pointer;
  color: #dc2626;
  font-size: 12px;
  font-weight: 850;
}
.native-qty-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  margin: 10px 0;
  padding: 10px 12px;
  border: 1px solid var(--line);
  border-radius: 9px;
  background: #f8fbfa;
}
.native-qty-stepper {
  display: inline-flex;
  align-items: center;
  border: 1px solid #bfd6d1;
  border-radius: 8px;
  overflow: hidden;
  background: #fff;
}
.native-qty-stepper button {
  min-width: 34px;
  min-height: 34px;
  border: 0;
  background: #fff;
  font-size: 16px;
  font-weight: 800;
}
.native-qty-stepper input {
  width: 44px;
  height: 34px;
  border: 0;
  border-inline: 1px solid var(--line);
  text-align: center;
  font-weight: 800;
}
.native-pay-alipay {
  border: 0 !important;
  background: #1677ff !important;
  color: #fff !important;
}
.native-pay-wechat {
  border: 0 !important;
  background: #07c160 !important;
  color: #fff !important;
}
.native-qr-modal {
  position: fixed;
  inset: 0;
  z-index: 60;
  display: grid;
  place-items: center;
  padding: 16px;
  background: rgba(15,23,42,.55);
}
.native-qr-modal[hidden] { display: none; }
.native-qr-card {
  width: min(360px, 100%);
  padding: 20px;
  border-radius: 14px;
  background: #fff;
  display: grid;
  gap: 10px;
  text-align: center;
}
.native-qr-box {
  width: 200px;
  height: 200px;
  margin: 0 auto;
  padding: 10px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: #fff;
}
.native-qr-box svg { width: 100%; height: 100%; display: block; }
html[data-viewport="expanded"] .native-window { padding: 28px 36px; }
html[data-viewport="medium"] .native-window { padding: 22px 24px; }
"#;
