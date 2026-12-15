pub const CSS: &str = r#"
:root {
  --ink: #1f2633;
  --muted: #687386;
  --paper: #ffffff;
  --canvas: #f5f4ef;
  --teal: #2f8f83;
  --teal-dark: #1f6f66;
  --violet: #7a5cff;
  --analyst: #8e63b0;
  --diplomat: #35a16b;
  --sentinel: #3f87a6;
  --explorer: #d8a133;
  --gold: #f2b84b;
  --coral: #ef7d5b;
  --line: rgba(31,38,51,.13);
}
* { box-sizing: border-box; }
body {
  margin: 0;
  color: var(--ink);
  background:
    radial-gradient(circle at 12% 0%, rgba(47,143,131,.16), transparent 32%),
    radial-gradient(circle at 90% 8%, rgba(242,184,75,.18), transparent 30%),
    var(--canvas);
  font-family: Inter, Arial, Helvetica, sans-serif;
}
a, button { font: inherit; }
a { color: inherit; text-decoration: none; }
main { max-width: 1180px; margin: 0 auto; padding: 28px 22px 72px; }
.topbar {
  position: sticky;
  top: 0;
  z-index: 5;
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 18px;
  max-width: 1180px;
  margin: 14px auto 0;
  padding: 12px 18px;
  border: 1px solid var(--line);
  border-radius: 999px;
  background: rgba(255,255,255,.78);
  backdrop-filter: blur(18px);
  box-shadow: 0 16px 45px rgba(31,38,51,.08);
}
.brand { display: inline-flex; align-items: center; font-weight: 950; letter-spacing: -.03em; }
.brand img { width: 34px; height: 34px; margin-right: 8px; border-radius: 50%; }
.brand b { font-size: 15px; }
.topbar nav { display: flex; gap: 8px; color: var(--muted); font-weight: 800; }
.topbar nav a { padding: 8px 12px; border-radius: 999px; }
.topbar nav a:hover { background: #e4f3f1; color: var(--teal-dark); box-shadow: none; }
.hero {
  min-height: 560px;
  display: grid;
  grid-template-columns: minmax(0, 1.25fr) minmax(320px, .75fr);
  gap: 24px;
  align-items: stretch;
}
.hero-copy, .hero-panel, .scope, .question, .form-head, .card, .report-hero, .type-card {
  border: 1px solid var(--line);
  border-radius: 16px;
  background: rgba(255,255,255,.86);
  box-shadow: 0 22px 70px rgba(31,38,51,.09);
}
.hero-copy {
  padding: clamp(28px, 6vw, 68px);
  display: flex;
  flex-direction: column;
  justify-content: center;
  position: relative;
  overflow: hidden;
  background:
    linear-gradient(135deg, rgba(47,143,131,.13), transparent 46%),
    linear-gradient(315deg, rgba(122,92,255,.12), transparent 44%),
    rgba(255,255,255,.9);
}
.hero-copy:after {
  content: "N · F · T · J · P · S · E · I";
  position: absolute;
  right: -28px;
  bottom: 14px;
  color: rgba(31,38,51,.055);
  font-size: clamp(3rem, 8vw, 7rem);
  font-weight: 950;
  letter-spacing: -.08em;
  pointer-events: none;
}
.eyebrow {
  margin: 0 0 14px;
  color: var(--teal-dark);
  font-weight: 900;
  letter-spacing: .12em;
  text-transform: uppercase;
  font-size: .78rem;
}
h1, h2, h3, p { margin-top: 0; }
h1 {
  max-width: 800px;
  margin-bottom: 20px;
  font-size: clamp(2.9rem, 7vw, 6.8rem);
  line-height: .9;
  letter-spacing: 0;
}
h2 { font-size: clamp(1.45rem, 3vw, 2.4rem); }
p { color: var(--muted); line-height: 1.75; }
.hero-actions, .export-row, .submit-row { display: flex; gap: 12px; flex-wrap: wrap; align-items: center; }
button, .hero-actions a, .export-row a {
  min-height: 46px;
  border: 1px solid var(--line);
  border-radius: 999px;
  padding: 12px 18px;
  background: white;
  cursor: pointer;
  transition: transform .16s ease, box-shadow .16s ease;
}
button:hover, a:hover { transform: translateY(-1px); box-shadow: 0 12px 28px rgba(31,38,51,.12); }
.primary, button.primary, .hero-actions a.primary {
  border-color: var(--teal);
  color: white;
  background: linear-gradient(135deg, var(--teal), var(--teal-dark)) !important;
  box-shadow: 0 14px 32px rgba(47,143,131,.22);
}
.hero-panel {
  padding: 28px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  background:
    linear-gradient(135deg, rgba(122,92,255,.12), transparent 46%),
    linear-gradient(225deg, rgba(47,143,131,.20), transparent 42%),
    #fff;
}
.hero-panel strong { font-size: 6rem; color: var(--teal-dark); line-height: .9; }
.hero-panel span { color: var(--muted); }
.chip-grid, .scope-grid, .report-grid, .type-list { display: grid; gap: 12px; }
.chip-grid { grid-template-columns: 1fr 1fr; }
.chip-grid b, .scope article, .type-list span {
  padding: 14px;
  border: 1px solid var(--line);
  border-radius: 12px;
  background: rgba(255,255,255,.72);
}
.scope { margin: 24px 0; padding: 26px; }
.scope-grid { grid-template-columns: repeat(4, 1fr); }
.scope article { display: grid; gap: 8px; }
.scope span { color: var(--muted); line-height: 1.55; }
.roles-map, .suite-strip {
  margin: 24px 0;
  display: grid;
  gap: 18px;
}
.section-head {
  padding: 30px;
  border: 1px solid var(--line);
  border-radius: 20px;
  background: rgba(255,255,255,.86);
  box-shadow: 0 22px 70px rgba(31,38,51,.08);
}
.section-head p { max-width: 760px; }
.role-group {
  overflow: hidden;
  border: 1px solid var(--line);
  border-radius: 24px;
  background: rgba(255,255,255,.9);
  box-shadow: 0 18px 60px rgba(31,38,51,.08);
}
.role-group header {
  padding: 24px 28px;
  color: white;
  background: linear-gradient(135deg, var(--role-color), color-mix(in srgb, var(--role-color), #111 18%));
}
.role-group h3 { margin-bottom: 6px; font-size: clamp(1.4rem, 3vw, 2.2rem); }
.role-group header p { margin: 0; color: rgba(255,255,255,.86); }
.role-types {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 16px;
  padding: 22px;
}
.role-group.analysts { --role-color: var(--analyst); }
.role-group.diplomats { --role-color: var(--diplomat); }
.role-group.sentinels { --role-color: var(--sentinel); }
.role-group.explorers { --role-color: var(--explorer); }
.persona-card {
  position: relative;
  min-height: 210px;
  padding: 18px;
  overflow: hidden;
  border: 1px solid var(--line);
  border-radius: 20px;
  background:
    radial-gradient(circle at 82% 18%, color-mix(in srgb, var(--role-color), white 68%), transparent 28%),
    #fff;
}
.persona-card:after {
  content: "";
  position: absolute;
  right: 18px;
  bottom: 16px;
  width: 72px;
  height: 92px;
  border-radius: 42% 42% 28% 28%;
  background:
    radial-gradient(circle at 50% 18%, #fff 0 13px, transparent 14px),
    linear-gradient(180deg, color-mix(in srgb, var(--role-color), white 10%), color-mix(in srgb, var(--role-color), #111 12%));
  opacity: .82;
  box-shadow: inset 0 -10px 0 rgba(255,255,255,.18);
}
.persona-card i {
  display: inline-grid;
  place-items: center;
  min-width: 64px;
  height: 36px;
  border-radius: 999px;
  color: white;
  background: var(--role-color);
  font-style: normal;
  font-weight: 950;
  letter-spacing: .05em;
}
.persona-card span {
  display: block;
  margin-top: 16px;
  color: var(--muted);
  font-size: .86rem;
  font-weight: 800;
}
.persona-card b { display: block; margin-top: 5px; font-size: 1.25rem; }
.persona-card p { max-width: 72%; margin: 8px 0 0; font-size: .94rem; }
.suite-strip {
  grid-template-columns: repeat(3, 1fr);
}
.suite-strip article {
  padding: 26px;
  border: 1px solid var(--line);
  border-radius: 22px;
  background: rgba(255,255,255,.88);
  box-shadow: 0 18px 55px rgba(31,38,51,.08);
}
.suite-strip span {
  display: inline-block;
  margin-bottom: 14px;
  color: var(--teal-dark);
  font-size: .78rem;
  font-weight: 950;
  letter-spacing: .16em;
  text-transform: uppercase;
}
.test-form { display: grid; gap: 16px; }
.form-head { padding: 28px; }
.question {
  position: relative;
  overflow: hidden;
  padding: 22px;
  border-left: 6px solid rgba(47,143,131,.72);
}
.question:nth-of-type(4n) { border-left-color: rgba(122,92,255,.7); }
.question:nth-of-type(4n + 1) { border-left-color: rgba(239,125,91,.72); }
.question:nth-of-type(4n + 2) { border-left-color: rgba(242,184,75,.82); }
legend {
  width: 100%;
  display: grid;
  grid-template-columns: 64px 1fr auto;
  gap: 12px;
  align-items: center;
}
legend span {
  display: grid;
  place-items: center;
  width: 48px;
  height: 48px;
  border-radius: 50%;
  background: #e4f3f1;
  color: var(--teal-dark);
  font-weight: 900;
}
legend b { font-size: 1.08rem; }
legend em { color: var(--muted); font-style: normal; }
.ends {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 14px;
  margin: 18px 0 14px;
}
.ends p {
  min-height: 72px;
  padding: 16px;
  border-radius: 12px;
  border: 1px solid var(--line);
  background: #fbfbf8;
}
.scale {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 10px;
}
.scale label {
  min-height: 92px;
  display: grid;
  place-items: center;
  text-align: center;
  gap: 5px;
  border: 1px solid var(--line);
  border-radius: 14px;
  background: white;
  cursor: pointer;
}
.scale input { position: absolute; opacity: 0; }
.scale span { font-size: 1.45rem; font-weight: 900; color: var(--teal-dark); }
.scale input:checked + span { color: var(--violet); }
.scale label:has(input:checked) { outline: 3px solid rgba(122,92,255,.22); border-color: var(--violet); background: #f3f0ff; }
.scale small { color: var(--muted); }
.submit-row {
  position: sticky;
  bottom: 14px;
  z-index: 2;
  padding: 16px;
  border: 1px solid var(--line);
  border-radius: 16px;
  background: rgba(255,255,255,.92);
  backdrop-filter: blur(16px);
}
.report-hero {
  display: flex;
  justify-content: space-between;
  gap: 20px;
  align-items: end;
  padding: clamp(26px, 5vw, 54px);
  margin-bottom: 16px;
}
.report-hero p { max-width: 720px; }
.type-card {
  min-width: 190px;
  padding: 18px;
  background: white;
}
.type-card strong { display: block; color: var(--teal-dark); font-size: 4rem; line-height: 1; margin-top: 12px; }
.type-card small { color: var(--muted); }
.export-row { margin-bottom: 18px; }
.report-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); }
.card { padding: 24px; }
.card.wide { grid-column: 1 / -1; }
.lead { font-size: 1.05rem; color: var(--ink); }
.deep-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 16px;
  margin-top: 20px;
}
.deep-grid section {
  padding: 18px;
  border: 1px solid var(--line);
  border-radius: 16px;
  background: rgba(255,255,255,.72);
}
.deep-grid h3 { color: var(--teal-dark); }
.quote-note {
  margin: 18px 0 0;
  padding: 14px 16px;
  border-radius: 14px;
  background: #f6f0dd;
  color: #655842;
}
.card ul { display: grid; gap: 10px; margin: 0; padding-left: 1.2rem; color: var(--muted); line-height: 1.6; }
.bars { display: grid; gap: 16px; margin-top: 22px; }
.bar-block div {
  display: flex;
  justify-content: space-between;
  gap: 12px;
  color: var(--muted);
}
.bar-block b { color: var(--ink); }
.bar-block i {
  display: block;
  overflow: hidden;
  height: 12px;
  margin-top: 8px;
  border-radius: 999px;
  background: #eee8db;
}
.bar-block u {
  display: block;
  height: 100%;
  border-radius: inherit;
  background: linear-gradient(90deg, var(--teal), var(--gold), var(--coral));
}
.three, .dims, .service-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 18px; }
.dims { grid-template-columns: repeat(2, 1fr); }
.accent, .service-card {
  background:
    linear-gradient(135deg, rgba(47,143,131,.10), transparent 42%),
    linear-gradient(315deg, rgba(242,184,75,.16), transparent 42%),
    rgba(255,255,255,.9);
}
.service-grid div, .three div, .dims p {
  padding: 16px;
  border: 1px solid var(--line);
  border-radius: 14px;
  background: rgba(255,255,255,.7);
}
.service-grid b { color: var(--teal-dark); }
.type-list { grid-template-columns: repeat(4, 1fr); }
.type-list span { display: grid; gap: 4px; color: var(--muted); }
.type-list .active { border-color: var(--teal); background: #e4f3f1; color: var(--ink); }
@media (max-width: 800px) {
  main { padding: 16px 14px 54px; }
  .topbar { margin: 10px 12px 0; border-radius: 18px; align-items: flex-start; }
  .topbar, .topbar nav { flex-direction: column; }
  .hero, .scope-grid, .report-grid, .three, .dims, .service-grid, .role-types, .suite-strip, .deep-grid { grid-template-columns: 1fr; }
  .hero { min-height: auto; }
  .scale, .type-list { grid-template-columns: 1fr 1fr; }
  .report-hero { flex-direction: column; align-items: stretch; }
}
@media (max-width: 560px) {
  .chip-grid, .ends, .scale, .type-list { grid-template-columns: 1fr; }
  legend { grid-template-columns: 48px 1fr; }
  legend em { grid-column: 2; }
}

/* Compact, report-like density for the initial product. */
body {
  background:
    radial-gradient(circle at 8% 0%, rgba(136,97,154,.10), transparent 30%),
    radial-gradient(circle at 92% 0%, rgba(47,143,131,.10), transparent 28%),
    #f4f1e9;
}
main { max-width: 1140px; padding: 22px 18px 64px; }
.topbar {
  max-width: 1140px;
  min-height: 58px;
  margin-top: 10px;
  padding: 10px 16px;
  border-radius: 18px;
  box-shadow: 0 10px 28px rgba(31,38,51,.07);
}
.topbar nav { gap: 16px; font-size: 13px; }
.hero {
  min-height: auto;
  grid-template-columns: minmax(0, 1fr) 330px;
  gap: 18px;
}
.hero-copy, .hero-panel, .scope, .question, .form-head, .card, .report-hero, .type-card, .section-head, .role-group, .suite-strip article {
  border-radius: 16px;
  box-shadow: 0 12px 32px rgba(31,38,51,.07);
}
.hero-copy { padding: 42px 44px; }
h1 {
  max-width: 620px;
  font-size: clamp(2.45rem, 5vw, 4.55rem);
  line-height: .98;
  letter-spacing: -.055em;
}
h2 { font-size: clamp(1.35rem, 2.2vw, 2rem); letter-spacing: -.035em; }
p { line-height: 1.65; }
button, .hero-actions a, .export-row a {
  min-height: 40px;
  padding: 9px 16px;
  font-size: 14px;
}
.hero-panel { padding: 22px; }
.hero-panel strong { font-size: 4.6rem; }
.chip-grid b { padding: 10px 12px; font-size: 13px; }
.scope { padding: 22px; }
.scope-grid { gap: 10px; }
.scope article { padding: 12px; }
.roles-map { gap: 14px; }
.section-head { padding: 24px; }
.role-group {
  display: grid;
  grid-template-columns: 190px minmax(0, 1fr);
  border-radius: 16px;
}
.role-group header {
  padding: 18px;
  display: flex;
  flex-direction: column;
  justify-content: center;
}
.role-group h3 { font-size: 1.45rem; }
.role-types {
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 1px;
  padding: 0;
  background: #eee8dc;
}
.persona-card {
  min-height: 116px;
  padding: 14px;
  border: 0;
  border-radius: 0;
}
.persona-card:after {
  width: 44px;
  height: 58px;
  right: 12px;
  bottom: 12px;
  border-radius: 16px 16px 12px 12px;
}
.persona-card:before {
  content: "";
  position: absolute;
  right: 25px;
  bottom: 49px;
  z-index: 1;
  width: 18px;
  height: 18px;
  border-radius: 50%;
  background: rgba(255,255,255,.9);
}
.persona-card i {
  min-width: 50px;
  height: 27px;
  font-size: 12px;
}
.persona-card span {
  margin-top: 10px;
  font-size: .76rem;
}
.persona-card b {
  margin-top: 4px;
  font-size: 1rem;
}
.persona-card p {
  max-width: 72%;
  margin-top: 5px;
  font-size: .78rem;
  line-height: 1.38;
}
.suite-strip { gap: 12px; }
.suite-strip article { padding: 20px; }
.suite-strip h2 { font-size: 1.25rem; }
.length-picker { margin: 18px 0 24px; }
.compact-head { padding: 22px 24px; }
.compact-head p:last-child { margin-bottom: 0; }
.length-options {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 10px;
  margin-top: 10px;
}
.length-option {
  position: relative;
  min-width: 0;
  min-height: 150px;
  display: flex;
  flex-direction: column;
  padding: 16px;
  overflow: hidden;
  border: 1px solid var(--line);
  border-radius: 15px;
  background: rgba(255,255,255,.9);
  box-shadow: 0 10px 28px rgba(31,38,51,.055);
}
.length-option > span { color: var(--teal-dark); font-size: 2.2rem; font-weight: 950; line-height: 1; }
.length-option > strong { margin-top: 8px; font-size: 1rem; }
.length-option > b { margin-top: 3px; color: var(--muted); font-size: .78rem; }
.length-option > small { margin-top: auto; padding-top: 12px; padding-right: 44px; color: var(--muted); line-height: 1.45; }
.length-option > i { position: absolute; top: 12px; right: 12px; padding: 4px 7px; border-radius: 999px; color: var(--teal-dark); background: #e4f3f1; font-size: 10px; font-style: normal; font-weight: 900; }
.length-option.active { border-color: var(--teal); background: linear-gradient(145deg, #e7f4f1, #fff); box-shadow: inset 0 0 0 2px rgba(47,143,131,.14), 0 12px 28px rgba(47,143,131,.1); }
.length-option.active:after { content: "已选择"; position: absolute; right: 12px; bottom: 10px; color: var(--teal-dark); font-size: 10px; font-weight: 900; }
.test-form { gap: 10px; }
.form-head { padding: 22px 24px; }
.scale-guide { display: grid; grid-template-columns: auto minmax(0, 1fr); gap: 10px 14px; margin-top: 14px; padding: 13px 15px; border-radius: 12px; background: #f3efe5; }
.scale-guide b { color: var(--ink); font-size: 13px; }
.scale-guide span { color: var(--muted); font-size: 13px; line-height: 1.55; }
.question {
  padding: 18px 20px;
  border-left-width: 4px;
}
legend {
  grid-template-columns: 46px minmax(0, 1fr) auto;
  gap: 10px;
}
legend span {
  width: 34px;
  height: 34px;
  font-size: 13px;
}
legend b { font-size: 1rem; }
legend em { font-size: 13px; white-space: nowrap; }
.choice-grid {
  display: grid;
  gap: 12px;
  margin-top: 14px;
}
.answer-poles { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; }
.choice-text {
  min-height: 54px;
  margin: 0;
  padding: 12px 14px;
  border: 1px solid rgba(31,38,51,.10);
  border-radius: 12px;
  background: #fffdfa;
  color: #46505e;
  font-size: 14px;
  line-height: 1.5;
  overflow-wrap: anywhere;
}
.choice-text > span { display: block; margin-bottom: 6px; color: var(--analyst); font-size: 10px; font-weight: 950; letter-spacing: .08em; }
.choice-text.right-pole > span { color: var(--teal-dark); }
.choice-text > p { margin: 0; color: #46505e; font-size: inherit; line-height: inherit; }
.scale-wrap { width: min(100%, 580px); min-width: 0; margin: 0 auto; }
.scale {
  grid-template-columns: repeat(7, minmax(0, 1fr));
  gap: 4px;
  align-items: center;
  justify-items: center;
}
.scale label.dot-option {
  width: 100%;
  min-width: 0;
  min-height: 66px;
  height: auto;
  padding: 5px 1px;
  display: grid;
  grid-template-rows: 36px auto;
  place-items: center;
  gap: 2px;
  border: 0;
  border-radius: 10px;
  background: transparent;
  box-shadow: none;
}
.scale label.dot-option span {
  width: 25px;
  height: 25px;
  display: grid;
  place-items: center;
  overflow: visible;
  border: 2px solid #bdb4a6;
  border-radius: 50%;
  background: white;
  color: transparent;
  font-size: 0;
}
.scale label.dot-option.strong span { width: 35px; height: 35px; }
.scale label.dot-option.medium span { width: 30px; height: 30px; }
.scale label.dot-option.left span { border-color: var(--analyst); }
.scale label.dot-option.right span { border-color: var(--teal); }
.scale label.dot-option.neutral span { width: 22px; height: 22px; border-color: #9c968c; }
.scale label.dot-option small {
  position: static;
  width: auto;
  height: auto;
  overflow: visible;
  clip: auto;
  color: var(--muted);
  font-size: 9px;
  line-height: 1.15;
  text-align: center;
}
.scale label.dot-option:has(input:checked) {
  outline: 0;
  background: rgba(47,143,131,.09);
}
.scale label.dot-option:has(input:checked) span { border-color: var(--teal-dark); background: radial-gradient(circle, var(--teal) 0 43%, #fff 46%); box-shadow: 0 0 0 3px rgba(47,143,131,.14); }
.scale label.dot-option:has(input:checked) small { color: var(--ink); font-weight: 850; }
.scale-caption {
  display: flex;
  justify-content: space-between;
  gap: 10px;
  margin-top: 5px;
  color: var(--muted);
  font-size: 10px;
}
.submit-row {
  padding: 12px 14px;
  border-radius: 14px;
}
.report-main-page {
  max-width: 1180px;
}
.report-shell {
  display: grid;
  grid-template-columns: 236px minmax(0, 1fr);
  gap: 16px;
}
.report-side {
  position: sticky;
  top: 84px;
  align-self: start;
  padding: 14px;
  border: 1px solid var(--line);
  border-radius: 16px;
  background: rgba(255,255,255,.88);
  box-shadow: 0 12px 32px rgba(31,38,51,.07);
}
.report-lockup {
  padding: 14px;
  border-radius: 14px;
  background: linear-gradient(135deg, rgba(142,99,176,.14), rgba(47,143,131,.10));
  margin-bottom: 10px;
}
.report-lockup strong {
  display: block;
  font-size: 2.4rem;
  letter-spacing: -.06em;
}
.report-lockup span {
  display: block;
  color: var(--muted);
  font-size: 12px;
  line-height: 1.4;
}
.report-side a {
  display: flex;
  align-items: center;
  min-height: 36px;
  padding: 0 10px;
  border-radius: 10px;
  color: var(--muted);
  font-size: 13px;
  font-weight: 800;
}
.report-side a.active,
.report-side a:hover {
  color: var(--teal-dark);
  background: #e8f4f1;
  box-shadow: none;
  transform: none;
}
.report-content { min-width: 0; }
.report-hero {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 160px;
  align-items: stretch;
  padding: 24px;
}
.report-hero h1 {
  font-size: clamp(2.2rem, 4.5vw, 3.6rem);
}
.type-card {
  min-width: 0;
  padding: 16px;
}
.type-card strong { font-size: 3rem; }
.export-row { margin: 12px 0 14px; }
.export-row form { margin: 0; }
.report-id {
  display: inline-flex;
  align-items: center;
  min-height: 40px;
  padding: 0 12px;
  border: 1px dashed rgba(31,38,51,.18);
  border-radius: 999px;
  color: var(--muted);
  background: rgba(255,255,255,.68);
  font-size: 12px;
  font-weight: 800;
}
.report-grid {
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}
.report-domain-card > div:last-child {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 8px;
  margin-top: 18px;
}
.report-domain-card a {
  display: flex;
  gap: 10px;
  min-height: 54px;
  padding: 12px;
  align-items: center;
  border: 1px solid var(--soft-line);
  border-radius: 12px;
  color: var(--teal-dark);
  background: rgba(255,255,255,.7);
  font-size: .84rem;
  font-weight: 850;
}
.report-domain-card a i { display: grid; width: 28px; height: 28px; flex: 0 0 auto; place-items: center; border-radius: 9px; color: white; background: var(--teal-dark); font-style: normal; }
.report-domain-card .pair-entry { grid-column: 1 / -1; justify-content: center; background: #e9f3f0; }
.card { padding: 18px; border-radius: 16px; }
.card h2 { font-size: 1.55rem; }
.card h3 { font-size: 1rem; }
.card ul {
  gap: 7px;
  font-size: 14px;
  line-height: 1.5;
}
.lead { font-size: .98rem; line-height: 1.72; }
.deep-grid, .three, .service-grid {
  gap: 12px;
}
.deep-grid section, .service-grid div, .three div, .dims p {
  padding: 14px;
  border-radius: 12px;
}
.bars { gap: 10px; }
.bar-block i { height: 8px; }
.type-list { gap: 8px; }
.type-list span { padding: 10px 12px; font-size: 13px; }
@media (max-width: 980px) {
  .hero, .report-shell, .report-hero { grid-template-columns: 1fr; }
  .report-side {
    position: static;
    display: grid;
    grid-template-columns: repeat(3, 1fr);
  }
  .report-lockup { grid-column: 1 / -1; }
}
@media (max-width: 760px) {
  main { padding: 14px 12px 48px; }
  .hero-copy { padding: 28px 22px; }
  h1 { font-size: clamp(2.15rem, 12vw, 3.1rem); }
  .role-group {
    grid-template-columns: 1fr;
  }
  .role-types {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
  .suite-strip, .scope-grid, .report-grid, .deep-grid, .three, .dims, .service-grid {
    grid-template-columns: 1fr;
  }
  .choice-grid {
    grid-template-columns: 1fr;
    gap: 10px;
  }
  .scale-wrap {
    max-width: 260px;
    width: 100%;
    margin: 0 auto;
  }
  legend {
    grid-template-columns: 38px 1fr;
  }
  legend em {
    grid-column: 2;
    white-space: normal;
  }
  .report-side {
    grid-template-columns: repeat(2, 1fr);
  }
  .report-domain-card > div:last-child { grid-template-columns: repeat(2, minmax(0, 1fr)); }
}
@media (max-width: 460px) {
  .topbar, .topbar nav { align-items: stretch; }
  .topbar nav { display: grid; grid-template-columns: 1fr 1fr; }
  .role-types, .report-side, .type-list {
    grid-template-columns: 1fr;
  }
  .report-domain-card > div:last-child { grid-template-columns: 1fr; }
}

/* Editorial content platform and original character system. */
:root {
  --warm: #f7f4ed;
  --surface: #fffdf8;
  --navy: #202735;
  --soft-line: rgba(32,39,53,.11);
  --analyst-soft: #eee6f3;
  --diplomat-soft: #e3f1e8;
  --sentinel-soft: #e2eff4;
  --explorer-soft: #f7edcf;
}
html { scroll-behavior: smooth; }
body { min-width: 320px; overflow-x: hidden; }
:focus-visible { outline: 3px solid rgba(47,143,131,.36); outline-offset: 3px; }
.topbar { max-width: 1210px; }
.topbar nav { align-items: center; }
.topbar nav a { white-space: nowrap; }
.topbar nav .nav-cta {
  color: white;
  background: var(--teal-dark);
}
.content-page, .type-page, .pair-report { max-width: 1210px; }
.editorial-hero,
.pair-hero,
.services-hero {
  position: relative;
  display: grid;
  grid-template-columns: minmax(0, 1.05fr) minmax(320px, .95fr);
  gap: clamp(24px, 5vw, 68px);
  min-height: 570px;
  margin: 10px 0 26px;
  padding: clamp(32px, 7vw, 82px);
  align-items: center;
  overflow: hidden;
  border: 1px solid var(--soft-line);
  border-radius: 24px;
  background: linear-gradient(135deg, rgba(255,255,255,.96), rgba(247,244,237,.88));
  box-shadow: 0 28px 90px rgba(32,39,53,.09);
}
.editorial-hero:before,
.pair-hero:before,
.services-hero:before {
  content: "";
  position: absolute;
  width: 320px;
  height: 320px;
  right: -120px;
  top: -100px;
  border-radius: 50%;
  background: rgba(47,143,131,.12);
  filter: blur(1px);
}
.editorial-hero h1,
.pair-hero h1,
.services-hero h1 {
  margin-bottom: 24px;
  font-size: clamp(3rem, 5vw, 5.15rem);
  line-height: 1.01;
  letter-spacing: -.064em;
}
.editorial-hero p,
.pair-hero p,
.services-hero p { max-width: 680px; font-size: 1.05rem; }
.atlas-board {
  aspect-ratio: 1;
  width: min(100%, 500px);
  justify-self: end;
  border-radius: 28px;
  background: url('/assets/personality-atlas.png') center / cover no-repeat;
  box-shadow: 0 32px 70px rgba(66,48,77,.17);
  transform: rotate(1.2deg);
}
.content-intro { max-width: 760px; margin: 60px 0 26px; }
.content-intro h2 { margin-bottom: 10px; font-size: clamp(2rem, 4vw, 3.6rem); }
.type-catalog {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 14px;
}
.type-tile {
  --role-color: var(--analyst);
  display: grid;
  grid-template-columns: 170px minmax(0, 1fr);
  gap: 22px;
  min-height: 218px;
  padding: 18px;
  align-items: center;
  border: 1px solid var(--soft-line);
  border-radius: 20px;
  background: var(--surface);
  box-shadow: 0 12px 34px rgba(32,39,53,.06);
  transition: transform .24s ease, box-shadow .24s ease, border-color .24s ease;
}
.type-tile:hover {
  transform: translateY(-4px);
  border-color: color-mix(in srgb, var(--role-color), white 44%);
  box-shadow: 0 22px 52px rgba(32,39,53,.11);
}
.type-tile.diplomats { --role-color: var(--diplomat); }
.type-tile.sentinels { --role-color: var(--sentinel); }
.type-tile.explorers { --role-color: var(--explorer); }
.type-tile > div:last-child { min-width: 0; }
.type-tile span { color: var(--role-color); font-size: .78rem; font-weight: 950; letter-spacing: .16em; }
.type-tile h3 { margin: 8px 0; font-size: 1.55rem; }
.type-tile p { margin-bottom: 14px; }
.type-tile b { color: var(--navy); font-size: .84rem; }
.type-tile b i { display: inline-block; transition: transform .2s ease; }
.type-tile:hover b i { transform: translateX(4px); }
.atlas-portrait {
  width: 100%;
  aspect-ratio: 1;
  overflow: hidden;
  border-radius: 18px;
  background-image: url('/assets/personality-atlas.png');
  background-size: 400% 400%;
  background-position: var(--atlas-x) var(--atlas-y);
  background-repeat: no-repeat;
  box-shadow: inset 0 0 0 1px rgba(32,39,53,.07);
}
.persona-card:before, .persona-card:after { display: none; }
.persona-card .atlas-small {
  position: absolute;
  right: 8px;
  bottom: 8px;
  width: 72px;
  border-radius: 12px;
}
.persona-card { display: block; transition: background .2s ease; }
.persona-card:hover { transform: none; box-shadow: none; background: color-mix(in srgb, var(--role-color), white 92%); }
.service-banner {
  display: grid;
  grid-template-columns: 1fr auto;
  gap: 24px;
  margin: 76px 0 10px;
  padding: clamp(28px, 5vw, 54px);
  align-items: end;
  border-radius: 22px;
  color: white;
  background: linear-gradient(125deg, #23343f, #2f7168 65%, #44998c);
  box-shadow: 0 22px 60px rgba(31,111,102,.2);
}
.service-banner p { max-width: 720px; color: rgba(255,255,255,.76); }
.service-banner .eyebrow { color: #bce6de; }
.service-banner a { padding: 12px 16px; border: 1px solid rgba(255,255,255,.24); border-radius: 12px; background: rgba(255,255,255,.1); }

/* Type editorial pages */
.type-page { --role-color: var(--analyst); --role-soft: var(--analyst-soft); }
.type-page.diplomats { --role-color: var(--diplomat); --role-soft: var(--diplomat-soft); }
.type-page.sentinels { --role-color: var(--sentinel); --role-soft: var(--sentinel-soft); }
.type-page.explorers { --role-color: var(--explorer); --role-soft: var(--explorer-soft); }
.type-hero {
  display: grid;
  grid-template-columns: minmax(0, 1.2fr) minmax(300px, .8fr);
  gap: 48px;
  min-height: 570px;
  margin: 10px 0 0;
  padding: clamp(34px, 7vw, 80px);
  align-items: center;
  overflow: hidden;
  border-radius: 24px 24px 0 0;
  background: linear-gradient(135deg, color-mix(in srgb, var(--role-soft), white 18%), #fffdf8 70%);
  border: 1px solid color-mix(in srgb, var(--role-color), white 68%);
}
.type-hero-copy { position: relative; z-index: 1; }
.type-hero .eyebrow { color: color-mix(in srgb, var(--role-color), #18222d 24%); }
.type-hero h1 { margin: 0 0 22px; font-size: clamp(4rem, 10vw, 8.8rem); line-height: .82; letter-spacing: -.09em; }
.type-hero h1 span { display: block; margin-top: 18px; font-size: .34em; letter-spacing: -.04em; color: var(--role-color); }
.hero-lead { max-width: 680px; font-size: 1.08rem; }
.type-character { align-self: end; text-align: center; }
.type-character span { display: inline-block; margin-top: 12px; color: var(--muted); font-size: .8rem; font-weight: 800; }
.atlas-hero { width: min(100%, 430px); border-radius: 32px; box-shadow: 0 34px 70px color-mix(in srgb, var(--role-color), transparent 76%); animation: character-rise .52s ease-out both; }
.trait-letter-row { display: flex; gap: 8px; flex-wrap: wrap; margin-top: 28px; }
.trait-letter-row span { display: flex; gap: 7px; padding: 8px 11px; align-items: center; border: 1px solid color-mix(in srgb, var(--role-color), white 68%); border-radius: 10px; color: var(--muted); background: rgba(255,255,255,.7); font-size: .78rem; }
.trait-letter-row b { color: var(--role-color); font-size: 1rem; }
.topic-nav {
  position: sticky;
  top: 80px;
  z-index: 4;
  display: flex;
  gap: 4px;
  padding: 10px;
  overflow-x: auto;
  border: 1px solid var(--soft-line);
  border-top: 0;
  border-radius: 0 0 18px 18px;
  background: rgba(255,253,248,.91);
  backdrop-filter: blur(18px);
  scrollbar-width: none;
}
.topic-nav a { flex: 0 0 auto; padding: 9px 12px; border-radius: 10px; color: var(--muted); font-size: .82rem; font-weight: 850; }
.topic-nav a.active, .topic-nav a:hover { color: var(--role-color); background: var(--role-soft); transform: none; box-shadow: none; }
.story-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 14px; margin-top: 28px; }
.story-card {
  position: relative;
  padding: clamp(24px, 4vw, 42px);
  overflow: hidden;
  border: 1px solid var(--soft-line);
  border-radius: 18px;
  background: var(--surface);
  box-shadow: 0 14px 42px rgba(32,39,53,.055);
  animation: section-in .48s ease both;
}
.story-card:nth-child(2) { animation-delay: 60ms; }
.story-card:nth-child(3) { animation-delay: 120ms; }
.story-card:nth-child(4) { animation-delay: 180ms; }
.story-card.wide, .story-lead { grid-column: 1 / -1; }
.story-lead { display: grid; grid-template-columns: 1fr 1fr; gap: 20px 42px; background: linear-gradient(135deg, var(--surface), var(--role-soft)); }
.story-lead .eyebrow, .story-lead h2 { grid-column: 1; }
.story-lead p { grid-column: 1; }
.story-lead blockquote { grid-column: 2; grid-row: 1 / 4; align-self: center; margin: 0; padding: 28px; border-left: 4px solid var(--role-color); color: var(--navy); font-size: clamp(1.3rem, 3vw, 2.2rem); font-weight: 850; line-height: 1.2; }
.card-index { position: absolute; top: 18px; right: 22px; color: var(--role-color); font-size: 3rem; font-weight: 950; opacity: .13; }
.clean-list { display: grid; gap: 12px; margin: 0; padding: 0; list-style: none; }
.clean-list li { position: relative; padding-left: 22px; color: var(--muted); line-height: 1.6; }
.clean-list li:before { content: ""; position: absolute; left: 0; top: .68em; width: 8px; height: 8px; border-radius: 50%; background: var(--role-color); }
.narrative-columns { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; }
.narrative-columns > div { padding: 20px; border-radius: 14px; background: #f8f6f0; }
.narrative-columns h3 { color: var(--role-color); }
.domain-grid { margin: 76px 0 20px; }
.domain-links { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 12px; }
.domain-links a { position: relative; min-height: 250px; padding: 24px; border: 1px solid var(--soft-line); border-radius: 18px; background: var(--surface); transition: transform .22s ease, box-shadow .22s ease; }
.domain-links a:hover { transform: translateY(-3px); box-shadow: 0 18px 42px rgba(32,39,53,.09); }
.domain-links i { display: grid; width: 38px; height: 38px; place-items: center; margin-bottom: 30px; border-radius: 12px; color: white; background: var(--role-color); font-style: normal; }
.domain-links span { color: var(--role-color); font-size: .75rem; font-weight: 900; letter-spacing: .14em; }
.domain-links h3 { margin: 7px 0; }
.domain-links b { position: absolute; left: 24px; bottom: 20px; font-size: .82rem; }
.topic-story { margin: 34px 0; }
.topic-story > header { max-width: 780px; padding: 30px 0; }
.topic-story > header h2 { font-size: clamp(2.4rem, 5vw, 4.6rem); }
.topic-sections { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); border-top: 1px solid var(--soft-line); border-left: 1px solid var(--soft-line); }
.topic-sections article { position: relative; min-height: 230px; padding: clamp(24px, 4vw, 40px); border-right: 1px solid var(--soft-line); border-bottom: 1px solid var(--soft-line); background: rgba(255,253,248,.86); }
.topic-sections article > span { color: var(--role-color); font-size: .78rem; font-weight: 950; letter-spacing: .14em; }
.topic-sections h3 { margin-top: 42px; font-size: 1.5rem; }
.action-panel { display: grid; grid-template-columns: 1fr auto; gap: 24px; margin-top: 18px; padding: 32px; align-items: end; border-radius: 18px; background: var(--navy); }
.action-panel h2, .action-panel p { color: white; }
.action-panel p { color: rgba(255,255,255,.68); }
.action-panel .eyebrow { color: color-mix(in srgb, var(--role-color), white 42%); }
.action-panel a { padding: 12px 16px; border-radius: 12px; color: white; background: var(--role-color); }
.pair-strip { margin: 74px 0 10px; padding: clamp(28px, 5vw, 48px); border: 1px solid var(--soft-line); border-radius: 20px; background: linear-gradient(135deg, #fff, var(--role-soft)); }
.pair-strip > div:first-child { max-width: 730px; }
.pair-chips { display: flex; gap: 7px; flex-wrap: wrap; margin-top: 20px; }
.pair-chips a { padding: 8px 10px; border: 1px solid color-mix(in srgb, var(--role-color), white 68%); border-radius: 9px; color: var(--role-color); background: rgba(255,255,255,.68); font-size: .78rem; font-weight: 850; }

/* Compatibility pages */
.pair-hero { min-height: 500px; background: linear-gradient(135deg, #f4ece0, #e7f3ef); }
.orbit-demo { display: flex; align-items: center; justify-content: center; gap: 16px; aspect-ratio: 1; max-width: 400px; border-radius: 50%; background: radial-gradient(circle, rgba(255,255,255,.94) 0 36%, rgba(47,143,131,.12) 37% 52%, transparent 53%); }
.orbit-demo span { display: grid; width: 100px; height: 100px; place-items: center; border-radius: 50%; color: white; background: var(--teal-dark); font-weight: 900; box-shadow: 0 16px 40px rgba(31,111,102,.22); }
.orbit-demo span:last-child { background: var(--analyst); }
.orbit-demo i { color: var(--muted); font-size: 1.5rem; font-style: normal; }
.pair-builder { margin: 18px 0 60px; padding: clamp(24px, 5vw, 44px); border: 1px solid var(--soft-line); border-radius: 20px; background: var(--surface); }
.pair-builder form { display: grid; grid-template-columns: 1fr auto 1fr auto; gap: 14px; align-items: end; margin-top: 26px; }
.pair-builder label { display: grid; gap: 8px; color: var(--muted); font-size: .82rem; font-weight: 850; }
.pair-builder select { width: 100%; min-height: 48px; padding: 0 14px; border: 1px solid var(--soft-line); border-radius: 12px; color: var(--navy); background: white; font: inherit; font-weight: 900; }
.pair-builder form > span { padding-bottom: 12px; color: var(--muted); }
.featured-pairs { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 12px; }
.featured-pairs a { display: grid; min-height: 160px; padding: 22px; border: 1px solid var(--soft-line); border-radius: 16px; background: var(--surface); }
.featured-pairs b { font-size: 1.35rem; }
.featured-pairs span { margin-top: 8px; color: var(--muted); }
.featured-pairs i { align-self: end; color: var(--teal-dark); font-style: normal; font-weight: 850; }
.pair-report-hero { display: grid; grid-template-columns: minmax(200px, .7fr) minmax(320px, 1fr) minmax(200px, .7fr); gap: 18px; min-height: 480px; margin-top: 10px; padding: clamp(24px, 5vw, 54px); align-items: center; overflow: hidden; border: 1px solid var(--soft-line); border-radius: 24px; background: linear-gradient(135deg, #f7efe4, #edf4ee); }
.pair-character { --role-color: var(--analyst); text-align: center; }
.pair-character.diplomats { --role-color: var(--diplomat); }
.pair-character.sentinels { --role-color: var(--sentinel); }
.pair-character.explorers { --role-color: var(--explorer); }
.pair-character .atlas-portrait { border-radius: 50%; border: 6px solid rgba(255,255,255,.72); box-shadow: 0 22px 55px color-mix(in srgb, var(--role-color), transparent 76%); }
.pair-character span { display: block; margin-top: 15px; color: var(--role-color); font-weight: 950; letter-spacing: .14em; }
.pair-character h2 { margin-top: 5px; font-size: 1.25rem; }
.pair-score { text-align: center; }
.pair-score h1 { font-size: clamp(2.8rem, 7vw, 5.5rem); line-height: .9; }
.pair-score h1 i { color: var(--muted); font-style: normal; font-weight: 500; }
.pair-score > strong { display: block; color: var(--teal-dark); font-size: clamp(4.6rem, 9vw, 7.8rem); line-height: .8; letter-spacing: -.08em; }
.pair-score > span { display: block; margin-top: 12px; color: var(--muted); font-size: .78rem; font-weight: 850; letter-spacing: .14em; }
.pair-summary { max-width: 870px; margin: 46px auto; text-align: center; }
.pair-summary h2 { font-size: clamp(2rem, 4.5vw, 3.8rem); }
.pair-summary p { font-size: 1.08rem; }
.pair-metrics { display: grid; gap: 12px; }
.pair-metric { padding: 24px; border: 1px solid var(--soft-line); border-radius: 16px; background: var(--surface); }
.pair-metric > div { display: grid; grid-template-columns: 1fr auto 64px; gap: 12px; align-items: center; }
.pair-metric b { font-size: 1.08rem; }
.pair-metric span { color: var(--muted); font-size: .8rem; }
.pair-metric strong { text-align: right; color: var(--teal-dark); font-size: 1.7rem; }
.pair-metric > i { display: block; height: 8px; margin-top: 12px; overflow: hidden; border-radius: 999px; background: #ece6da; }
.pair-metric > i u { display: block; height: 100%; border-radius: inherit; background: linear-gradient(90deg, var(--analyst), var(--teal)); }
.pair-metric p { margin: 12px 0 0; }
.scenario-section { margin: 72px 0 20px; }
.scenario-section > header { max-width: 780px; }
.scenario-grid { display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); gap: 10px; margin-top: 24px; }
.scenario-grid article { min-height: 220px; padding: 20px; border-radius: 16px; background: var(--navy); }
.scenario-grid strong { color: #8ed8cb; font-size: 2.8rem; }
.scenario-grid h3 { margin: 18px 0 8px; color: white; }
.scenario-grid p { color: rgba(255,255,255,.63); font-size: .85rem; }
.scenario-grid span { display: block; margin-top: 20px; color: #f2c873; font-size: .76rem; font-weight: 850; }
.repair-card { display: grid; grid-template-columns: 1.2fr .8fr; gap: 28px; margin: 18px 0; padding: clamp(28px, 5vw, 54px); border-radius: 20px; background: linear-gradient(135deg, #efe5f3, #e4f2ed); }
.repair-card aside { padding: 24px; border-radius: 16px; background: rgba(255,255,255,.72); }
.repair-card aside h3 { color: var(--teal-dark); }

/* Services and theory */
.services-hero aside { position: relative; z-index: 1; padding: 28px; border: 1px solid rgba(255,255,255,.5); border-radius: 18px; background: rgba(255,255,255,.68); box-shadow: 0 24px 60px rgba(32,39,53,.08); }
.services-hero aside span { color: var(--muted); font-size: .8rem; font-weight: 850; }
.services-hero aside strong { display: block; margin: 14px 0; color: var(--teal-dark); font-size: 2.2rem; }
.service-tabs { position: sticky; top: 80px; z-index: 3; display: flex; gap: 8px; padding: 10px; border: 1px solid var(--soft-line); border-radius: 16px; background: rgba(255,253,248,.9); backdrop-filter: blur(16px); }
.service-tabs a { padding: 10px 14px; border-radius: 10px; color: var(--muted); font-size: .85rem; font-weight: 850; }
.service-tabs a:hover { color: var(--teal-dark); background: #e6f2ef; transform: none; box-shadow: none; }
.service-detail { margin-top: 52px; }
.service-detail > header { max-width: 720px; }
.service-detail > header h2 { font-size: clamp(2.4rem, 5vw, 4.5rem); }
.service-detail > div { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 12px; margin-top: 26px; }
.service-detail article { display: flex; min-height: 260px; padding: 24px; flex-direction: column; border: 1px solid var(--soft-line); border-radius: 18px; background: var(--surface); }
.service-detail article > span { color: var(--teal-dark); font-size: .78rem; font-weight: 950; letter-spacing: .14em; }
.service-detail article h3 { margin-top: 36px; font-size: 1.4rem; }
.service-detail article a { margin-top: auto; color: var(--teal-dark); font-size: .82rem; font-weight: 850; }
.theory-hero { min-height: 500px; background: linear-gradient(135deg, #f1e8f4, #e5f2ef); }
.theory-compass { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; transform: rotate(2deg); }
.theory-compass span { display: grid; aspect-ratio: 1; place-items: center; border-radius: 22px; color: white; background: var(--navy); font-size: clamp(1.4rem, 4vw, 2.5rem); font-weight: 950; box-shadow: 0 18px 42px rgba(32,39,53,.14); }
.theory-compass span:nth-child(2) { background: var(--analyst); }
.theory-compass span:nth-child(3) { background: var(--diplomat); }
.theory-compass span:nth-child(4) { background: var(--explorer); }
.theory-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; }
.theory-grid article { padding: 30px; border: 1px solid var(--soft-line); border-radius: 18px; background: var(--surface); }
.theory-grid b { color: var(--teal-dark); font-size: 2.8rem; opacity: .28; }
.theory-grid h2 { margin-top: 22px; }
.np-explainer { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; margin-top: 70px; }
.np-explainer > div, .np-explainer article, .np-explainer blockquote { margin: 0; padding: 30px; border-radius: 18px; }
.np-explainer > div { grid-column: 1 / -1; color: white; background: var(--navy); }
.np-explainer > div h2 { max-width: 760px; color: white; font-size: clamp(2.2rem, 5vw, 4rem); }
.np-explainer article { border: 1px solid var(--soft-line); background: var(--surface); }
.np-explainer blockquote { grid-column: 1 / -1; color: #5d4c20; background: var(--explorer-soft); font-size: 1.25rem; font-weight: 800; line-height: 1.6; }

@keyframes character-rise {
  from { opacity: 0; transform: translateY(18px) scale(.98); }
  to { opacity: 1; transform: translateY(0) scale(1); }
}
@keyframes section-in {
  from { opacity: 0; transform: translateY(10px); }
  to { opacity: 1; transform: translateY(0); }
}
@media (prefers-reduced-motion: reduce) {
  *, *:before, *:after { scroll-behavior: auto !important; animation-duration: .01ms !important; animation-iteration-count: 1 !important; transition-duration: .01ms !important; }
}
@media (max-width: 1020px) {
  .topbar { border-radius: 18px; }
  .topbar nav { gap: 2px; }
  .topbar nav a { padding: 7px 8px; font-size: 12px; }
  .editorial-hero, .pair-hero, .services-hero, .type-hero { grid-template-columns: 1fr 360px; padding: 40px; }
  .editorial-hero h1, .pair-hero h1, .services-hero h1 { font-size: clamp(2.8rem, 6.4vw, 4.6rem); }
  .type-catalog { grid-template-columns: 1fr; }
  .scenario-grid { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  .scenario-grid article:nth-child(n+4) { min-height: 190px; }
}
@media (max-width: 800px) {
  .topbar { position: static; }
  .topbar nav { width: 100%; overflow-x: auto; flex-direction: row; scrollbar-width: none; }
  .editorial-hero, .pair-hero, .services-hero, .type-hero, .pair-report-hero { grid-template-columns: 1fr; min-height: auto; }
  .atlas-board { justify-self: center; }
  .atlas-hero { max-width: 360px; margin: 0 auto; }
  .topic-nav, .service-tabs { top: 8px; }
  .domain-links, .featured-pairs, .service-detail > div { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .story-lead { grid-template-columns: 1fr; }
  .story-lead .eyebrow, .story-lead h2, .story-lead p, .story-lead blockquote { grid-column: 1; grid-row: auto; }
  .topic-sections { grid-template-columns: 1fr; }
  .pair-builder form { grid-template-columns: 1fr; align-items: stretch; }
  .pair-builder form > span { display: none; }
  .pair-character { max-width: 260px; margin: 0 auto; }
  .pair-score { grid-row: 1; }
  .repair-card { grid-template-columns: 1fr; }
  .scenario-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); }
}
@media (max-width: 600px) {
  .editorial-hero, .pair-hero, .services-hero, .type-hero, .pair-report-hero { padding: 25px 19px; border-radius: 18px; }
  .editorial-hero h1, .pair-hero h1, .services-hero h1 { font-size: clamp(2.55rem, 13vw, 4rem); }
  .type-hero h1 { font-size: clamp(4rem, 22vw, 6rem); }
  .type-tile { grid-template-columns: 110px minmax(0, 1fr); min-height: 170px; gap: 14px; padding: 12px; }
  .type-tile h3 { font-size: 1.2rem; }
  .type-tile p { font-size: .82rem; }
  .service-banner, .action-panel { grid-template-columns: 1fr; align-items: start; }
  .story-grid, .narrative-columns, .domain-links, .featured-pairs, .service-detail > div, .theory-grid, .np-explainer { grid-template-columns: 1fr; }
  .story-card { grid-column: auto; }
  .domain-links a { min-height: 220px; }
  .scenario-grid { grid-template-columns: 1fr; }
  .scenario-grid article { min-height: 180px; }
  .pair-metric > div { grid-template-columns: 1fr auto; }
  .pair-metric span { display: none; }
  .repair-card, .pair-strip { padding: 24px 18px; }
  .theory-compass { max-width: 330px; margin: 0 auto; }
  .np-explainer > div, .np-explainer article, .np-explainer blockquote { grid-column: 1; }
}
@media (max-width: 800px) {
  .topbar {
    position: sticky;
    top: 6px;
    min-height: 52px;
    margin: 6px 8px 0;
    padding: 7px 9px;
    flex-direction: row;
    align-items: center;
    gap: 7px;
    overflow: hidden;
    border-radius: 15px;
  }
  .brand {
    display: flex;
    flex: 0 0 auto;
    align-items: center;
    font-size: 0;
  }
  .brand img { width: 34px; height: 34px; margin: 0; }
  .brand b { display: none; }
  .topbar nav {
    display: flex;
    width: auto;
    min-width: 0;
    flex: 1 1 auto;
    flex-direction: row;
    align-items: center;
    gap: 2px;
    overflow-x: auto;
    overscroll-behavior-x: contain;
  }
  .topbar nav a {
    min-height: 34px;
    display: inline-flex;
    flex: 0 0 auto;
    padding: 7px 9px;
    align-items: center;
    font-size: 11px;
  }
  .topbar nav .nav-cta { display: none; }
  main { padding: 12px 10px 44px; }
  .hero-copy { padding: 26px 20px; }
  .hero-copy h1 { font-size: clamp(2.25rem, 10.5vw, 2.9rem); }
  .hero-panel { padding: 18px; }
  .hero-panel strong { font-size: 3.7rem; }
  .chip-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .chip-grid b { min-width: 0; padding: 10px; font-size: 12px; }
  .length-options { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .length-option { min-height: 138px; padding: 13px; }
  .length-option > span { font-size: 1.85rem; }
  .length-option > small { padding-right: 0; font-size: 11px; }
  .scale-guide { grid-template-columns: 1fr; }
  .question { padding: 14px 12px; }
  legend { grid-template-columns: 38px minmax(0, 1fr); align-items: start; }
  legend span { width: 31px; height: 31px; }
  legend em { grid-column: 2; white-space: normal; }
  .answer-poles { gap: 6px; }
  .choice-text { min-width: 0; min-height: 62px; padding: 9px 10px; font-size: 12.5px; }
  .scale { gap: 1px; }
  .scale label.dot-option { min-height: 62px; padding-inline: 0; }
  .scale label.dot-option small { max-width: 42px; font-size: 8.5px; }
  .scale label.dot-option.strong span { width: 32px; height: 32px; }
  .scale label.dot-option.medium span { width: 28px; height: 28px; }
  .submit-row { position: static; bottom: auto; }
}

/* Staged assessment: landing and questionnaire are separate experiences. */
.home-main { padding-top: 18px; }
.compact-hero { min-height: 470px; }
.compact-hero h1 { font-size: clamp(2.45rem, 4.35vw, 4.15rem); line-height: .98; }
.methodology-panel { justify-content: center; }
.methodology-panel > span { color: var(--teal-dark); font-size: 11px; font-weight: 950; letter-spacing: .12em; }
.methodology-panel > strong { margin-top: 10px; }
.methodology-panel > p { color: var(--muted); font-weight: 750; line-height: 1.65; }
.focused-picker {
  margin: 22px 0 14px;
  padding: 22px;
  border: 1px solid var(--line);
  border-radius: 20px;
  background: rgba(255,255,255,.78);
  box-shadow: 0 20px 60px rgba(31,38,51,.07);
}
.focused-picker .compact-head { padding: 0 0 12px; border: 0; background: transparent; box-shadow: none; }
.focused-picker .length-option { transition: transform .18s ease, border-color .18s ease, box-shadow .18s ease; }
.focused-picker .length-option:hover { transform: translateY(-3px); border-color: rgba(47,143,131,.5); }
.stage-explainer {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 10px;
  margin-top: 14px;
}
.stage-explainer article {
  min-width: 0;
  display: grid;
  grid-template-columns: auto minmax(0, 1fr);
  gap: 12px;
  padding: 18px;
  border: 1px solid var(--line);
  border-radius: 16px;
  background: rgba(255,255,255,.72);
}
.stage-explainer article > span { color: rgba(47,143,131,.42); font-size: 1.35rem; font-weight: 950; }
.stage-explainer b { display: block; margin-bottom: 6px; font-size: .92rem; }
.stage-explainer p { margin: 0; color: var(--muted); font-size: .78rem; line-height: 1.55; }

.assessment-main { max-width: 960px; min-height: calc(100svh - 94px); padding: 18px 18px 34px; }
.assessment-shell {
  min-height: calc(100svh - 128px);
  display: flex;
  flex-direction: column;
  overflow: hidden;
  border: 1px solid var(--line);
  border-radius: 22px;
  background: rgba(255,255,255,.94);
  box-shadow: 0 28px 90px rgba(31,38,51,.12);
}
.assessment-header {
  min-height: 66px;
  display: grid;
  grid-template-columns: minmax(120px, 1fr) auto minmax(120px, 1fr);
  align-items: center;
  gap: 14px;
  padding: 12px 20px;
  border-bottom: 1px solid var(--line);
}
.assessment-exit { color: var(--muted); font-size: 13px; font-weight: 850; }
.assessment-heading { display: grid; justify-items: center; line-height: 1.2; }
.assessment-heading > span { color: var(--teal-dark); font-size: 10px; font-weight: 950; letter-spacing: .09em; text-transform: uppercase; }
.assessment-heading > b { margin-top: 3px; font-size: 15px; }
.assessment-counter { justify-self: end; color: var(--muted); font-size: 13px; }
.assessment-counter b { color: var(--ink); font-size: 22px; }
.assessment-progress { height: 4px; overflow: hidden; background: #edf0ee; }
.assessment-progress > span { display: block; width: 0; height: 100%; border-radius: 999px; background: linear-gradient(90deg, var(--teal), var(--violet)); transition: width .28s ease; }
.stage-rail { display: grid; grid-auto-flow: column; grid-auto-columns: minmax(0, 1fr); padding: 13px 18px 8px; }
.stage-step {
  min-width: 0;
  display: grid;
  grid-template-columns: auto minmax(0, 1fr);
  gap: 1px 8px;
  align-items: center;
  padding: 7px 10px;
  border-bottom: 2px solid #e3e7e4;
  color: #98a09d;
}
.stage-step > span { grid-row: 1 / 3; font-size: 11px; font-weight: 950; }
.stage-step > b { overflow: hidden; font-size: 11px; text-overflow: ellipsis; white-space: nowrap; }
.stage-step > small { font-size: 9px; }
.stage-step.active { border-color: var(--teal); color: var(--teal-dark); background: linear-gradient(180deg, transparent, rgba(47,143,131,.06)); }
.stage-step.done { border-color: rgba(47,143,131,.4); color: #67928b; }
.stage-context { padding: 5px 22px 8px; color: var(--muted); font-size: 12px; text-align: center; }
.assessment-memory-note { margin:0 22px 8px; padding:7px 10px; color:#29675e; background:#e8f4f1; font-size:11px; font-weight:800; text-align:center; }
.assessment-form { flex: 1; display: flex; flex-direction: column; min-height: 0; }
.assessment-question.question {
  flex: 1;
  display: none;
  width: auto;
  min-width: 0;
  margin: 0 18px;
  padding: clamp(18px, 3.4vw, 34px);
  border: 0;
  border-radius: 18px;
  background: #fbfcfa;
  box-shadow: inset 0 0 0 1px rgba(31,38,51,.08);
}
.assessment-question.question.active { display: block; animation: assessment-in .24s ease both; }
@keyframes assessment-in { from { opacity: 0; transform: translateY(7px); } to { opacity: 1; transform: none; } }
.assessment-question legend {
  width: 100%;
  display: grid;
  grid-template-columns: auto minmax(0, 1fr);
  gap: 2px 12px;
  align-items: center;
  padding: 0;
}
.assessment-question legend > span {
  grid-row: 1 / 3;
  width: auto;
  height: auto;
  padding: 7px 9px;
  border-radius: 999px;
  color: var(--teal-dark);
  background: #e5f3f0;
  font-size: 10px;
}
.assessment-question legend > em { grid-column: 2; color: var(--muted); font-size: 11px; font-style: normal; white-space: normal; }
.assessment-question legend > b { grid-column: 2; font-size: clamp(1.15rem, 2.4vw, 1.55rem); line-height: 1.25; }
.assessment-question .choice-grid { gap: 18px; margin-top: 22px; }
.assessment-question .answer-poles { grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr); gap: 12px; align-items: stretch; }
.assessment-question .choice-text {
  min-height: 112px;
  display: grid;
  grid-template-columns: auto minmax(0, 1fr);
  gap: 12px;
  align-items: center;
  padding: 18px;
  border-color: rgba(31,38,51,.12);
  background: #fff;
  font-size: 14px;
}
.assessment-question .choice-text > span {
  width: 32px;
  height: 32px;
  display: grid;
  place-items: center;
  margin: 0;
  border-radius: 10px;
  color: #fff;
  background: var(--analyst);
  font-size: 13px;
}
.assessment-question .right-pole > span { color: #fff; background: var(--teal); }
.assessment-question .choice-text p { color: #343c48; font-size: 14px; font-weight: 720; line-height: 1.62; }
.choice-divider { display: grid; place-items: center; color: #9aa29f; }
.choice-divider span { font-size: 10px; font-weight: 900; letter-spacing: .06em; writing-mode: vertical-rl; }
.assessment-question .scale-wrap { width: min(100%, 620px); }
.assessment-question .scale-caption { display: grid; grid-template-columns: 1fr 1fr 1fr; margin-top: 3px; color: var(--muted); font-size: 9px; }
.assessment-question .scale-caption span:nth-child(2) { text-align: center; }
.assessment-question .scale-caption span:last-child { text-align: right; }
.assessment-help { display: flex; justify-content: center; gap: 8px; padding: 10px 18px 0; color: var(--muted); font-size: 10px; text-align: center; }
.assessment-help b { color: #626c78; }
.assessment-actions {
  display: grid;
  grid-template-columns: 120px minmax(0, 1fr) 150px;
  gap: 12px;
  align-items: center;
  padding: 12px 18px 16px;
}
.assessment-actions button { min-height: 44px; border-radius: 12px; font-size: 13px; font-weight: 900; cursor: pointer; }
.assessment-actions button:disabled { opacity: .38; cursor: not-allowed; }
.secondary-action { border: 1px solid var(--line); color: var(--ink); background: #fff; }
.assessment-actions > p { margin: 0; color: var(--muted); font-size: 11px; text-align: center; }
.assessment-actions #submit-assessment { grid-column: 3; }

/* Native-app presentation: the Android shell identifies itself through its
   user agent, while the assessment flow uses the same immersive paging model
   in browsers for responsive QA. */
.app-only, .app-topbar, .app-tabbar { display: none; }
html.native-app body {
  --android-bottom-inset: 0px;
  --app-line: #d8e2df;
  --app-surface: #ffffff;
  --app-shadow: 0 8px 22px rgba(28,68,63,.09);
  background: #f7f8f6;
  overscroll-behavior-y: none;
  -webkit-tap-highlight-color: transparent;
}
html.native-app,
html.native-app body { width: 100%; height: 100%; overflow: hidden; }
html.native-app .topbar { display: none; }
html.native-app .app-only { display: block; }
html.native-app .app-topbar {
  position: sticky;
  z-index: 40;
  top: 0;
  height: 62px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 8px 18px;
  background: rgba(247,248,246,.96);
  box-shadow: 0 1px 0 var(--app-line);
  backdrop-filter: blur(18px);
}
.app-brand { display: flex; align-items: center; gap: 10px; }
.app-brand img { width: 36px; height: 36px; }
.app-brand span { display: grid; line-height: 1.05; }
.app-brand b { font-size: 17px; letter-spacing: -.02em; }
.app-brand small { margin-top: 4px; color: #7c8582; font-size: 9px; font-weight: 750; letter-spacing: .08em; }
.app-info {
  width: 34px;
  height: 34px;
  display: grid;
  place-items: center;
  border: 1px solid #d2e2de;
  border-radius: 10px;
  color: var(--teal-dark);
  background: #e5efec;
  font-family: Georgia, serif;
  font-size: 17px;
  font-weight: 800;
}
html.native-app main:not(.assessment-main) {
  height: calc(100svh - 62px - 68px - var(--android-bottom-inset));
  min-height: 0;
  padding-top: 8px;
  padding-bottom: 10px;
  overflow-x: hidden;
  overflow-y: auto;
  overscroll-behavior-y: contain;
  scrollbar-width: none;
  animation: app-screen-in .22s cubic-bezier(.2,.75,.25,1) both;
}
html.native-app main:not(.assessment-main)::-webkit-scrollbar,
html.native-app .app-screen::-webkit-scrollbar { display: none; }
html.native-app .app-paged-main {
  display: grid;
  grid-template-rows: 46px minmax(0, 1fr);
  padding-right: 0;
  padding-left: 0;
  padding-top: 0;
  padding-bottom: 0;
  overflow: hidden;
}
html.native-app .app-paged-main.has-route-tabs { grid-template-rows: 44px 46px minmax(0, 1fr); }
html.native-app .app-paged-main > .topic-nav,
html.native-app .app-paged-main > .service-tabs {
  position: static;
  min-width: 0;
  display: flex;
  gap: 2px;
  align-items: center;
  margin: 0;
  padding: 4px 10px;
  overflow-x: auto;
  border: 0;
  border-bottom: 1px solid var(--app-line);
  border-radius: 0;
  background: #f3f6f4;
  box-shadow: none;
  scrollbar-width: none;
}
html.native-app .app-paged-main > .topic-nav a,
html.native-app .app-paged-main > .service-tabs a {
  flex: 0 0 auto;
  padding: 7px 10px;
  border-radius: 7px;
  font-size: 11px;
}
.app-local-tabs {
  min-width: 0;
  display: flex;
  gap: 22px;
  align-items: end;
  padding: 0 4px;
  overflow-x: auto;
  border-bottom: 1px solid var(--app-line);
  scrollbar-width: none;
}
.app-local-tabs::-webkit-scrollbar { display: none; }
.app-local-tabs button {
  position: relative;
  min-width: max-content;
  min-height: 45px;
  padding: 0 1px 11px;
  border: 0;
  border-radius: 0;
  color: #7b8582;
  background: transparent;
  box-shadow: none;
  font-size: 12px;
  font-weight: 800;
}
.app-local-tabs button.active { color: var(--teal-dark); }
.app-local-tabs button.active:after {
  content: "";
  position: absolute;
  right: 0;
  bottom: -1px;
  left: 0;
  height: 3px;
  background: linear-gradient(90deg, var(--teal), #4aa99e);
}
html.native-app .app-screen-deck {
  min-width: 0;
  min-height: 0;
  overflow: hidden;
  background: var(--app-surface);
  box-shadow: inset 0 1px 0 var(--app-line);
}
html.native-app .app-screen {
  min-width: 0;
  min-height: 0;
  height: 100%;
  overflow-x: hidden;
  overflow-y: auto;
  overscroll-behavior-y: contain;
  padding: 0 16px 14px;
  background: var(--app-surface);
  scrollbar-width: none;
}
html.native-app .app-screen:not(.active) { display: none !important; }
html.native-app .app-screen.page-forward { animation: app-subpage-forward .22s cubic-bezier(.2,.75,.25,1) both; }
html.native-app .app-screen.page-back { animation: app-subpage-back .22s cubic-bezier(.2,.75,.25,1) both; }
@keyframes app-subpage-forward {
  from { opacity: 0; transform: translateX(26px); }
  to { opacity: 1; transform: none; }
}
@keyframes app-subpage-back {
  from { opacity: 0; transform: translateX(-26px); }
  to { opacity: 1; transform: none; }
}
html.native-app .app-screen > * { max-width: none; margin: 0; }
html.native-app .app-screen :is(
  .editorial-hero, .pair-hero, .services-hero, .type-hero, .pair-report-hero,
  .report-hero, .report-shell, .report-content, .card, .type-card, .story-card,
  .pair-summary, .pair-metrics, .scenario-section, .repair-card, .pair-strip,
  .service-detail, .theory-grid article, .np-explainer, .content-intro,
  .pair-builder, .service-banner
) {
  border: 0;
  border-radius: 0;
  box-shadow: none;
}
html.native-app .app-screen > :is(
  .editorial-hero, .pair-hero, .services-hero, .type-hero, .pair-report-hero,
  .report-hero, .card, .story-card, .pair-summary, .pair-metrics,
  .scenario-section, .repair-card, .pair-strip, .service-detail,
  .np-explainer, .pair-builder, .service-banner
) { min-height: 100%; padding: 22px 4px; background: transparent; }
html.native-app .app-screen .type-catalog,
html.native-app .app-screen .featured-pairs,
html.native-app .app-screen .domain-links,
html.native-app .app-screen .scenario-grid {
  display: block;
  margin: 0;
}
html.native-app .app-screen :is(.type-tile, .featured-pairs a, .domain-links a, .scenario-grid article) {
  width: 100%;
  min-height: 0;
  margin: 0;
  padding: 13px 4px;
  border: 0;
  border-bottom: 1px solid var(--app-line);
  border-radius: 0;
  background: transparent;
  box-shadow: none;
}
html.native-app .app-screen .type-tile { grid-template-columns: 82px minmax(0, 1fr); }
html.native-app .app-screen .type-tile .atlas-portrait { min-height: 96px; border-radius: 10px; }
html.native-app .app-screen .domain-links a { display: grid; min-height: 108px; }
html.native-app .app-screen .scenario-grid article { color: var(--ink); }
html.native-app .app-screen .scenario-grid :is(h3, p) { color: inherit; }
html.native-app .app-screen .scenario-grid strong { color: var(--teal-dark); font-size: 2rem; }
html.native-app .app-screen .report-grid,
html.native-app .app-screen .story-grid,
html.native-app .app-screen .topic-sections { display: contents; }
html.native-app .app-tabbar {
  position: fixed;
  z-index: 50;
  left: 0;
  right: 0;
  bottom: var(--android-bottom-inset);
  height: calc(68px + env(safe-area-inset-bottom));
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  padding: 6px 10px calc(6px + env(safe-area-inset-bottom));
  border-top: 1px solid var(--app-line);
  background: rgba(255,255,255,.97);
  backdrop-filter: blur(22px);
}
.app-tabbar a {
  position: relative;
  min-width: 0;
  display: grid;
  grid-template-rows: 30px auto;
  place-items: center;
  padding: 4px 2px 2px;
  color: #7c8582;
  line-height: 1;
}
.app-tabbar a:hover { box-shadow: none; }
.app-tabbar i { width: 25px; height: 25px; display: grid; place-items: center; font-style: normal; }
.app-tabbar svg { width: 23px; height: 23px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
.app-tabbar span { font-size: 10px; font-weight: 850; }
.app-tabbar a.active { color: var(--teal-dark); }
.app-tabbar a.active:before { content: ""; position: absolute; top: -6px; width: 24px; height: 3px; border-radius: 0 0 3px 3px; background: var(--teal); }
html.native-app button,
html.native-app .hero-actions a,
html.native-app .export-row a { border-radius: 11px; }

html.assessment-mode,
html.assessment-mode body { height: 100%; overflow: hidden; }
html.assessment-mode .topbar,
html.assessment-mode .app-topbar,
html.assessment-mode .app-tabbar { display: none; }
html.assessment-mode .assessment-main {
  width: 100%;
  max-width: none;
  height: 100svh;
  min-height: 0;
  margin: 0;
  padding: 0;
}
html.assessment-mode .assessment-shell {
  width: min(100%, 1000px);
  height: 100svh;
  min-height: 0;
  margin: 0 auto;
  border-block: 0;
  border-radius: 0;
  box-shadow: none;
}
html.assessment-mode .assessment-header { border-bottom: 0; }
html.assessment-mode .assessment-question.question { background: transparent; box-shadow: none; }
html.assessment-mode .assessment-question .choice-text { border: 0; background: #f0f3f1; }
html.assessment-mode .assessment-question.question { min-height: 0; overflow-y: auto; }
.assessment-question.question.page-forward {
  animation: page-forward .26s cubic-bezier(.2,.75,.25,1) both;
}
.assessment-question.question.page-back {
  animation: page-back .26s cubic-bezier(.2,.75,.25,1) both;
}
@keyframes page-forward {
  from { opacity: 0; transform: translateX(34px) scale(.985); }
  to { opacity: 1; transform: none; }
}
@keyframes page-back {
  from { opacity: 0; transform: translateX(-34px) scale(.985); }
  to { opacity: 1; transform: none; }
}
html:not(.native-app).app-navigating body {
  opacity: .12;
  transform: translateX(-12px);
  transition: opacity .15s ease, transform .15s ease;
}
html.native-app.app-navigating main {
  opacity: 0;
  transform: translateX(-24px);
  transition: opacity .15s ease, transform .15s ease;
}
@keyframes app-screen-in {
  from { opacity: 0; transform: translateX(22px); }
  to { opacity: 1; transform: none; }
}

@media (prefers-reduced-motion: reduce) {
  .assessment-question.question.page-forward,
  .assessment-question.question.page-back,
  html.native-app .app-screen.page-forward,
  html.native-app .app-screen.page-back { animation: none; }
}

@media (max-width: 800px) {
  .compact-hero { min-height: auto; }
  .compact-hero .hero-copy { padding: 23px 20px; }
  .compact-hero .hero-copy h1 { margin-bottom: 13px; font-size: clamp(2rem, 9vw, 2.55rem); line-height: 1.02; }
  .compact-hero .hero-copy > p:not(.eyebrow) { margin-bottom: 14px; font-size: 13px; line-height: 1.55; }
  .compact-hero .methodology-panel { display: none; }
  .compact-hero .hero-actions { margin-top: 0; }
  .focused-picker { padding: 15px; }
  .stage-explainer { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .assessment-main { min-height: calc(100svh - 80px); padding: 10px 8px 18px; }
  .assessment-shell { min-height: calc(100svh - 94px); border-radius: 18px; }
  .assessment-header { min-height: 56px; grid-template-columns: 74px 1fr 58px; padding: 9px 12px; }
  .assessment-exit span { display: none; }
  .assessment-heading > b { font-size: 13px; }
  .assessment-counter b { font-size: 18px; }
  .stage-rail { padding: 8px 8px 5px; }
  .stage-step { display: block; padding: 6px 4px; text-align: center; }
  .stage-step > span { display: none; }
  .stage-step > b { display: block; font-size: 9px; }
  .stage-step > small { display: none; }
  .stage-context { padding: 4px 14px 7px; font-size: 10px; }
  .assessment-question.question { margin: 0 8px; padding: 15px 13px; }
  .assessment-question legend { grid-template-columns: auto minmax(0, 1fr); gap: 2px 8px; }
  .assessment-question legend > b { font-size: 1.08rem; }
  .assessment-question .choice-grid { gap: 10px; margin-top: 13px; }
  .assessment-question .answer-poles { grid-template-columns: 1fr; gap: 7px; }
  .assessment-question .choice-text { min-height: 65px; padding: 10px 11px; gap: 9px; font-size: 12px; }
  .assessment-question .choice-text > span { width: 27px; height: 27px; border-radius: 8px; font-size: 11px; }
  .assessment-question .choice-text p { font-size: 12px; line-height: 1.45; }
  .choice-divider { height: 15px; }
  .choice-divider span { writing-mode: horizontal-tb; font-size: 8px; }
  .assessment-question .scale label.dot-option { min-height: 52px; grid-template-rows: 31px auto; }
  .assessment-question .scale label.dot-option small { font-size: 7.5px; }
  .assessment-help { display: none; }
  .assessment-actions { grid-template-columns: 88px minmax(0, 1fr) 108px; gap: 7px; padding: 9px 8px 11px; }
  .assessment-actions button { min-height: 40px; padding: 8px 9px; font-size: 11px; }
  .assessment-actions > p { overflow: hidden; font-size: 9px; text-overflow: ellipsis; white-space: nowrap; }
  html.assessment-mode .assessment-shell { width: 100%; border: 0; border-radius: 0; }
  html.native-app.home-mode,
  html.native-app.home-mode body { height: 100%; overflow: hidden; overscroll-behavior: none; }
  html.native-app.home-mode .home-main {
    height: calc(100svh - 62px - 68px - var(--android-bottom-inset));
    min-height: 0;
    display: grid;
    grid-template-rows: 170px minmax(0, 1fr);
    gap: 13px;
    padding: 8px 14px;
    overflow: hidden;
  }
  html.native-app .compact-hero { display: none; }
  html.native-app .app-home-intro {
    position: relative;
    min-height: 0;
    padding: 18px 20px 16px;
    overflow: hidden;
    border: 1px solid #cfe2de;
    border-radius: 18px;
    background:
      linear-gradient(135deg, rgba(47,143,131,.17), transparent 53%),
      linear-gradient(315deg, rgba(122,92,255,.11), transparent 47%),
      #fff;
    box-shadow: 0 5px 16px rgba(28,68,63,.075);
  }
  html.native-app .app-home-intro:after {
    content: "";
    position: absolute;
    top: 0;
    right: 0;
    width: 74px;
    height: 5px;
    background: linear-gradient(90deg, var(--teal), var(--violet));
  }
  html.native-app .app-home-intro > p {
    margin: 0 0 8px;
    color: var(--teal-dark);
    font-size: 11px;
    font-weight: 900;
    letter-spacing: .12em;
  }
  html.native-app .app-home-intro h1 {
    max-width: 330px;
    margin: 0;
    font-size: clamp(1.65rem, 7vw, 2rem);
    line-height: 1.06;
    letter-spacing: -.045em;
  }
  html.native-app .app-home-intro > div { display: flex; gap: 6px; margin-top: 13px; }
  html.native-app .app-home-intro span {
    padding: 5px 7px;
    border: 1px solid rgba(31,111,102,.16);
    border-radius: 7px;
    color: #42635f;
    background: rgba(255,255,255,.7);
    font-size: 10px;
    font-weight: 800;
  }
  html.native-app .focused-picker {
    min-height: 0;
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    margin: 0;
    padding: 0;
    border: 0;
    border-radius: 0;
    background: transparent;
    box-shadow: none;
  }
  html.native-app .focused-picker .compact-head { padding: 0 2px 7px; }
  html.native-app .focused-picker .compact-head .eyebrow { display: none; }
  html.native-app .focused-picker .compact-head h2 { margin-bottom: 3px; font-size: 1.28rem; letter-spacing: -.025em; }
  html.native-app .focused-picker .compact-head > p:last-child {
    overflow: hidden;
    margin: 0;
    font-size: 10.5px;
    line-height: 1.35;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  html.native-app .focused-picker .length-options {
    min-height: 0;
    display: grid;
    grid-template-rows: repeat(4, minmax(0, 1fr));
    gap: 6px;
    margin: 0;
    padding: 0;
    overflow: hidden;
  }
  html.native-app .focused-picker .length-option {
    min-width: 0;
    min-height: 0;
    display: grid;
    grid-template-columns: 48px minmax(0, 1fr) auto;
    grid-template-rows: 1fr 1fr;
    gap: 0 10px;
    align-items: center;
    padding: 8px 12px;
    border: 1px solid var(--app-line);
    border-radius: 12px;
    background: var(--app-surface);
    box-shadow: none;
  }
  html.native-app .focused-picker .length-option:nth-child(2) { background: #edf8f5; border-color: #c8e0da; }
  html.native-app .focused-picker .length-option:nth-child(3) { background: #f4f1fb; border-color: #ded6ef; }
  html.native-app .focused-picker .length-option:nth-child(4) { background: #fff8e9; border-color: #ecdfc1; }
  html.native-app .focused-picker .length-option > span { grid-row: 1 / 3; font-size: 1.65rem; }
  html.native-app .focused-picker .length-option > strong { align-self: end; margin: 0; font-size: .9rem; }
  html.native-app .focused-picker .length-option > b { align-self: start; margin: 2px 0 0; font-size: .68rem; }
  html.native-app .focused-picker .length-option > small { display: none; }
  html.native-app .focused-picker .length-option > i {
    position: static;
    grid-column: 3;
    grid-row: 1;
    align-self: end;
    padding: 3px 5px;
    border-radius: 5px;
    font-size: 8px;
  }
  html.native-app .focused-picker .length-option.active { box-shadow: none; }
  html.native-app .focused-picker .length-option.active:after,
  html.native-app .focused-picker .length-option:after {
    content: "开始 →";
    position: absolute;
    position: static;
    grid-column: 3;
    grid-row: 2;
    align-self: start;
    justify-self: end;
    margin-top: 3px;
    color: var(--teal-dark);
    font-size: 11px;
    font-weight: 900;
  }
  html.native-app .stage-explainer { display: none; }
}

@media (max-width: 800px) and (max-height: 650px) {
  html.native-app.home-mode .home-main { grid-template-rows: 122px minmax(0, 1fr); gap: 8px; }
  html.native-app .app-home-intro { padding: 12px 17px; }
  html.native-app .app-home-intro > p { margin-bottom: 5px; }
  html.native-app .app-home-intro h1 { font-size: 1.45rem; }
  html.native-app .app-home-intro h1 br { display: none; }
  html.native-app .app-home-intro > div { margin-top: 8px; }
  html.native-app .focused-picker .compact-head > p:last-child { display: none; }
}

@media (max-width: 460px) {
  .stage-explainer { grid-template-columns: 1fr; }
  .assessment-question .scale label.dot-option small { display: none; }
  .assessment-question .scale label.dot-option { min-height: 37px; grid-template-rows: 1fr; }
  .assessment-question .scale-caption { margin-top: 6px; }
}

.member-home { width:min(1180px,calc(100% - 40px)); margin:0 auto; padding:30px 0 56px; }
.member-identity { display:grid; grid-template-columns:210px minmax(0,1fr) 150px; gap:34px; align-items:center; min-height:300px; padding:28px 34px; background:#e8f4f1; border:1px solid #c9dfda; }
.member-avatar-link { width:210px; aspect-ratio:1; display:block; overflow:hidden; background:#f7f2e8; }.member-avatar-link > img { width:100%; height:100%; object-fit:cover; transition:transform .2s ease; }.member-avatar-link:hover > img { transform:scale(1.025); }
.member-identity h1 { margin:8px 0 12px; font-size:clamp(2rem,4vw,4.3rem); letter-spacing:-.055em; }
.member-identity > div > p:not(.eyebrow) { max-width:620px; color:var(--muted); }
.member-actions { display:flex; flex-wrap:wrap; gap:10px; margin-top:24px; }
.member-actions a { display:inline-flex; align-items:center; min-height:44px; padding:0 18px; border:1px solid var(--line); font-weight:800; }
.member-identity > aside { display:grid; gap:2px; padding-left:24px; border-left:1px solid #b8d4cd; }
.member-identity > aside b { color:var(--teal-dark); font-size:2.2rem; }.member-identity > aside strong { margin-top:20px; font-size:2rem; }.member-identity > aside span,.member-identity > aside small { color:var(--muted); font-size:.72rem; }
.member-upgrade { display:grid; grid-template-columns:320px minmax(0,1fr); gap:34px; margin-top:28px; }
.member-upgrade .section-head { margin:0; align-self:center; }.member-upgrade .section-head h2 { margin:8px 0 10px; }
.member-depths { display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); border-top:1px solid var(--line); }
.member-depths a { display:grid; grid-template-columns:58px minmax(0,1fr) auto; gap:12px; align-items:center; min-height:104px; padding:16px; border-right:1px solid var(--line); border-bottom:1px solid var(--line); background:var(--surface); }
.member-depths a:nth-child(2n) { border-right:0; }.member-depths a > b { color:var(--teal-dark); font-size:1.7rem; }.member-depths a > span { display:grid; gap:5px; font-weight:850; }.member-depths small { color:var(--muted); font-size:.68rem; font-weight:600; }.member-depths i { color:var(--teal-dark); font-size:.7rem; font-style:normal; font-weight:900; }.member-depths a.done { background:#f2f1ed; }.member-depths a.next { background:#f1eefa; box-shadow:inset 4px 0 #7656a6; }
.member-continuous { min-height:150px; display:grid; grid-template-columns:82px minmax(0,1fr) auto; gap:18px; align-items:center; padding:18px 24px; border-left:5px solid #7656a6; background:linear-gradient(120deg,#e9f5f1,#f2eef9); }.member-continuous[hidden] { display:none; }.member-continuous > span { color:var(--teal-dark); font-size:4rem; font-weight:900; line-height:1; }.member-continuous > div { min-width:0; }.member-continuous h3 { margin:3px 0 5px; font-size:1.55rem; }.member-continuous b { color:var(--muted); font-size:.82rem; line-height:1.5; }.member-continuous small { display:block; margin-top:8px; color:#68509a; font-size:.72rem; font-weight:850; }.member-continuous > i { color:var(--teal-dark); font-size:.8rem; font-style:normal; font-weight:900; }
@media (max-width:800px) {
  .member-home { width:calc(100% - 24px); padding:14px 0 32px; }
  .member-identity { grid-template-columns:104px minmax(0,1fr); gap:16px; min-height:0; padding:16px; }
  .member-avatar-link { width:104px; }.member-identity h1 { font-size:1.65rem; }.member-identity > aside { grid-column:1 / 3; grid-template-columns:auto 1fr auto 1fr; align-items:end; padding:12px 0 0; border-left:0; border-top:1px solid #b8d4cd; }.member-identity > aside strong { margin:0; }.member-actions { margin-top:14px; }.member-upgrade { grid-template-columns:1fr; gap:14px; }.member-depths { grid-template-columns:1fr; }.member-depths a,.member-depths a:nth-child(2n) { min-height:78px; border-right:0; }.member-continuous { min-height:132px; grid-template-columns:54px minmax(0,1fr); padding:14px 16px; }.member-continuous > span { font-size:3rem; }.member-continuous > i { grid-column:2; }
}

/* ===== Commercial Pro Suite Extensions (preserving teal + warm paper design system) ===== */
.site-footer {
  max-width: 1210px;
  margin: 48px auto 28px;
  padding: 24px 26px;
  border: 1px solid var(--soft-line);
  border-radius: 18px;
  background: rgba(255,253,248,.84);
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  align-items: center;
  gap: 14px;
  font-size: 13px;
  color: var(--muted);
}
.site-footer nav { display: flex; flex-wrap: wrap; gap: 12px; font-weight: 800; }
.site-footer nav a { color: var(--teal-dark); }
.tier-pill {
  display: inline-flex; align-items: center; gap: 6px;
  padding: 5px 11px; border-radius: 999px; font-size: 11px; font-weight: 900;
  letter-spacing: .04em; border: 1px solid var(--soft-line);
}
.tier-pill.tier-pro { background: #e5f4f1; color: var(--teal-dark); border-color: rgba(47,143,131,.35); }
.tier-pill.tier-free { background: #f5efe0; color: #7a5c1d; border-color: rgba(216,161,51,.35); }
.tier-pill.tier-high { background: #e3f4ec; color: #1d6b47; border-color: rgba(53,161,107,.35); }
.tier-pill.tier-smooth { background: #e5f3f1; color: var(--teal-dark); border-color: rgba(47,143,131,.35); }
.tier-pill.tier-translate { background: #efe9f8; color: #5e3f8f; border-color: rgba(142,99,176,.35); }
.tier-pill.tier-rules { background: #f8efd8; color: #7d5b16; border-color: rgba(216,161,51,.38); }
.tier-pill.tier-tension { background: #fbeae5; color: #9c3d24; border-color: rgba(239,125,91,.4); }

.tool-shortcuts {
  display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 12px; margin: 18px 0 26px;
}
.tool-shortcuts a {
  display: grid; gap: 6px; padding: 16px 18px;
  border: 1px solid var(--soft-line); border-radius: 16px; background: var(--surface);
  box-shadow: 0 10px 28px rgba(32,39,53,.05);
}
.tool-shortcuts a:hover { border-color: var(--teal); transform: translateY(-2px); }
.tool-shortcuts b { font-size: 1rem; color: var(--ink); }
.tool-shortcuts span { font-size: 12px; color: var(--muted); line-height: 1.45; }
.tool-shortcuts small { color: var(--teal-dark); font-size: 11px; font-weight: 900; letter-spacing: .08em; }

.facet-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; margin-top: 14px; }
.facet-item {
  padding: 14px 16px; border: 1px solid var(--soft-line); border-radius: 14px; background: #fffdfa;
}
.facet-item.out-pref {
  border-color: rgba(122,92,255,.45); background: #f6f3ff;
}
.facet-head { display: flex; justify-content: space-between; align-items: baseline; gap: 8px; }
.facet-head b { font-size: 14px; color: var(--ink); }
.facet-head strong { font-size: 13px; color: var(--teal-dark); }
.facet-bar { height: 7px; border-radius: 999px; background: #eae5da; overflow: hidden; margin: 8px 0; }
.facet-bar span { display: block; height: 100%; border-radius: inherit; background: linear-gradient(90deg, var(--teal), var(--violet)); }
.facet-poles { display: flex; justify-content: space-between; font-size: 11px; color: var(--muted); }
.facet-note { margin: 8px 0 0; font-size: 12px; color: #564285; line-height: 1.5; }

.cog-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; margin-top: 16px; }
.cog-card {
  padding: 14px 16px; border: 1px solid var(--soft-line); border-radius: 14px; background: #fff;
}
.cog-card.shadow { background: #f7f5f1; border-style: dashed; }
.cog-card header { display: flex; justify-content: space-between; align-items: center; gap: 8px; margin-bottom: 6px; }
.cog-card strong { color: var(--teal-dark); font-size: 15px; }
.cog-card span { font-size: 11px; color: var(--muted); font-weight: 800; }
.cog-card p { margin: 6px 0 0; font-size: 13px; line-height: 1.55; }

.loop-grip-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 14px; margin-top: 14px; }
.loop-card { padding: 18px; border-radius: 16px; border: 1px solid rgba(142,99,176,.28); background: #f7f3fc; }
.grip-card { padding: 18px; border-radius: 16px; border: 1px solid rgba(239,125,91,.32); background: #fdf4f0; }
.loop-card h3 { color: #5b3b8c; margin-bottom: 8px; }
.grip-card h3 { color: #9c3d24; margin-bottom: 8px; }

.trait-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; margin-top: 14px; }
.trait-box { padding: 16px; border: 1px solid var(--soft-line); border-radius: 14px; background: #fffdfa; }
.trait-box h3 { margin: 0 0 6px; font-size: 15px; color: var(--teal-dark); }
.trait-box p { margin: 4px 0 0; font-size: 13px; line-height: 1.55; }

.famous-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 12px; margin-top: 14px; }
.famous-card { padding: 15px; border: 1px solid var(--soft-line); border-radius: 14px; background: #fff; }
.famous-card b { display: block; font-size: 15px; color: var(--ink); }
.famous-card small { display: block; margin: 3px 0 8px; color: var(--teal-dark); font-weight: 800; font-size: 11px; }
.famous-card p { margin: 0; font-size: 12.5px; line-height: 1.55; }

.filter-bar {
  display: flex; flex-wrap: wrap; gap: 10px; align-items: center;
  padding: 16px 18px; margin: 16px 0 22px;
  border: 1px solid var(--soft-line); border-radius: 16px; background: var(--surface);
}
.filter-bar input, .filter-bar select {
  min-height: 42px; padding: 8px 12px; border: 1px solid var(--line); border-radius: 10px;
  background: #fff; font: inherit; color: var(--ink);
}
.filter-bar input[type="search"], .filter-bar input[type="text"] { flex: 1 1 200px; min-width: 0; }
.career-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 14px; }
.career-card {
  display: flex; flex-direction: column; gap: 8px; padding: 18px 20px;
  border: 1px solid var(--soft-line); border-radius: 16px; background: var(--surface);
  box-shadow: 0 10px 28px rgba(32,39,53,.05);
}
.career-card:hover { border-color: var(--teal); transform: translateY(-2px); }
.career-card header { display: flex; justify-content: space-between; align-items: center; gap: 8px; }
.career-card h3 { margin: 0; font-size: 1.15rem; }
.career-card .cat-tag { padding: 3px 9px; border-radius: 999px; background: #e8f4f1; color: var(--teal-dark); font-size: 11px; font-weight: 850; }
.badge-row { display: flex; flex-wrap: wrap; gap: 6px; margin-top: auto; padding-top: 6px; }
.type-chip {
  display: inline-flex; align-items: center; padding: 5px 10px; border-radius: 8px;
  border: 1px solid transparent; font: inherit; font-size: 11.5px; font-weight: 900;
  background: #eef2f0; color: var(--ink); cursor: pointer; transition: background .16s ease, color .16s ease, border-color .16s ease;
}
.type-chip.primary { background: var(--teal); color: #fff; }
.type-chip.analysts { background: var(--analyst-soft); color: #5b3b8c; }
.type-chip.diplomats { background: var(--diplomat-soft); color: #1d6b47; }
.type-chip.sentinels { background: var(--sentinel-soft); color: #245873; }
.type-chip.explorers { background: var(--explorer-soft); color: #7c5611; }
.type-chip.analysts.primary, .type-chip.diplomats.primary, .type-chip.sentinels.primary, .type-chip.explorers.primary {
  background: var(--teal); color: #fff;
}

.comm-split { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 14px; margin-top: 14px; }
.comm-card { padding: 20px; border: 1px solid var(--soft-line); border-radius: 16px; background: var(--surface); }
.comm-card h3 { color: var(--teal-dark); margin-bottom: 10px; }
.sample-quote {
  margin-top: 10px; padding: 12px 14px; border-left: 3px solid var(--teal);
  border-radius: 10px; background: #edf7f4; color: #1e423d; font-size: 13px; line-height: 1.6;
}
.mis-table { display: grid; gap: 10px; margin-top: 14px; }
.mis-row {
  display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 12px;
  padding: 16px; border: 1px solid var(--soft-line); border-radius: 14px; background: #fffdfa;
}
.mis-row small { display: block; font-size: 11px; font-weight: 900; color: var(--teal-dark); margin-bottom: 4px; }
.mis-row p { margin: 0; font-size: 13px; line-height: 1.55; }

.ranked-groups { display: grid; gap: 18px; margin-top: 18px; }
.ranked-group { padding: 20px; border: 1px solid var(--soft-line); border-radius: 18px; background: var(--surface); }
.ranked-items { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 10px; margin-top: 12px; }
.ranked-items a {
  display: grid; gap: 4px; padding: 12px; border: 1px solid var(--soft-line); border-radius: 12px; background: #fff;
}
.ranked-items a:hover { border-color: var(--teal); }
.ranked-items b { font-size: 15px; color: var(--ink); }
.ranked-items strong { color: var(--teal-dark); font-size: 13px; }
.ranked-items small { font-size: 11px; color: var(--muted); line-height: 1.4; }

.compare-table { display: grid; gap: 10px; margin-top: 18px; }
.compare-row {
  display: grid; grid-template-columns: 160px minmax(0, 1fr) minmax(0, 1fr); gap: 14px;
  padding: 16px; border: 1px solid var(--soft-line); border-radius: 14px; background: var(--surface);
}
.compare-row > b { color: var(--teal-dark); font-size: 14px; }
.compare-row p { margin: 0; font-size: 13.5px; line-height: 1.6; }

.form-grid { display: grid; gap: 12px; }
.form-row { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; }
.form-field { display: grid; gap: 6px; }
.form-field label { font-size: 12px; font-weight: 850; color: var(--muted); }
.form-field input, .form-field select, .form-field textarea {
  width: 100%; min-height: 42px; padding: 9px 12px; border: 1px solid var(--line);
  border-radius: 10px; background: #fff; color: var(--ink); font: inherit;
}
.form-field textarea { min-height: 96px; resize: vertical; }

.checkin-list { display: grid; gap: 10px; margin-top: 14px; }
.checkin-item {
  display: grid; grid-template-columns: auto minmax(0, 1fr) auto; gap: 12px; align-items: center;
  padding: 14px 16px; border: 1px solid var(--soft-line); border-radius: 14px; background: var(--surface);
}
.checkin-item.done { background: #edf7f4; border-color: rgba(47,143,131,.35); }
.checkin-item b { display: block; font-size: 14px; color: var(--ink); }
.checkin-item small { color: var(--muted); font-size: 12.5px; line-height: 1.5; }
.growth-guide-card {
  margin: 14px 0 18px; padding: 18px 20px; border-radius: 16px;
  border: 1px solid rgba(47,143,131,.28); background: #f1f8f6;
}
.growth-guide-card h3 { margin: 0 0 8px; color: var(--teal-dark); font-size: 15px; }
.growth-guide-card ol { margin: 0; padding-left: 20px; display: grid; gap: 6px; font-size: 13.5px; line-height: 1.6; color: var(--ink); }
.plan-status-bar {
  display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 12px;
  margin-bottom: 18px; padding: 16px 18px; border-radius: 14px;
  border: 1px solid var(--soft-line); background: #fff;
}
.stage-card {
  margin-bottom: 16px; padding: 18px; border-radius: 16px;
  border: 1px solid var(--soft-line); background: var(--surface);
}
.stage-card.locked { background: #f6f7f6; opacity: .9; }
.stage-head {
  display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 8px;
  padding-bottom: 10px; border-bottom: 1px solid var(--soft-line);
}
.stage-head h3 { margin: 0; font-size: 16px; color: var(--ink); }
.stage-task {
  margin-top: 12px; padding: 14px 16px; border-radius: 12px;
  border: 1px solid var(--soft-line); background: #fffdfa;
}
.stage-task.done { background: #edf7f4; border-color: rgba(47,143,131,.38); }
.stage-task.locked { background: #f3f4f4; border-style: dashed; }
.stage-task h4 { margin: 0; font-size: 14.5px; color: var(--ink); }
.stage-task p { margin: 6px 0 0; font-size: 13px; color: var(--muted); line-height: 1.6; }
.task-proof-quote {
  margin-top: 10px; padding: 10px 12px; border-left: 3px solid var(--teal);
  border-radius: 8px; background: #fff; font-size: 13px; color: var(--ink); line-height: 1.6;
}
.task-lock-note {
  margin-top: 10px; padding: 8px 12px; border-radius: 8px;
  background: #eaeceb; color: #56615f; font-size: 12.5px; font-weight: 800;
}
.checkin-drawer { margin-top: 10px; }
.checkin-drawer summary {
  list-style: none; cursor: pointer; display: inline-flex; align-items: center;
  min-height: 38px; padding: 6px 14px; border-radius: 10px;
  background: var(--teal); color: #fff; font-size: 13px; font-weight: 850;
}
.checkin-drawer summary.undo-trigger {
  background: transparent; color: var(--muted); border: 1px solid var(--line); min-height: 32px; font-size: 12px;
}
.checkin-drawer form { margin-top: 10px; display: grid; gap: 10px; }
.check-inline { display: flex; align-items: center; gap: 8px; font-size: 13px; color: var(--muted); }
.check-inline input { width: auto; min-height: 0; }

.pro-lock-box {
  margin: 18px 0; padding: 24px; border-radius: 18px;
  border: 1px solid rgba(122,92,255,.32);
  background: linear-gradient(135deg, #f5f1ff, #eaf6f3);
  display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 16px;
}
.pro-lock-box h3 { margin: 0 0 6px; color: #3d2c70; }
.pro-lock-box p { margin: 0; max-width: 680px; }
.plan-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 16px; margin: 20px 0; }
.plan-card {
  padding: 24px; border: 1px solid var(--soft-line); border-radius: 18px; background: var(--surface);
  display: flex; flex-direction: column; gap: 12px;
}
.plan-card.highlight { border-color: var(--teal); background: linear-gradient(150deg, #ecf7f4, #fff); }
.plan-price { font-size: 2rem; font-weight: 950; color: var(--teal-dark); }
.notice-banner {
  padding: 12px 16px; margin: 12px 0; border-radius: 12px;
  background: #e6f4f0; border: 1px solid rgba(47,143,131,.32); color: var(--teal-dark); font-weight: 800; font-size: 13.5px;
}
.notice-banner.warn { background: #fdf3dc; border-color: rgba(216,161,51,.4); color: #7a5812; }
.svg-chart-wrap { width: 100%; overflow-x: auto; padding: 10px 0; }
.svg-chart-wrap svg { max-width: 100%; height: auto; display: block; }
.card-preview-box {
  margin-top: 14px; display: grid; grid-template-columns: 220px minmax(0, 1fr); gap: 18px; align-items: center;
  padding: 18px; border: 1px solid var(--soft-line); border-radius: 16px; background: #fffdfa;
}
.card-preview-box img { width: 100%; border-radius: 12px; border: 1px solid var(--soft-line); }
.pro-status-grid {
  display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 12px; margin-top: 14px;
}
.pro-stat {
  padding: 12px 14px; border: 1px solid var(--soft-line); border-radius: 12px; background: #fffdfa;
}
.pro-stat small { display: block; font-size: 11px; color: var(--muted); font-weight: 800; }
.pro-stat b { display: block; margin-top: 4px; font-size: 14px; color: var(--ink); word-break: break-word; }
.faq-list { display: grid; gap: 10px; margin-top: 12px; }
.faq-item {
  border: 1px solid var(--soft-line); border-radius: 12px; background: #fffdfa; padding: 12px 16px;
}
.faq-item summary {
  cursor: pointer; font-weight: 850; color: var(--ink); font-size: 14px; list-style: none;
}
.faq-item p { margin: 8px 0 0; font-size: 13px; color: var(--muted); line-height: 1.65; }
.disclosure-box {
  margin-top: 18px; padding: 16px 20px; border-radius: 14px;
  border: 1px solid var(--soft-line); background: #f8f7f2; font-size: 13px; color: var(--muted); line-height: 1.7;
}
.tier-pill.tier-rules { background: #fdf3dc; color: #7a5812; }
.tier-pill.tier-tension { background: #fbeae5; color: #9c3d24; }
.tier-pill.tier-translate { background: #efe9f8; color: #5e3f8f; }
.web-counter-btn {
  display: inline-flex; align-items: center; gap: 6px; padding: 6px 12px;
  border-radius: 999px; border: 1px solid #cfe0dc; background: #eef7f4;
  color: var(--teal-dark); font-size: 14px; font-weight: 900; cursor: pointer;
}
.web-scale-feedback {
  margin-top: 12px; display: flex; flex-wrap: wrap; justify-content: center; align-items: center; gap: 12px;
  font-size: 13px; font-weight: 800; color: var(--teal-dark);
}
.web-auto-toggle {
  display: inline-flex; align-items: center; gap: 6px; padding: 4px 10px;
  border-radius: 999px; border: 1px solid var(--soft-line); background: #fffdfa;
  color: var(--muted); font-size: 12px; font-weight: 750; cursor: pointer;
}
.web-auto-toggle input { width: auto; min-height: 0; accent-color: var(--teal); }
.web-shortcuts-tip {
  margin: 8px 0 0; text-align: center; font-size: 12px; color: var(--muted);
}
.web-qmap-sheet {
  position: fixed; inset: 0; z-index: 60; display: grid; place-items: center; padding: 20px;
  background: rgba(31,38,51,.44);
}
.web-qmap-sheet[hidden] { display: none; }
.web-qmap-card {
  width: min(620px, 100%); max-height: 80vh; display: flex; flex-direction: column; gap: 14px;
  padding: 20px; border-radius: 18px; background: #fff; box-shadow: 0 18px 48px rgba(0,0,0,.18);
}
.web-qmap-head { display: flex; justify-content: space-between; align-items: center; gap: 10px; flex-wrap: wrap; }
.web-qmap-grid {
  overflow-y: auto; display: grid; grid-template-columns: repeat(auto-fill, minmax(46px, 1fr)); gap: 8px; padding: 4px 0;
}
.web-qmap-dot {
  min-height: 40px; border-radius: 9px; border: 1px solid var(--soft-line); background: #f9faf8;
  color: var(--muted); font-size: 13px; font-weight: 800; cursor: pointer;
}
.web-qmap-dot.done { border-color: #9ecfc6; background: #eaf6f3; color: var(--teal-dark); }
.web-qmap-dot.current { border-color: var(--analyst); background: #efeafc; color: #54379b; font-weight: 950; }
.cat-pills {
  display: flex; flex-wrap: wrap; gap: 8px; margin: 14px 0 6px;
}
.cat-pills a {
  padding: 7px 14px; border-radius: 999px; border: 1px solid var(--soft-line); background: #fffdfa;
  color: var(--muted); font-size: 13px; font-weight: 800;
}
.cat-pills a.active {
  border-color: var(--teal); background: #e6f4f0; color: var(--teal-dark); font-weight: 900;
}
.compare-check-banner {
  margin: 14px 0 4px; padding: 14px 18px; border-left: 4px solid var(--teal); border-radius: 10px;
  background: #ecf7f4; color: var(--teal-dark); font-size: 14px; font-weight: 850;
}
.compare-check-card {
  padding: 18px; border: 1px solid var(--soft-line); border-radius: 14px; background: #fffdfa;
}
.compare-check-card h3 { margin: 0 0 12px; font-size: 15px; line-height: 1.5; }
.compare-check-options { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }
.compare-check-choice {
  text-align: left; padding: 12px 14px; border: 1px solid var(--soft-line); border-radius: 10px;
  background: #fff; color: var(--ink); font-size: 13.5px; line-height: 1.6; cursor: pointer;
}
.compare-check-choice.picked-left { border-color: var(--teal); background: #e8f5f2; color: #194d46; font-weight: 700; }
.compare-check-choice.picked-right { border-color: var(--analyst); background: #f2eefb; color: #3d2875; font-weight: 700; }
.proof-counter { display: block; margin-top: 6px; font-size: 12px; font-weight: 800; color: var(--muted); }
.proof-counter.ok { color: var(--teal-dark); }

@media (max-width: 900px) {
  .tool-shortcuts, .ranked-items { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .famous-grid, .pro-status-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .compare-row, .plan-grid, .compare-check-options { grid-template-columns: 1fr; }
}
@media (max-width: 680px) {
  .tool-shortcuts, .facet-grid, .cog-grid, .loop-grip-grid, .trait-grid,
  .career-grid, .comm-split, .mis-row, .plan-grid, .form-row,
  .famous-grid, .ranked-items, .card-preview-box, .pro-status-grid {
    grid-template-columns: 1fr;
  }
}

/* ===== Modern Desktop Chinese Web & Full-Responsive Design System ===== */
:root {
  --ink: #1e293b;
  --muted: #64748b;
  --paper: #ffffff;
  --surface: #ffffff;
  --canvas: #f6f8fa;
  --teal: #1d7a6f;
  --teal-dark: #145b53;
  --teal-soft: #e6f4f1;
  --violet: #5b46d6;
  --line: #e2e8f0;
  --soft-line: #e2e8f0;
  --danger: #dc2626;
  --danger-soft: #fef2f2;
}
html { font-size: 16px; }
body {
  background: var(--canvas);
  color: var(--ink);
  font-family: "PingFang SC", "Hiragino Sans GB", "Microsoft YaHei", "Noto Sans SC", -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
  font-size: 15px;
  line-height: 1.65;
  -webkit-font-smoothing: antialiased;
}
main {
  max-width: 1200px;
  margin: 0 auto;
  padding: 28px 24px 72px;
}

/* Full-width 64px sticky desktop header */
.topbar {
  position: sticky;
  top: 0;
  z-index: 40;
  width: 100%;
  max-width: none;
  min-height: 64px;
  margin: 0;
  padding: 0;
  border: 0;
  border-bottom: 1px solid var(--line);
  border-radius: 0;
  background: rgba(255,255,255,.94);
  backdrop-filter: blur(12px);
  box-shadow: 0 1px 3px rgba(15,23,42,.04);
  display: block;
}
.topbar-inner {
  max-width: 1200px;
  height: 64px;
  margin: 0 auto;
  padding: 0 24px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 20px;
}
.brand {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  font-weight: 800;
  letter-spacing: -.01em;
  flex: 0 0 auto;
}
.brand img { width: 32px; height: 32px; margin: 0; border-radius: 8px; }
.brand b { font-size: 17px; color: var(--ink); }
.brand-sub {
  font-size: 12px;
  font-weight: 600;
  color: var(--muted);
  padding-left: 8px;
  border-left: 1px solid var(--line);
}
.topbar-nav {
  display: flex;
  align-items: center;
  gap: 4px;
  flex: 1 1 auto;
}
.topbar-nav a {
  padding: 7px 12px;
  border-radius: 8px;
  color: #475569;
  font-size: 14px;
  font-weight: 600;
  white-space: nowrap;
  transition: background .15s ease, color .15s ease;
}
.topbar-nav a:hover {
  background: #f1f5f9;
  color: var(--teal-dark);
  transform: none;
  box-shadow: none;
}
.topbar-right {
  display: flex;
  align-items: center;
  gap: 8px;
  flex: 0 0 auto;
}
.topbar-account-link {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 6px 12px;
  border-radius: 8px;
  border: 1px solid var(--line);
  background: #fff;
  color: var(--ink);
  font-size: 13px;
  font-weight: 600;
  white-space: nowrap;
}
.topbar-account-link:hover { border-color: var(--teal); color: var(--teal-dark); box-shadow: none; transform: none; }
.tier-pill {
  display: inline-flex;
  align-items: center;
  padding: 4px 10px;
  border-radius: 999px;
  font-size: 12px;
  font-weight: 700;
  white-space: nowrap;
}
.tier-pill.tier-pro { background: #dcfce7; color: #166534; }
.tier-pill.tier-free { background: #f1f5f9; color: #475569; }
.topbar-cta {
  display: inline-flex;
  align-items: center;
  padding: 7px 14px;
  border-radius: 8px;
  background: var(--teal);
  color: #fff;
  font-size: 13.5px;
  font-weight: 700;
  white-space: nowrap;
}
.topbar-cta:hover { background: var(--teal-dark); color: #fff; box-shadow: none; transform: none; }

/* Normal desktop headings & clean surfaces */
h1, .hero-copy h1, .editorial-hero h1, .pair-hero h1, .services-hero h1, .content-intro h1 {
  max-width: 780px;
  margin: 0 0 14px;
  font-size: clamp(1.85rem, 2.7vw, 2.55rem);
  line-height: 1.25;
  letter-spacing: -0.02em;
  font-weight: 800;
  color: #0f172a;
}
.type-hero h1 { font-size: clamp(2.6rem, 5vw, 4.2rem); line-height: 1.05; letter-spacing: -0.03em; }
h2, .content-intro h2 { font-size: clamp(1.3rem, 1.9vw, 1.65rem); line-height: 1.35; letter-spacing: -0.015em; font-weight: 750; color: #0f172a; }
h3 { font-size: 1.08rem; line-height: 1.4; font-weight: 700; color: #0f172a; }
p { color: var(--muted); font-size: 15px; line-height: 1.7; }
.eyebrow { margin: 0 0 8px; color: var(--teal-dark); font-size: 12px; font-weight: 700; letter-spacing: .06em; text-transform: uppercase; }
.hero-copy:after, .editorial-hero:before, .pair-hero:before, .services-hero:before { display: none; }
.hero-copy, .hero-panel, .scope, .question, .form-head, .card, .report-hero, .type-card, .section-head, .role-group, .suite-strip article, .editorial-hero, .pair-hero, .services-hero {
  border: 1px solid var(--line);
  border-radius: 14px;
  background: #ffffff;
  box-shadow: 0 1px 3px rgba(15,23,42,.05), 0 6px 20px rgba(15,23,42,.03);
}
.hero-copy, .editorial-hero, .pair-hero, .services-hero {
  min-height: auto;
  padding: 36px 40px;
}
.content-intro { max-width: 820px; margin: 12px 0 24px; }
button, .hero-actions a, .export-row a {
  min-height: 40px;
  border-radius: 10px;
  padding: 8px 16px;
  font-size: 14px;
  font-weight: 650;
  border: 1px solid #cbd5e1;
  background: #fff;
  color: var(--ink);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
}
button:hover, .hero-actions a:hover, .export-row a:hover {
  transform: none;
  box-shadow: 0 2px 8px rgba(15,23,42,.08);
  border-color: #94a3b8;
}
.primary, button.primary, .hero-actions a.primary {
  border-color: var(--teal);
  background: var(--teal) !important;
  color: #fff;
  box-shadow: none;
}
.primary:hover, button.primary:hover, .hero-actions a.primary:hover {
  background: var(--teal-dark) !important;
  border-color: var(--teal-dark);
}
button.danger, .btn-danger {
  border-color: #fecaca;
  background: var(--danger-soft);
  color: var(--danger);
}
button.danger:hover, .btn-danger:hover {
  background: #fee2e2;
  border-color: var(--danger);
}

/* Desktop multi-column footer */
.site-footer {
  margin-top: 48px;
  border-top: 1px solid var(--line);
  background: #ffffff;
  color: var(--muted);
}
.site-footer-inner {
  max-width: 1200px;
  margin: 0 auto;
  padding: 36px 24px 28px;
}
.site-footer-grid {
  display: grid;
  grid-template-columns: 1.5fr repeat(3, 1fr);
  gap: 28px;
}
.site-footer-brand p { font-size: 13.5px; margin: 10px 0 0; max-width: 300px; }
.site-footer-col h4 { margin: 0 0 10px; font-size: 13px; font-weight: 700; color: #0f172a; }
.site-footer-col nav { display: grid; gap: 6px; }
.site-footer-col a { font-size: 13.5px; color: var(--muted); }
.site-footer-col a:hover { color: var(--teal-dark); box-shadow: none; transform: none; }
.site-footer-bottom {
  margin-top: 28px;
  padding-top: 18px;
  border-top: 1px solid var(--line);
  display: flex;
  justify-content: space-between;
  align-items: center;
  flex-wrap: wrap;
  gap: 12px;
  font-size: 12.5px;
}

/* Auth page (/auth) */
.auth-shell {
  max-width: 500px;
  margin: 28px auto 36px;
}
.auth-card {
  padding: 30px;
  border: 1px solid var(--line);
  border-radius: 16px;
  background: #fff;
  box-shadow: 0 4px 24px rgba(15,23,42,.06);
}
.auth-card h1 { font-size: 1.55rem; margin-bottom: 6px; }
.auth-tabs {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 6px;
  padding: 4px;
  margin: 18px 0;
  border-radius: 10px;
  background: #f1f5f9;
}
.auth-tab {
  min-height: 36px;
  border: 0;
  border-radius: 8px;
  background: transparent;
  color: var(--muted);
  font-size: 13px;
  font-weight: 650;
  cursor: pointer;
}
.auth-tab.active {
  background: #fff;
  color: var(--teal-dark);
  box-shadow: 0 1px 3px rgba(15,23,42,.08);
}
.auth-tab:hover { box-shadow: none; }
.auth-panel[hidden] { display: none; }
.sms-row {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  gap: 8px;
}
.auth-divider {
  display: flex;
  align-items: center;
  gap: 12px;
  margin: 18px 0;
  color: var(--muted);
  font-size: 12.5px;
}
.auth-divider:before, .auth-divider:after { content: ""; flex: 1; height: 1px; background: var(--line); }
.code-hint-banner {
  margin: 10px 0;
  padding: 10px 14px;
  border-radius: 10px;
  border: 1px solid #a7f3d0;
  background: #ecfdf5;
  color: #065f46;
  font-size: 13px;
  font-weight: 650;
}

/* Cloud account & Pro checkout cards */
.cloud-account-card {
  margin-bottom: 20px;
  padding: 24px;
  border: 1px solid var(--line);
  border-radius: 14px;
  background: #fff;
  box-shadow: 0 2px 12px rgba(15,23,42,.04);
}
.cloud-meta-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 12px;
  margin: 14px 0 18px;
}
.cloud-meta-item {
  padding: 12px 14px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: #f8fafc;
}
.cloud-meta-item small { display: block; font-size: 12px; color: var(--muted); }
.cloud-meta-item b { display: block; margin-top: 3px; font-size: 14px; color: var(--ink); word-break: break-word; }
.danger-zone {
  margin-top: 16px;
  padding: 16px;
  border: 1px solid #fecaca;
  border-radius: 12px;
  background: #fffafa;
}
.danger-zone summary { cursor: pointer; font-weight: 700; color: var(--danger); font-size: 14px; }

.checkout-box {
  margin-top: 18px;
  padding: 24px;
  border: 1px solid #cbd5e1;
  border-radius: 14px;
  background: #fff;
}
.checkout-controls {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 16px;
  margin: 16px 0;
}
.qty-stepper {
  display: inline-flex;
  align-items: center;
  border: 1px solid #cbd5e1;
  border-radius: 10px;
  overflow: hidden;
  background: #fff;
}
.qty-stepper button {
  min-height: 38px;
  min-width: 38px;
  border: 0;
  border-radius: 0;
  padding: 0;
  font-size: 16px;
}
.qty-stepper input {
  width: 52px;
  height: 38px;
  border: 0;
  border-inline: 1px solid #e2e8f0;
  text-align: center;
  font-weight: 700;
  font-size: 15px;
}
.pay-btn-alipay {
  border-color: #1677ff !important;
  background: #1677ff !important;
  color: #fff !important;
}
.pay-btn-wechat {
  border-color: #07c160 !important;
  background: #07c160 !important;
  color: #fff !important;
}
.pay-modal-backdrop {
  position: fixed;
  inset: 0;
  z-index: 80;
  display: grid;
  place-items: center;
  padding: 20px;
  background: rgba(15,23,42,.55);
  backdrop-filter: blur(4px);
}
.pay-modal-backdrop[hidden] { display: none; }
.pay-modal {
  width: min(440px, 100%);
  padding: 26px;
  border-radius: 16px;
  background: #fff;
  box-shadow: 0 24px 60px rgba(15,23,42,.25);
  display: grid;
  gap: 14px;
  text-align: center;
}
.qr-box {
  width: 220px;
  height: 220px;
  margin: 4px auto;
  padding: 12px;
  border: 1px solid var(--line);
  border-radius: 12px;
  background: #fff;
  display: grid;
  place-items: center;
}
.qr-box svg { width: 100%; height: 100%; display: block; }

/* Tablet Navigation Rail & Mobile Web Bottom Tabbar */
.web-tablet-rail { display: none; }
.web-mobile-tabbar { display: none; }

@media (min-width: 768px) and (max-width: 1023px) {
  .topbar-nav { display: none; }
  .web-tablet-rail {
    position: fixed;
    left: 0;
    top: 64px;
    bottom: 0;
    width: 76px;
    z-index: 30;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 14px 8px;
    border-right: 1px solid var(--line);
    background: #ffffff;
  }
  .web-tablet-rail a {
    display: grid;
    justify-items: center;
    gap: 4px;
    padding: 10px 4px;
    border-radius: 10px;
    color: var(--muted);
    font-size: 11px;
    font-weight: 700;
  }
  .web-tablet-rail a.active, .web-tablet-rail a:hover {
    background: var(--teal-soft);
    color: var(--teal-dark);
    box-shadow: none;
    transform: none;
  }
  .web-tablet-rail i { font-style: normal; font-size: 18px; }
  body { padding-left: 76px; }
  main { padding: 22px 20px 64px; }
  .cloud-meta-grid { grid-template-columns: repeat(2, 1fr); }
  .site-footer-grid { grid-template-columns: repeat(2, 1fr); }
}

@media (max-width: 767px) {
  .topbar-inner { padding: 0 14px; height: 56px; }
  .topbar-nav, .brand-sub, .topbar-cta { display: none; }
  .topbar-right { gap: 6px; }
  main { padding: 16px 14px 88px; }
  .hero-copy, .editorial-hero, .pair-hero, .services-hero { padding: 22px 18px; }
  .cloud-meta-grid, .site-footer-grid { grid-template-columns: 1fr; }
  .web-mobile-tabbar {
    position: fixed;
    left: 0;
    right: 0;
    bottom: 0;
    z-index: 45;
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    min-height: 58px;
    padding-bottom: env(safe-area-inset-bottom, 0px);
    border-top: 1px solid var(--line);
    background: rgba(255,255,255,.97);
    backdrop-filter: blur(10px);
  }
  .web-mobile-tabbar a {
    display: grid;
    place-items: center;
    padding: 6px 2px;
    color: var(--muted);
    font-size: 11px;
    font-weight: 650;
  }
  .web-mobile-tabbar i { font-style: normal; font-size: 17px; }
  .web-mobile-tabbar a.active { color: var(--teal-dark); }
}
"#;
