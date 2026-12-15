# MBTI Android 原生壳与构建指南

## 1. 架构概述

Android 客户端采用“轻量 Kotlin 原生壳 + Rust JNI 动态库（`client-sync` 特性裁剪）+ 受限系统 WebView”架构，支持手机、平板及折叠屏动态分屏。

- **Application ID**：`com.liuchong.mbti`
- **最低系统版本**：Android 8.0（API 26） · **目标 SDK**：Android 15（API 35）
- **核心 ABI**：`arm64-v8a`、`x86_64`

Rust 动态库（`libmbti.so`）启动时接收 `filesDir` 与 `BuildConfig.MBTI_CLOUD_BASE_URL`，WebView 携带 `MBTIApp/1.0 (Android)` 标识，`MainActivity` 根据窗口宽度注入 `compact` / `medium` / `expanded` 响应式层级以启用平板侧边导航与双栏视图。

## 2. 支付与商店合规（国内安卓渠道直连）

- 完全移除 Google Play Billing 依赖（不依赖 GMS/Google Play Services），适配华为、小米、OPPO、vivo、荣耀、应用宝等国内安卓应用商店以及官网直接分发。
- 在 `/pro` 页面通过后端订单 API 发起 **支付宝** / **微信支付** 结账或展示二维码，点击拉起时经 `NavigationPolicy` 校验白名单 scheme（`mbti-pay://` → `https://` / `alipays://` / `weixin://`）调用系统 App 或浏览器完成支付，回切 App 后自动同步刷新云端有效期；同时支持 Ed25519 时长兑换码。

## 3. 安全、分享与离线同步

- `NavigationPolicy` 仅信任当前进程 `http://127.0.0.1:{port}` 来源，冷启动路由恢复白名单含 `/auth`、`/pro`、`/accounts` 等全部正式路由。
- 拦截带 `Content-Disposition` 的 `.docx`、`.pdf`、`.svg`、`.json` 下载并通过 `FileProvider` 拉起系统分享；导出文档内嵌全仓静态编译裁剪的 Noto Sans SC 字体子集。
- `onResume` 与 `mbti-sync://now` 自动触发 `RustBridge.syncNow()` 与云端保持双向一致。

## 4. 本地构建与单元测试

```bash
cd android
./gradlew testDebugUnitTest assembleDebug
```

构建前需配置好 Android NDK 与目标环境 OpenJDK 21，可附带 `-PMBTI_CLOUD_BASE_URL=https://your-api.example.com` 注入云端 API 基址。
