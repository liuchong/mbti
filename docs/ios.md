# MBTI iOS / iPadOS 原生壳与构建指南

## 1. 架构概述

iOS / iPadOS 客户端采用“原生 Swift 壳 + Rust C FFI 静态库（`client-sync` 特性裁剪）+ `WKWebView`”架构，支持 iPhone 及 iPad Split View / Slide Over 响应式布局。

- **工程管理**：Swift + `XcodeGen`（`ios/project.yml`）
- **FFI 接口**：`mbti_start_server(data_dir, cloud_base_url)`、`mbti_stop_server()`、`mbti_sync_now()`、`mbti_has_cloud_session()`、`mbti_clear_cloud_session()`、`mbti_submit_apple_tx(jws)`，由 `src/lib.rs` 导出 C ABI
- **数据目录**：`Application Support/mbti/mbti-profiles.sqlite3`（并标记 `isExcludedFromBackup = true`）

## 2. StoreKit 2 非续期订阅与账号合规

- **商品定义**：在 `StoreKit/MBTI.storekit` 中配置两个 **Non-Renewing Subscription**：
  - `com.liuchong.mbti.pass.30d`（¥9.90 / 30 天）
  - `com.liuchong.mbti.pass.365d`（¥39.90 / 365 天）
- **绑定当前平台账号**：iOS 端在 `/pro` 严格隐藏所有第三方支付与兑换码入口，仅展示 Apple 官方购买。购买前强制校验 `RustBridge.hasCloudSession()`（未登录直接跳转 `/auth`）；Apple 购买成功后提取 `verification.jwsRepresentation` 提交后端 `POST /api/pay/apple/verify` 验签并将时长叠加到**当前登录平台账号**，仅在服务端返回成功后执行 `transaction.finish()`。
- **防跨账号重放与可切换性**：因为使用非续期时长商品而非绑定单一 Apple ID 的永久买断/自动订阅，同一 Apple ID 在用户切换平台账号后仍可独立购买叠加；同时后端按 Apple `transactionId` 严格去重，拒绝同一交易被第二个账号重复领取。

## 3. 安全、分屏与测试

- `WebShellViewController.swift` 监听前后台切换自动触发云同步，并在 `viewWillTransition` 与安全区变化时实时向网页注入 `compact` / `medium` / `expanded` 视口层级。
- `NavigationPolicy.swift` 与 `NavigationPolicyTests.swift` 严格验证本地回环源限制、全路由白名单与 `mbti-billing://purchase?sku=pass_30d|pass_365d` 解析边界。
