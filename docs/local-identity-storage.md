# 全端统一持久化与账号同步设计

## 1. 客户端本地与云端双层架构

桌面 Web 浏览器直接访问公网模式 HTTP/HTML 服务；Android、iOS 与桌面离线端在本地保留 `mbti-profiles.sqlite3` 实现离线秒开，并在登录云账号后经 HTTPS 与公网多租户库 `mbti-cloud.sqlite3` 双向增量同步。

- **桌面/服务端**：本地库 `./data/mbti-profiles.sqlite3`，公网多租户库 `./data/mbti-cloud.sqlite3`（均可通过 `--data-dir` / `MBTI_DATA_DIR` 指定）。
- **Android**：`filesDir/mbti-profiles.sqlite3`（已排除出系统明文备份）。
- **iOS / iPadOS**：`Application Support/mbti/mbti-profiles.sqlite3`（设置 `isExcludedFromBackup = true`）。

## 2. 本地 SQLite 多账号命名空间隔离

`local_accounts` 新增 `owner_user_id` 列（未登录游客统一归属 `'guest'`，登录云账号后按 `'usr_...'` 严格隔离）：

1. 切换或退出云账号时，`active_owner_user_id` 切换指向新主体槽位，绝不泄漏上一位用户的档案、测评与关系数据。
2. 当游客身份下存有离线测评/档案，首次登录新云账号时自动把游客槽位安全合并至该 `usr_...` 主体并上推云端。
3. 本机同时通过 `cloud_entitlement_cache` 持久化经 Ed25519 签名的 `SignedEntitlementPayload`，实现离线环境下对未到期 Pro 权限的防篡改本地核验。

## 3. 公网多租户 SQLite 核心表

`src/cloud_store.rs` 采用 WAL 模式管理 10 张多租户表：`users`（手机号实名主键、规范化唯一活跃键、`deleted_at` 软/实删释放手机号）、`user_oauth_bindings`、`verification_codes`（散列存储、cooldown 与 5 次错误锁定）、`pending_auth_tickets`（强制绑手机临时票据）、`user_sessions`（Bearer/HttpOnly 散列会话）、`user_entitlements`（统一到期时间戳与版本号）、`payment_orders`、`entitlement_ledger`（幂等流水账本）、`cloud_sync_records`（按 `domain + entity_id` 游标增量同步与 tombstone）和 `web_guest_records`。

## 4. 全量 JSON 备份与一键注销

- 免费且不限账号状态提供 `GET /accounts/backup.json` 与 `POST /accounts/restore` 事务级校验恢复（不含任何权限/凭证字段）。
- `POST /api/auth/delete-account` 在校验短信验证码与 `"注销账号"` 确认口令后，擦除 `cloud_sync_records`、撤销所有 `user_sessions`、清空 `phone_active_key`/`email_active_key`，保证同一手机号可立即重新注册全新账号。
