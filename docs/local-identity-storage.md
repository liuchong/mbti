# 全端统一本地 SQLite 持久化与同步边界

## 1. 架构目标

桌面 Web、Android 与 iOS 全部统一使用本地 SQLite 文件（`mbti-profiles.sqlite3`）作为唯一权威业务数据源，不再以浏览器或 WebView 的 LocalStorage 存储关键用户档案、测评记录、关系簿、团队或成长数据。

- **桌面端**：默认存放于 `./data/mbti-profiles.sqlite3`（可通过环境变量 `MBTI_DATA_DIR` 指定）。
- **Android**：存放于应用私有目录 `filesDir/mbti-profiles.sqlite3`。
- **iOS**：存放于应用沙盒 `Application Support/mbti-profiles.sqlite3`。

LocalStorage 仅保留可丢弃的前端页面交互状态（如子屏位置与局部滚动记忆），并按稳定 `account_id` 隔离。

## 2. 数据库表结构

数据库启用 `PRAGMA foreign_keys = ON`、`WAL` 日志模式与 `busy_timeout`，包含以下业务表：

1. `local_accounts`：多虚拟档案身份、显示名、修订号及远端主体槽位（删除时自动保护最后一个档案不被误删）。
2. `app_state`：当前激活档案等设备级元数据。
3. `assessments`：持久报告 ID、人格代码、置信度、作答题量、完整答案串、修订号及同步状态。
4. `assessment_drafts`：按档案和目标题量保存的断点续答草稿（跨刷新、旋转和冷启动自动恢复）。
5. `circle_contacts`：个人关系簿记录（姓名/称呼、MBTI 类型、关系标签、备注）。
6. `team_workspaces`：2–8 人团队工作区及成员配置 JSON。
7. `growth_checkins`：30/90 天逐型成长行动任务的完成勾选状态。
8. `growth_notes`：日常情绪标签、场景与自我观察日记。
9. `entitlement_state`：商业版权益层级（`free` / `pro`）、状态（`active` / `expired` / `revoked`）、渠道、产品标识、购买与过期时间戳（故意排除于 JSON 备份导入导出之外）。
10. `entitlement_transactions`：幂等权益变更审计账本（按唯一 `event_id` 去重，记录激活、续期、到期与退款撤销流水）。
11. `sync_bindings` & `sync_outbox`：账号与远端同步提供者的绑定关系与增量待同步队列。

首次启动时会自动兼容迁移历史遗留的 `reports/*.answers` 文件；读取报告时优先从 SQLite `assessments` 加载完整作答，再回退检查 `.answers` 文件，保证跨设备导入备份后即可直接打开全部历史报告。

## 3. 全量 JSON 备份与校验恢复

通过 `/accounts` 页面或对应 HTTP 接口提供跨设备迁移能力：

- **导出备份**（`GET /accounts/backup.json`）：将当前库内全部档案、测评记录、草稿、关系簿、团队工作区、成长打卡与观察日记打包为结构化 JSON 下载。
- **事务级恢复**（`POST /accounts/restore`）：先严格反序列化与结构校验，确认有效后在单一 SQLite 事务内写入；遇到损坏或格式非法的 JSON 直接返回 400 错误，绝不破坏既有数据库。

## 4. 远端同步扩展边界

业务层通过 `AccountRepository` 操作本地数据，通过 `SyncProvider` 交换带修订号的领域记录，不直接同步原始 SQLite 二进制文件。后续接入云账号服务、WebDAV 或个人网盘时，只需实现同步适配器，无需改动测评计分、报告生成或页面路由。
