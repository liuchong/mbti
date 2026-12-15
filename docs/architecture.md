# 系统架构与模块分层

## 1. 目录与 Rust 模块组织

核心代码全部位于 `src/`，通过 Cargo Feature Flag 清晰拆分为全端客户端能力（`client-sync`）与云端多租户服务端能力（`cloud-server`）：

```text
src/
├── main.rs                  # CLI/公网/桌面 HTTP 入口（serve --mode public|local、license、purge-guests）
├── lib.rs                   # 模块导出、C FFI 与 Android JNI 桥接
├── server.rs                # 并发 HTTP 服务、双模式 RequestScope、安全/CSRF/Cookie 隔离与接口路由
├── account_store.rs         # 本地 SQLite 多档案持久化、owner_user_id 命名空间隔离与 JSON 备份
├── cloud_store.rs           # 公网多租户 SQLite（users/sessions/orders/ledger/sync/web_guest_records）
├── cloud_sync.rs            # ureq+rustls 客户端同步与认证代理（client-sync feature）
├── auth.rs                  # 手机号短信验证、PBKDF2 密码、邮箱/OAuth 强制绑手机与一键注销
├── payment.rs               # 支付宝 RSA2、微信支付 V3 AEAD、Apple JWS ES256 验签与 QR SVG
├── entitlement.rs           # Pro 30天/365天可叠加权益引擎、手机号规范化与商业配置
├── license.rs               # Ed25519 离线时长兑换码及离线权益令牌签发验证
├── billing.rs               # 签名 Webhook 验签与时长幂等入账
├── pwa.rs                   # /manifest.webmanifest、/sw.js、/robots.txt 与 /sitemap.xml
├── assessment_bank.rs       # 40/80/120/200 四档题库与 100,000+ 持续探索题生成器
├── assessment.rs            # 7 点量表计分、20 项子维度、八维活跃度、-A/-T 稳态与相似类型
├── export.rs                # 22 章 Word/PDF 导出、内容摘要缓存与 1080×1920 SVG 名片海报
├── ui_charts.rs             # 共享量表交互、SVG 八维柱状图、历史趋势图与档案状态序列化
├── web_css.rs / web_ui.rs   # 现代桌面浏览器 + 平板 Rail + 手机响应式 Web 渲染
├── app_css.rs / app_ui.rs   # 原生壳 WebView 固定视口窗口渲染（含 iOS/Android 合规分流与平板适配）
└── content/                 # 16 型百科、84+ 细分职业库、96 专栏、256 组关系引擎与团队分析
```

## 2. 双模式服务与多端渲染

- **公网模式（`ServerMode::Public`）**：通过 `mbti_sid`（云账号）与签名 `mbti_gid`（访客）严格隔离多访问者读写；所有只读内容页零库写入，确保公共浏览流畅且无写放大。
- **本地/端壳模式（`ServerMode::Local`）**：面向 Android / iOS / 离线桌面；未登录仅读写 `owner_user_id = 'guest'`，登录或切换云账号自动切换/合并命名空间并通过 `client-sync` 与公网服务增量同步，且移动端构建通过 `--no-default-features --features client-sync` 裁剪服务端依赖。
- **双渲染管线**：Web 视图提供标准中文桌面吸顶顶栏、多栏布局与响应式平板/手机导航；App 视图针对 WebView 提供固定视口、底部 Tab / 平板 Rail，以及按 User-Agent 严格区分 iOS（仅 StoreKit 2 非续期订阅）与 Android（支付宝 / 微信 / 兑换码）。

## 3. 导出与字体子集构建

- 导出缓存采用报告内容稳定 64 位摘要作为缓存键，避免手动维护内部版本号并在内容更新时自动失效。
- `scripts/rebuild_font_subset.sh` 扫描全部 `src/**/*.rs` 中文与符号字符并调用 `hb-subset` 从 `NotoSansSC-VF.ttf` 生成静态子集 `assets/fonts/NotoSansSC-MBTI.ttf`，供 PDF 与 DOCX 共同内嵌。
