<p align="center">
  <img src="assets/mbti-logo.svg" width="560" alt="MBTI 人格足迹 Logo">
</p>

# MBTI

一个以 Rust 为主实现的免费 16 型人格探索与个人发展产品。测试、完整报告、人格专题、关系匹配、咨询内容和 Word/PDF 导出均可在本地直接使用，无登录、无付费墙。

> 本项目使用 MBTI 四维偏好作为自我反思语言，不构成心理诊断、招聘判断、医疗、法律或财务建议。

## 已实现

- 40 / 80 / 120 / 200 四档递进题量：核心偏好、跨场景复核、边界辨析、压力与反向校准
- 持久化本地身份：Android 使用 SQLite 保存人格、历史、草稿和完成深度；支持多个可命名虚拟账号，升级题量时复用旧答案
- 可接入同步架构：稳定实体 ID、修订号、同步绑定与 outbox，为后续服务端、WebDAV 或网盘适配器预留边界
- 首页与答题工作台分离；单题作答、阶段进度、上一题/下一题、刷新与旋转断点恢复
- 每题同时显示左右两段具体行为描述，使用含中间项的 7 点语义量表
- 持久化报告地址：`/report/{report_id}`
- 16 种人格总览与 16 个原创人格化身
- 16 个人格深度主页
- 每种人格 6 个专题：职业、学习、爱情、生活、交友、成长（共 96 个专题页）
- 16 × 16 关系组合（256 组），覆盖爱情、朋友、同事、学习和共同生活
- 职业、学习、人际、成长四类咨询服务说明页
- 四维理论页，重点说明“直觉 N”和“知觉 P”的区别
- Word 与 PDF 报告：首次点击生成并缓存，再次下载直接命中缓存
- 桌面端与移动端响应式布局、轻量动效和减少动画偏好支持

## 运行

```bash
cargo run
```

打开 <http://127.0.0.1:8080>。

常用入口：

- 80 题稳定复核：<http://127.0.0.1:8080/test?questions=80>
- 人格图鉴：<http://127.0.0.1:8080/types>
- INTP 示例：<http://127.0.0.1:8080/type/INTP>
- INTP × ENTJ 关系分析：<http://127.0.0.1:8080/compatibility/INTP/ENTJ>
- 咨询服务：<http://127.0.0.1:8080/services>
- 理论说明：<http://127.0.0.1:8080/theory>

## 验证

```bash
cargo fmt --check
cargo test
```

当前测试覆盖四档分阶段题库、四维配平、7 点量表、16 个人格及其 96 个专题页、完整 256 组关系矩阵、非法路由、导出内容完整性和 PDF Unicode 分段安全。

## Android

Android 客户端采用 Kotlin 原生壳、Rust 内嵌服务与受限 WebView，并使用独立的 App 屏幕渲染器。Web 与 Android 共享题库、内容模型、计分和报告数据，但不共享页面 DOM：Web 保持文档型阅读体验，Android 使用固定视口、屏幕栈、窗口式内容和局部滚动。架构、交互、安全边界与验收矩阵见 `docs/android.md`。

```bash
cd android
./gradlew app:assembleDebug
```

调试 APK 位于 `android/app/build/outputs/apk/debug/app-debug.apk`。

## 设计与产品文档

- `docs/product-design.md`

该文档包含公开产品调研、站点地图、原创角色系统、六类咨询内容契约、关系匹配模型、UI/动效规范、分阶段路线图和验收标准。

## 许可证

除另行标注的第三方资源外，本项目采用 [0号公共许可证（0PL）](https://license.pub/0pl/)，完整文本见 `LICENSE`。Noto 字体仍按 SIL Open Font License 1.1 使用，详见 `THIRD_PARTY_NOTICES.md`。
