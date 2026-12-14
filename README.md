<p align="center">
  <img src="assets/mbti-logo.svg" width="560" alt="MBTI 人格足迹 Logo">
</p>

# MBTI

以 Rust 为核心实现的跨平台 16 型人格深度测评、职业规划、关系协同与个人成长应用，原生覆盖桌面 Web、Android 与 iOS。离线优先、本地 SQLite 统一持久化，支持免费体验层与 Pro 专业版权益分层。

> 本应用以荣格认知功能与四维偏好作为自我理解与沟通协同语言，不构成临床心理诊断、招聘淘汰依据、医疗、法律或财务建议。

## 核心能力

- **四档递进与无限持续测评**：40 / 80 / 120 / 200 四档分层（核心偏好 → 跨场景复核 → 边界辨析 → 压力与反向校准），完成 200 题后开放每轮 20 题持续探索；自动保证前 100,000 题内容组合不重复、四维配平与反方向题计分一致。
- **精细化心理画像**：7 点双极语义量表计分，输出四维主偏好、20 项子维度（含反偏好特征识别）、荣格八维认知功能活跃度、`-A/-T` 跨场景稳态评估以及低清晰度边界下的相似类型候选。
- **16 型深度心理百科**：涵盖核心驱动力、公开与私下状态反差、决策机制、核心优势与过度使用盲点、意识四维与 5–8 位阴影功能、Loop/Grip 失衡预警与脱困协议、沟通偏好、职场角色与 6 位带风格解构的参考人物。
- **职业探索与 16 型求职战略**：内置 84 个覆盖 10 大行业领域的细分职业档案，支持行业/关键偏好/关键词检索与个人适配度评估；每种人格独立配备推荐职业路径、岗位避坑与工作重塑、领导与向上管理、简历 STAR 与面试叙事、薪资谈判及 3 项低成本转行实验。
- **96 个逐型定制深度专题**：16 种人格 × 职业、学习、爱情、生活、交友、成长 6 大主题，共 576 节结构化深度指南与 240 项 30/90 天成长行动任务。
- **16 × 16 荣格型间关系引擎（256 组全深度）**：精确映射 16 类荣格型间关系与 5 档协调度定级，提供对称五维评分、非对称 `A → B` 与 `B → A` 双向沟通手册、高频误解翻译对照、职场上下级/同事/合伙分工方案、爱情/朋友/同事/共同学习/共同生活五场景专属相处法则、4 步冲突修复脚本与 16 型分层榜单。
- **双型并排对比与 12 组易混辨析**：任意双型在决策、信息、压力、沟通等 8 维直列对照，并附 5 道情境自检题与常见易混对预设。
- **关系簿与 2–8 人团队动力学**：记录身边伙伴的人格与关系标签，自动汇总 2–8 人团队的四维分布、四大职能占比、八维功能覆盖与缺失盲区警告、最佳拍档与张力对、会议/决策与分工建议。
- **成长打卡、观察日记与历史趋势**：30/90 天逐型任务打卡、情绪与情境观察记录，以及多轮历史测评的 SVG 维度演变趋势图。
- **22 章杂志级报告导出与高清名片**：支持 Word（`.docx`）与 PDF 完整 22 章报告导出，按内容摘要自动缓存复用；内嵌按全仓字形裁剪的开源中文字体子集，保证零缺字且体积可控（PDF ≤ 5MB，DOCX ≤ 2MB）；同步支持 1080×1920 自包含高清 SVG 名片海报导出。
- **全端统一本地 SQLite 与 JSON 备份**：桌面 Web、Android、iOS 全部使用同一套 SQLite 多档案持久化模型，支持多虚拟档案切换、草稿断点恢复与全量 JSON 备份导出/校验还原，并预留远端同步提供者接口。
- **清晰商业化分层与内购/授权闭环**：内置 `EntitlementProvider` 权益引擎、交易审计账本（`entitlement_transactions`）、`/pro` 权益中心、`/privacy` 隐私政策与 `/terms` 服务条款；支持 **Apple StoreKit 2**、**Google Play Billing 7**、**Ed25519 离线签名授权码**及 **HMAC-SHA256 Webhook** 验单激活，并支持订阅到期自动降级与退款撤销。

## 本地运行（桌面 Web）

```bash
cargo run --release
```

默认监听 `http://127.0.0.1:8080`。可通过环境变量定制运行参数：

- `MBTI_ADDR`：监听地址（默认 `127.0.0.1:8080`）
- `MBTI_DATA_DIR`：本地 SQLite 与导出缓存目录（默认 `./data`）
- `MBTI_DEFAULT_TIER`：未购置权益时的默认层级（`free` 或 `pro`，商用默认 `free`）
- `MBTI_ALLOW_PREVIEW_SWITCH`：是否显示开发期 Free/Pro 视角切换开关（默认关闭）
- `MBTI_LICENSE_PUBKEY_HEX` / `MBTI_LICENSE_SIGNING_KEY_HEX`：Ed25519 离线签名授权码验证公钥与签发私钥（可通过 `cargo run -- license keygen/issue/verify` 管理）
- `MBTI_BILLING_WEBHOOK_SECRET`：Web 支付订单 Webhook（`POST /api/billing/webhook`）HMAC-SHA256 验签密钥
- `MBTI_CHECKOUT_ANNUAL_URL` / `MBTI_CHECKOUT_LIFETIME_URL` / `MBTI_CUSTOMER_PORTAL_URL` / `MBTI_SUPPORT_EMAIL`：可选 Web 结账外链、订阅管理门户与售后联系邮箱

常用路由：

- 首页与我的人格：`http://127.0.0.1:8080/`
- 测评工作台：`http://127.0.0.1:8080/test?questions=80`
- 16 型人格图鉴：`http://127.0.0.1:8080/types`
- 职业探索库：`http://127.0.0.1:8080/careers`
- 16 × 16 关系分析：`http://127.0.0.1:8080/compatibility/INTP/ENTJ`
- 双型对比与易混辨析：`http://127.0.0.1:8080/compare/INTP/INTJ`
- 我的关系簿：`http://127.0.0.1:8080/circle`
- 团队动力学：`http://127.0.0.1:8080/team`
- 成长打卡与日记：`http://127.0.0.1:8080/journal`
- 多档案与 JSON 备份：`http://127.0.0.1:8080/accounts`
- 专业版权益：`http://127.0.0.1:8080/pro`
- 隐私与边界：`http://127.0.0.1:8080/privacy`
- 服务条款与续费说明：`http://127.0.0.1:8080/terms`

## Android 与 iOS 客户端

- **Android**：原生 Kotlin 壳 + Rust JNI 内嵌回环服务 + 独立 App 固定视口渲染器，详细架构见 [`docs/android.md`](docs/android.md)。
  ```bash
  cd android
  ./gradlew testDebugUnitTest assembleDebug
  ```
  调试安装包输出在 `android/app/build/outputs/apk/debug/app-debug.apk`。
- **iOS**：原生 Swift / WKWebView 壳 + Rust C FFI 内嵌服务 + 独立 App 固定视口渲染器，详细架构见 [`docs/ios.md`](docs/ios.md)。

## 字体子集与验证

修改 Rust 源码中的中文文案后，可使用 HarfBuzz 重新生成内嵌中文字体子集，确保 PDF/Word 报告 100% 零缺字：

```bash
./scripts/rebuild_font_subset.sh
```

完整代码质量与自动化测试：

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## 文档目录

- [`docs/product-design.md`](docs/product-design.md)：完整产品与内容设计规范
- [`docs/architecture.md`](docs/architecture.md)：模块化 Rust 内核、双渲染视图与商业权益架构
- [`docs/local-identity-storage.md`](docs/local-identity-storage.md)：全端统一本地 SQLite 持久化与备份/同步边界
- [`docs/android.md`](docs/android.md)：Android 原生壳、JNI 与构建说明
- [`docs/ios.md`](docs/ios.md)：iOS 原生壳、C FFI 与打包说明
- [`docs/personality-avatar-system.md`](docs/personality-avatar-system.md)：16 型原创动物/生物化身视觉体系

## 许可证

除另行标注的第三方资源外，本项目采用 [0号公共许可证（0PL）](https://license.pub/0pl/)，完整文本见 `LICENSE`。Noto 字体遵循 SIL Open Font License 1.1，详见 `THIRD_PARTY_NOTICES.md`。
