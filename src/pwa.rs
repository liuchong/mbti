use crate::content::{all_careers, CONFUSING_PRESETS, PERSONALITY_KINDS};

pub fn manifest_json() -> &'static str {
    r##"{
  "name": "MBTI 人格探索与职业关系平台",
  "short_name": "MBTI",
  "description": "16 型人格深度测评、职业探索、关系动力学与全端云同步个人成长工具",
  "start_url": "/",
  "scope": "/",
  "display": "standalone",
  "background_color": "#f5f4ef",
  "theme_color": "#1f6f66",
  "lang": "zh-CN",
  "icons": [
    {
      "src": "/assets/mbti-icon.svg",
      "sizes": "any",
      "type": "image/svg+xml",
      "purpose": "any maskable"
    }
  ]
}"##
}

pub fn service_worker_js() -> &'static str {
    r#"const CACHE_NAME = 'mbti-static-shell-v1';
const STATIC_URLS = [
  '/assets/app.css',
  '/assets/mbti-icon.svg',
  '/manifest.webmanifest'
];

self.addEventListener('install', (event) => {
  event.waitUntil(caches.open(CACHE_NAME).then((cache) => cache.addAll(STATIC_URLS)));
  self.skipWaiting();
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches.keys().then((keys) =>
      Promise.all(keys.filter((k) => k !== CACHE_NAME).map((k) => caches.delete(k)))
    )
  );
  self.clients.claim();
});

self.addEventListener('fetch', (event) => {
  const req = event.request;
  if (req.method !== 'GET') return;
  const url = new URL(req.url);
  if (url.origin !== self.location.origin) return;
  if (url.pathname.startsWith('/assets/') || url.pathname === '/manifest.webmanifest') {
    event.respondWith(
      caches.match(req).then((cached) => cached || fetch(req).then((resp) => {
        if (resp.ok) {
          const copy = resp.clone();
          caches.open(CACHE_NAME).then((c) => c.put(req, copy));
        }
        return resp;
      }))
    );
  }
});
"#
}

pub fn robots_txt(public_base: Option<&str>) -> String {
    let base = public_base
        .map(|s| s.trim_end_matches('/'))
        .filter(|s| !s.is_empty())
        .unwrap_or("");
    let sitemap_line = if base.is_empty() {
        "Sitemap: /sitemap.xml".to_string()
    } else {
        format!("Sitemap: {base}/sitemap.xml")
    };
    format!(
        "User-agent: *\nAllow: /\nAllow: /types\nAllow: /type/\nAllow: /careers\nAllow: /compatibility\nAllow: /compare\nAllow: /services\nAllow: /theory\nDisallow: /api/\nDisallow: /auth\nDisallow: /accounts\nDisallow: /report/\nDisallow: /history\nDisallow: /circle\nDisallow: /team\nDisallow: /journal\nDisallow: /pro\n{sitemap_line}\n"
    )
}

pub fn sitemap_xml(public_base: Option<&str>) -> String {
    let base = public_base
        .map(|s| s.trim_end_matches('/'))
        .filter(|s| !s.is_empty())
        .unwrap_or("https://mbti.example.com");
    let mut urls = vec![
        format!("{base}/"),
        format!("{base}/test"),
        format!("{base}/types"),
        format!("{base}/careers"),
        format!("{base}/compatibility"),
        format!("{base}/compare"),
        format!("{base}/services"),
        format!("{base}/theory"),
        format!("{base}/privacy"),
        format!("{base}/terms"),
    ];
    for kind in PERSONALITY_KINDS {
        urls.push(format!("{base}/type/{kind}"));
        for topic in ["career", "learning", "love", "life", "friendship", "growth"] {
            urls.push(format!("{base}/services/{topic}/{kind}"));
        }
    }
    for career in all_careers() {
        urls.push(format!("{base}/careers/{}", career.slug));
    }
    for preset in CONFUSING_PRESETS {
        urls.push(format!("{base}/compare/{}/{}", preset.left, preset.right));
    }
    for a in PERSONALITY_KINDS {
        for b in PERSONALITY_KINDS {
            urls.push(format!("{base}/compatibility/{a}/{b}"));
        }
    }

    let mut out = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
"#,
    );
    for url in urls {
        out.push_str(&format!("  <url><loc>{url}</loc></url>\n"));
    }
    out.push_str("</urlset>\n");
    out
}
