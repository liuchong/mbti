# MBTI iOS 原生壳与构建指南

## 1. 架构概述

iOS 客户端采用“原生 Swift 壳 + Rust C FFI 静态库 + `WKWebView`”架构，与 Android 共享同一套 Rust 业务逻辑、统一 SQLite 存储和 App 固定视口渲染器。

- **语言与工程管理**：Swift + `XcodeGen`（`ios/project.yml`）
- **FFI 接口**：`mbti_start_server(data_dir)` 与 `mbti_stop_server()`，由 `src/lib.rs` 导出 C ABI
- **数据目录**：应用沙盒 `Application Support/mbti-profiles.sqlite3`

## 2. 安全与文件下载

- `NavigationPolicy.swift` 严格限制回环源 `http://127.0.0.1:{port}`，并维护与 Android 完全一致的冷启动恢复路由白名单。
- `WebShellViewController.swift` 注入 `MBTIApp/1.0` User-Agent 以启用固定视口 App 视图，并通过 `WKDownload` + `UIActivityViewController` 接管 `.docx`、`.pdf`、`.svg` 名片和 `.json` 备份文件的本地下载与系统分享。

## 3. 构建与测试

```bash
cd ios
xcodegen generate
xcodebuild test -project MBTI.xcodeproj -scheme MBTI -destination 'platform=iOS Simulator,name=iPhone 16'
```
