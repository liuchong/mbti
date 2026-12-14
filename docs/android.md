# MBTI Android 原生壳与构建指南

## 1. 架构概述

Android 客户端采用“轻量 Kotlin 原生壳 + Rust JNI 动态库 + 受限系统 WebView”架构，离线即可完整运行全部测评、内容百科、关系引擎、团队分析、成长记录与报告导出能力。

- **Application ID**：`com.liuchong.mbti`
- **最低系统版本**：Android 8.0（API 26）
- **目标 SDK**：Android 15（API 35）
- **核心 ABI**：`arm64-v8a`（真机主架构）与 `x86_64`

Rust 动态库（`libmbti.so`）在进程内只启动一次，绑定 `127.0.0.1` 随机端口并持久化数据到 `filesDir/mbti-profiles.sqlite3`。WebView 携带专用 `MBTIApp/1.0` User-Agent，触发 Rust 服务端返回固定视口、4 标签底部栏与多子屏切换的 App 专用页面树。

## 2. 安全与路由白名单

- `NavigationPolicy` 仅放行当前进程的 `http://127.0.0.1:{port}` 来源，外部 `https` 链接移交系统浏览器，拦截非预期 scheme。
- 禁用 `allowFileAccess`、`allowContentAccess`、`MIXED_CONTENT` 与多窗口，不暴露宽泛 JS Bridge。
- 冷启动路径恢复白名单涵盖全部正式应用路由：
  `/`、`/test`、`/report/*`、`/types`、`/type/*`、`/careers`、`/careers/*`、`/compatibility`、`/compatibility/*`、`/compare`、`/compare/*`、`/circle`、`/team`、`/journal`、`/history`、`/accounts`、`/services`、`/services/*`、`/theory`、`/pro`、`/privacy`、`/terms`。
- 集成 `Google Play Billing Library 7`（`PlayBillingManager`）：支持 `com.liuchong.mbti.pro.annual` 订阅与 `com.liuchong.mbti.pro.lifetime` 一次性买断、自动确认交易、恢复购买及与本地 Rust JNI 同步；无 Google Play 服务设备自动引导使用离线签名授权码。

## 3. 下载、分享与内嵌字体

- `MainActivity` 拦截带 `Content-Disposition` 的本地下载请求，支持 `.docx`、`.pdf`、`.svg` 名片与 `.json` 备份文件写入应用缓存目录，并规范 MIME 类型后通过 `FileProvider` 拉起系统分享/保存面板。
- PDF 与 Word 导出使用编译期打包的 `assets/fonts/NotoSansSC-MBTI.ttf` 子集字体，不依赖手机厂商预装中文字体。

## 4. 本地构建与单元测试

```bash
cd android
./gradlew testDebugUnitTest assembleDebug
```

- JVM 单元测试验证 `NavigationPolicy` 的回环来源限制、查询与锚点恢复及全部新路由白名单。
- 构建完成后调试 APK 位于 `android/app/build/outputs/apk/debug/app-debug.apk`，可直接安装至 Android 真机体验。
