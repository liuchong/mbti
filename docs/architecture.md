# 系统架构与模块分层

## 1. 目录与 Rust 模块组织

核心代码全部位于 `src/`，按职责清晰拆分为独立模块：

```text
src/
├── main.rs                  # 桌面端 CLI/HTTP 启动入口
├── lib.rs                   # 模块根导出、C FFI 与 Android JNI 桥接
├── server.rs                # 并发回环 HTTP 服务、平台分流、安全头、门禁检查与商业接口
├── account_store.rs         # 全端统一 SQLite 多档案持久化、5 类扩展业务表与 JSON 备份恢复
├── entitlement.rs           # Freemium / Pro 权益引擎、有效期与撤销状态机及商业配置
├── license.rs               # Ed25519 离线签名授权码签发与验证
├── billing.rs               # HMAC-SHA256 商业 Webhook 验签、幂等入账与自动发码
├── assessment_bank.rs       # 40/80/120/200 四档题库与 100,000+ 持续探索题生成器
├── assessment.rs            # 7 点量表计分、20 项子维度、八维活跃度、-A/-T 稳态与相似类型
├── export.rs                # 22 章 Word/PDF 导出、内容摘要缓存与 1080×1920 SVG 名片海报
├── ui_charts.rs             # 共享量表交互、SVG 八维柱状图、历史趋势图与档案状态序列化
├── web_css.rs / web_ui.rs   # 桌面浏览器文档型视图渲染
├── app_css.rs / app_ui.rs   # 移动端固定视口窗口型视图渲染
└── content/
    ├── mod.rs               # 内容聚合导出、原创化身资产与公共图标
    ├── types_data/          # 16 型深度心理百科（按四大阵营分文件）
    ├── careers/             # 84 个细分职业档案与 16 型求职/避坑/谈判/转行战略
    ├── topics/              # 16 × 6 = 96 篇深度专题（576 节）与 240 项成长行动任务
    ├── compatibility.rs     # 16 × 16 荣格型间关系引擎与 256 组双向/五场景/修复分析
    ├── compare.rs           # 双型并排对比器与 12 组常见易混辨析
    └── team.rs              # 2–8 人团队动力学与八维覆盖/盲区分析引擎
```

## 2. 双渲染管线

桌面 Web 与移动 App 共用所有底层模型、计分引擎、内容库、SQLite 存储与导出管线，但按请求 `User-Agent` 明确分流渲染：

- **Web 视图**（`web_ui.rs` + `web_css.rs`）：顶部导航 + 编辑感多栏文档流，面向宽屏深度阅读与鼠标操作。
- **App 视图**（`app_ui.rs` + `app_css.rs`）：固定顶部栏 + 4 标签底部栏 + 子屏切换与局部滚动记忆，专为触控与小屏视口设计。

## 3. 导出与字体子集构建

- 导出缓存采用报告内容稳定 64 位摘要作为缓存键，避免手动维护内部版本号并在内容更新时自动失效。
- `scripts/rebuild_font_subset.sh` 扫描全部 `src/**/*.rs` 中文与符号字符并调用 `hb-subset` 从 `NotoSansSC-VF.ttf` 生成静态子集 `assets/fonts/NotoSansSC-MBTI.ttf`，供 PDF 与 DOCX 共同内嵌。
