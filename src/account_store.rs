use rusqlite::{params, Connection, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub const LOCAL_PROVIDER: &str = "local-sqlite";
pub const GUEST_OWNER_ID: &str = "guest";
static ID_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalAccount {
    pub id: String,
    pub display_name: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub revision: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredAssessment {
    pub report_id: String,
    pub account_id: String,
    pub kind: String,
    pub confidence: u8,
    pub question_count: usize,
    pub answers: HashMap<String, i32>,
    pub completed_at: i64,
    pub revision: i64,
    pub sync_state: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssessmentDraft {
    pub account_id: String,
    pub question_count: usize,
    pub step: usize,
    pub answers: HashMap<String, i32>,
    pub updated_at: i64,
    pub revision: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CircleContact {
    pub id: String,
    pub account_id: String,
    pub name: String,
    pub relation_role: String,
    pub kind: String,
    pub note: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub revision: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamMember {
    pub name: String,
    pub role: String,
    pub kind: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamWorkspace {
    pub id: String,
    pub account_id: String,
    pub name: String,
    pub members: Vec<TeamMember>,
    pub created_at: i64,
    pub updated_at: i64,
    pub revision: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrowthPlan {
    pub account_id: String,
    pub kind: String,
    pub started_at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrowthCheckin {
    pub account_id: String,
    pub kind: String,
    pub task_id: String,
    pub completed: bool,
    #[serde(default)]
    pub proof_note: String,
    #[serde(default)]
    pub feeling: String,
    #[serde(default)]
    pub completed_at: i64,
    pub updated_at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrowthNote {
    pub id: String,
    pub account_id: String,
    pub category: String,
    pub energy_level: String,
    pub title: String,
    pub body: String,
    pub created_at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntitlementTransaction {
    pub id: String,
    pub event_id: Option<String>,
    pub provider: String,
    pub plan_code: String,
    pub product_id: String,
    pub action: String,
    pub receipt_ref: String,
    pub purchased_at: i64,
    pub expires_at: Option<i64>,
    pub note: String,
    pub created_at: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AccountBackupBundle {
    pub format: String,
    pub exported_at: i64,
    pub active_account_id: String,
    pub accounts: Vec<LocalAccount>,
    pub assessments: Vec<StoredAssessment>,
    pub drafts: Vec<AssessmentDraft>,
    pub circle_contacts: Vec<CircleContact>,
    pub teams: Vec<TeamWorkspace>,
    #[serde(default)]
    pub growth_plans: Vec<GrowthPlan>,
    pub growth_checkins: Vec<GrowthCheckin>,
    pub growth_notes: Vec<GrowthNote>,
}

#[derive(Clone, Debug)]
pub struct AccountSnapshot {
    pub active: LocalAccount,
    pub accounts: Vec<LocalAccount>,
    pub assessments: Vec<StoredAssessment>,
    pub best: Option<StoredAssessment>,
    pub drafts: Vec<AssessmentDraft>,
    pub circle_contacts: Vec<CircleContact>,
    pub teams: Vec<TeamWorkspace>,
    pub growth_plans: Vec<GrowthPlan>,
    pub growth_checkins: Vec<GrowthCheckin>,
    pub growth_notes: Vec<GrowthNote>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BackupImportSummary {
    pub accounts_imported: usize,
    pub assessments_imported: usize,
    pub contacts_imported: usize,
    pub teams_imported: usize,
    pub checkins_imported: usize,
    pub notes_imported: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredAuthSession {
    pub user_id: String,
    pub token: String,
    pub phone_masked: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub nickname: String,
    #[serde(default)]
    pub has_password: bool,
    pub expires_at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudEntitlementCache {
    pub user_id: String,
    pub phone_masked: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub nickname: String,
    #[serde(default)]
    pub has_password: bool,
    pub plan_code: String,
    pub access_expires_at: Option<i64>,
    #[serde(default)]
    pub signed_token: String,
    pub updated_at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudSyncItem {
    pub entity_type: String,
    pub entity_id: String,
    pub revision: i64,
    pub deleted: bool,
    pub payload_json: String,
    pub updated_at: i64,
    #[serde(default)]
    pub server_seq: i64,
}

/// Storage contract used by the assessment and personal development domains.
/// A future remote server, WebDAV, or cloud-drive adapter can satisfy this same
/// contract without changing scoring, reports, or UI routing.
pub trait AccountRepository {
    fn snapshot(&self) -> rusqlite::Result<AccountSnapshot>;
    fn create_account(&self, display_name: &str) -> rusqlite::Result<LocalAccount>;
    fn rename_account(&self, account_id: &str, display_name: &str) -> rusqlite::Result<()>;
    fn switch_account(&self, account_id: &str) -> rusqlite::Result<()>;
    fn delete_account(&self, account_id: &str) -> rusqlite::Result<()>;
    fn record_assessment(&self, assessment: &StoredAssessment) -> rusqlite::Result<()>;
    fn save_draft(&self, draft: &AssessmentDraft) -> rusqlite::Result<()>;
    fn clear_draft(&self, account_id: &str, question_count: usize) -> rusqlite::Result<()>;
    fn add_circle_contact(
        &self,
        account_id: &str,
        name: &str,
        relation_role: &str,
        kind: &str,
        note: &str,
    ) -> rusqlite::Result<CircleContact>;
    fn delete_circle_contact(&self, account_id: &str, contact_id: &str) -> rusqlite::Result<()>;
    fn save_team_workspace(
        &self,
        account_id: &str,
        name: &str,
        members: &[TeamMember],
    ) -> rusqlite::Result<TeamWorkspace>;
    fn delete_team_workspace(&self, account_id: &str, team_id: &str) -> rusqlite::Result<()>;
    fn start_growth_plan(&self, account_id: &str, kind: &str) -> rusqlite::Result<GrowthPlan>;
    fn reset_growth_plan(&self, account_id: &str, kind: &str) -> rusqlite::Result<()>;
    fn record_growth_checkin(
        &self,
        account_id: &str,
        kind: &str,
        task_id: &str,
        completed: bool,
        proof_note: &str,
        feeling: &str,
    ) -> rusqlite::Result<()>;
    fn add_growth_note(
        &self,
        account_id: &str,
        category: &str,
        energy_level: &str,
        title: &str,
        body: &str,
    ) -> rusqlite::Result<GrowthNote>;
    fn delete_growth_note(&self, account_id: &str, note_id: &str) -> rusqlite::Result<()>;
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct SyncRecord {
    pub entity_type: String,
    pub entity_id: String,
    pub revision: i64,
    pub payload: Vec<u8>,
}

/// Adapter seam for later account servers and user-selected cloud storage.
/// Implementations exchange structured domain records rather than raw database files.
#[allow(dead_code)]
pub trait SyncProvider: Send + Sync {
    fn provider_id(&self) -> &'static str;
    fn push(&self, records: &[SyncRecord]) -> Result<(), String>;
    fn pull(&self, cursor: Option<&str>) -> Result<(Vec<SyncRecord>, Option<String>), String>;
}

#[derive(Clone, Debug)]
pub struct SqliteAccountRepository {
    path: PathBuf,
}

impl SqliteAccountRepository {
    pub fn new(path: impl AsRef<Path>) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
        }
    }

    pub fn initialize(&self) -> rusqlite::Result<()> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;
        }
        let mut connection = self.open()?;
        let tx = connection.transaction()?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS local_accounts (
               id TEXT PRIMARY KEY,
               display_name TEXT NOT NULL,
               created_at INTEGER NOT NULL,
               updated_at INTEGER NOT NULL,
               revision INTEGER NOT NULL DEFAULT 1,
               provider TEXT NOT NULL DEFAULT 'local-sqlite',
               remote_subject TEXT,
               sync_state TEXT NOT NULL DEFAULT 'local'
             );
             CREATE TABLE IF NOT EXISTS app_state (
               key TEXT PRIMARY KEY,
               value TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS assessments (
               report_id TEXT PRIMARY KEY,
               account_id TEXT NOT NULL REFERENCES local_accounts(id) ON DELETE CASCADE,
               kind TEXT NOT NULL,
               confidence INTEGER NOT NULL,
               question_count INTEGER NOT NULL,
               answers TEXT NOT NULL,
               completed_at INTEGER NOT NULL,
               updated_at INTEGER NOT NULL,
               revision INTEGER NOT NULL DEFAULT 1,
               sync_state TEXT NOT NULL DEFAULT 'pending'
             );
             CREATE INDEX IF NOT EXISTS assessments_account_completed
               ON assessments(account_id, completed_at DESC);
             CREATE TABLE IF NOT EXISTS assessment_drafts (
               account_id TEXT NOT NULL REFERENCES local_accounts(id) ON DELETE CASCADE,
               question_count INTEGER NOT NULL,
               step INTEGER NOT NULL,
               answers TEXT NOT NULL,
               updated_at INTEGER NOT NULL,
               revision INTEGER NOT NULL DEFAULT 1,
               sync_state TEXT NOT NULL DEFAULT 'pending',
               PRIMARY KEY(account_id, question_count)
             );
             CREATE TABLE IF NOT EXISTS circle_contacts (
               id TEXT PRIMARY KEY,
               account_id TEXT NOT NULL REFERENCES local_accounts(id) ON DELETE CASCADE,
               name TEXT NOT NULL,
               relation_role TEXT NOT NULL,
               kind TEXT NOT NULL,
               note TEXT NOT NULL DEFAULT '',
               created_at INTEGER NOT NULL,
               updated_at INTEGER NOT NULL,
               revision INTEGER NOT NULL DEFAULT 1,
               sync_state TEXT NOT NULL DEFAULT 'pending'
             );
             CREATE INDEX IF NOT EXISTS circle_contacts_account
               ON circle_contacts(account_id, updated_at DESC);
             CREATE TABLE IF NOT EXISTS team_workspaces (
               id TEXT PRIMARY KEY,
               account_id TEXT NOT NULL REFERENCES local_accounts(id) ON DELETE CASCADE,
               name TEXT NOT NULL,
               members_json TEXT NOT NULL,
               created_at INTEGER NOT NULL,
               updated_at INTEGER NOT NULL,
               revision INTEGER NOT NULL DEFAULT 1,
               sync_state TEXT NOT NULL DEFAULT 'pending'
             );
             CREATE INDEX IF NOT EXISTS team_workspaces_account
               ON team_workspaces(account_id, updated_at DESC);
             CREATE TABLE IF NOT EXISTS growth_plans (
               account_id TEXT NOT NULL REFERENCES local_accounts(id) ON DELETE CASCADE,
               kind TEXT NOT NULL,
               started_at INTEGER NOT NULL,
               PRIMARY KEY(account_id, kind)
             );
             CREATE TABLE IF NOT EXISTS growth_checkins (
               account_id TEXT NOT NULL REFERENCES local_accounts(id) ON DELETE CASCADE,
               kind TEXT NOT NULL,
               task_id TEXT NOT NULL,
               completed INTEGER NOT NULL DEFAULT 0,
               proof_note TEXT NOT NULL DEFAULT '',
               feeling TEXT NOT NULL DEFAULT '',
               completed_at INTEGER NOT NULL DEFAULT 0,
               updated_at INTEGER NOT NULL,
               PRIMARY KEY(account_id, kind, task_id)
             );
             CREATE TABLE IF NOT EXISTS growth_notes (
               id TEXT PRIMARY KEY,
               account_id TEXT NOT NULL REFERENCES local_accounts(id) ON DELETE CASCADE,
               category TEXT NOT NULL,
               energy_level TEXT NOT NULL,
               title TEXT NOT NULL,
               body TEXT NOT NULL,
               created_at INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS growth_notes_account
               ON growth_notes(account_id, created_at DESC);
             CREATE TABLE IF NOT EXISTS entitlement_state (
               key TEXT PRIMARY KEY,
               value TEXT NOT NULL,
               updated_at INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS entitlement_transactions (
               id TEXT PRIMARY KEY,
               event_id TEXT UNIQUE,
               provider TEXT NOT NULL,
               plan_code TEXT NOT NULL,
               product_id TEXT NOT NULL DEFAULT '',
               action TEXT NOT NULL,
               receipt_ref TEXT NOT NULL,
               purchased_at INTEGER NOT NULL,
               expires_at INTEGER,
               note TEXT NOT NULL DEFAULT '',
               created_at INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS entitlement_tx_created
               ON entitlement_transactions(created_at DESC);
             CREATE TABLE IF NOT EXISTS sync_bindings (
               account_id TEXT NOT NULL REFERENCES local_accounts(id) ON DELETE CASCADE,
               provider TEXT NOT NULL,
               remote_subject TEXT NOT NULL,
               cursor TEXT,
               last_synced_at INTEGER,
               PRIMARY KEY(account_id, provider)
             );
             CREATE TABLE IF NOT EXISTS sync_outbox (
               id INTEGER PRIMARY KEY AUTOINCREMENT,
               account_id TEXT NOT NULL,
               entity_type TEXT NOT NULL,
               entity_id TEXT NOT NULL,
               revision INTEGER NOT NULL,
               operation TEXT NOT NULL,
               created_at INTEGER NOT NULL,
               UNIQUE(entity_type, entity_id, revision)
             );
             CREATE TABLE IF NOT EXISTS auth_session_state (
               key TEXT PRIMARY KEY,
               value TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS cloud_entitlement_cache (
               user_id TEXT PRIMARY KEY,
               phone_masked TEXT NOT NULL DEFAULT '',
               email TEXT NOT NULL DEFAULT '',
               nickname TEXT NOT NULL DEFAULT '',
               has_password INTEGER NOT NULL DEFAULT 0,
               plan_code TEXT NOT NULL DEFAULT 'free',
               access_expires_at INTEGER,
               signed_token TEXT NOT NULL DEFAULT '',
               updated_at INTEGER NOT NULL
             );",
        )?;
        ensure_local_account_columns(&tx)?;
        ensure_growth_checkin_columns(&tx)?;
        ensure_default_account(&tx)?;
        tx.commit()
    }

    fn open(&self) -> rusqlite::Result<Connection> {
        let connection = Connection::open(&self.path)?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.busy_timeout(std::time::Duration::from_secs(3))?;
        Ok(connection)
    }

    pub fn active_owner_user_id(&self) -> String {
        self.open()
            .ok()
            .map(|c| active_owner_user_id(&c))
            .unwrap_or_else(|| GUEST_OWNER_ID.to_string())
    }

    pub fn save_auth_session(&self, session: &StoredAuthSession) -> rusqlite::Result<()> {
        let json = serde_json::to_string(session)
            .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
        let mut connection = self.open()?;
        let tx = connection.transaction()?;
        tx.execute(
            "INSERT INTO auth_session_state(key,value) VALUES('active_session',?1)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![json],
        )?;
        switch_owner_user_tx(&tx, &session.user_id)?;
        tx.commit()
    }

    pub fn load_auth_session(&self) -> rusqlite::Result<Option<StoredAuthSession>> {
        let connection = self.open()?;
        let raw: Option<String> = connection
            .query_row(
                "SELECT value FROM auth_session_state WHERE key='active_session'",
                [],
                |row| row.get(0),
            )
            .optional()?;
        let Some(raw) = raw else {
            return Ok(None);
        };
        let parsed = serde_json::from_str::<StoredAuthSession>(&raw).ok();
        if let Some(ref s) = parsed {
            if s.expires_at > 0 && unix_time() >= s.expires_at {
                return Ok(None);
            }
        }
        Ok(parsed)
    }

    pub fn clear_auth_session(&self) -> rusqlite::Result<()> {
        let mut connection = self.open()?;
        let tx = connection.transaction()?;
        tx.execute(
            "DELETE FROM auth_session_state WHERE key='active_session'",
            [],
        )?;
        switch_owner_user_tx(&tx, GUEST_OWNER_ID)?;
        tx.commit()
    }

    pub fn save_cloud_entitlement_cache(
        &self,
        cache: &CloudEntitlementCache,
    ) -> rusqlite::Result<()> {
        let connection = self.open()?;
        connection.execute(
            "INSERT INTO cloud_entitlement_cache(
               user_id,phone_masked,email,nickname,has_password,plan_code,access_expires_at,signed_token,updated_at
             ) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)
             ON CONFLICT(user_id) DO UPDATE SET
               phone_masked=excluded.phone_masked,
               email=excluded.email,
               nickname=excluded.nickname,
               has_password=excluded.has_password,
               plan_code=excluded.plan_code,
               access_expires_at=excluded.access_expires_at,
               signed_token=excluded.signed_token,
               updated_at=excluded.updated_at",
            params![
                cache.user_id,
                cache.phone_masked,
                cache.email,
                cache.nickname,
                if cache.has_password { 1 } else { 0 },
                cache.plan_code,
                cache.access_expires_at,
                cache.signed_token,
                cache.updated_at,
            ],
        )?;
        Ok(())
    }

    pub fn load_cloud_entitlement_cache(
        &self,
        user_id: &str,
    ) -> rusqlite::Result<Option<CloudEntitlementCache>> {
        let connection = self.open()?;
        connection
            .query_row(
                "SELECT user_id,phone_masked,email,nickname,has_password,plan_code,access_expires_at,signed_token,updated_at
                 FROM cloud_entitlement_cache WHERE user_id=?1",
                params![user_id],
                |row| {
                    Ok(CloudEntitlementCache {
                        user_id: row.get(0)?,
                        phone_masked: row.get(1)?,
                        email: row.get(2)?,
                        nickname: row.get(3)?,
                        has_password: row.get::<_, i64>(4)? != 0,
                        plan_code: row.get(5)?,
                        access_expires_at: row.get(6)?,
                        signed_token: row.get(7)?,
                        updated_at: row.get(8)?,
                    })
                },
            )
            .optional()
    }

    pub fn has_guest_user_data(&self) -> rusqlite::Result<bool> {
        let connection = self.open()?;
        let has_assessments: bool = connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM assessments a JOIN local_accounts p ON a.account_id=p.id WHERE p.owner_user_id=?1)",
            params![GUEST_OWNER_ID],
            |row| row.get(0),
        )?;
        let has_circle: bool = connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM circle_contacts c JOIN local_accounts p ON c.account_id=p.id WHERE p.owner_user_id=?1)",
            params![GUEST_OWNER_ID],
            |row| row.get(0),
        )?;
        let has_notes: bool = connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM growth_notes n JOIN local_accounts p ON n.account_id=p.id WHERE p.owner_user_id=?1)",
            params![GUEST_OWNER_ID],
            |row| row.get(0),
        )?;
        Ok(has_assessments || has_circle || has_notes)
    }

    pub fn merge_guest_into_user(&self, target_user_id: &str) -> rusqlite::Result<usize> {
        if target_user_id.trim().is_empty() || target_user_id == GUEST_OWNER_ID {
            return Ok(0);
        }
        let mut connection = self.open()?;
        let tx = connection.transaction()?;
        let moved = tx.execute(
            "UPDATE local_accounts SET owner_user_id=?1, updated_at=?2, revision=revision+1, sync_state='pending'
             WHERE owner_user_id=?3 AND (
               EXISTS(SELECT 1 FROM assessments a WHERE a.account_id=local_accounts.id)
               OR EXISTS(SELECT 1 FROM assessment_drafts d WHERE d.account_id=local_accounts.id)
               OR EXISTS(SELECT 1 FROM circle_contacts c WHERE c.account_id=local_accounts.id)
               OR EXISTS(SELECT 1 FROM team_workspaces t WHERE t.account_id=local_accounts.id)
               OR EXISTS(SELECT 1 FROM growth_checkins g WHERE g.account_id=local_accounts.id)
               OR EXISTS(SELECT 1 FROM growth_notes n WHERE n.account_id=local_accounts.id)
             )",
            params![target_user_id, unix_time(), GUEST_OWNER_ID],
        )?;
        switch_owner_user_tx(&tx, target_user_id)?;
        tx.commit()?;
        Ok(moved)
    }

    pub fn wipe_owner_namespace(&self, owner_user_id: &str) -> rusqlite::Result<()> {
        let mut connection = self.open()?;
        let tx = connection.transaction()?;
        tx.execute(
            "DELETE FROM local_accounts WHERE owner_user_id=?1",
            params![owner_user_id],
        )?;
        tx.execute(
            "DELETE FROM cloud_entitlement_cache WHERE user_id=?1",
            params![owner_user_id],
        )?;
        tx.execute(
            "DELETE FROM app_state WHERE key=?1",
            params![format!("sync_cursor:{owner_user_id}")],
        )?;
        tx.execute(
            "DELETE FROM auth_session_state WHERE key='active_session'",
            [],
        )?;
        switch_owner_user_tx(&tx, GUEST_OWNER_ID)?;
        tx.commit()
    }

    pub fn get_sync_cursor(&self, owner_user_id: &str) -> i64 {
        self.open()
            .ok()
            .and_then(|c| {
                c.query_row(
                    "SELECT value FROM app_state WHERE key=?1",
                    params![format!("sync_cursor:{owner_user_id}")],
                    |row| row.get::<_, String>(0),
                )
                .optional()
                .ok()
                .flatten()
                .and_then(|s| s.parse::<i64>().ok())
            })
            .unwrap_or(0)
    }

    pub fn set_sync_cursor(&self, owner_user_id: &str, cursor: i64) -> rusqlite::Result<()> {
        let connection = self.open()?;
        connection.execute(
            "INSERT INTO app_state(key,value) VALUES(?1,?2)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![format!("sync_cursor:{owner_user_id}"), cursor.to_string()],
        )?;
        Ok(())
    }

    pub fn export_sync_snapshot_items(
        &self,
        owner_user_id: &str,
    ) -> rusqlite::Result<Vec<CloudSyncItem>> {
        let connection = self.open()?;
        let mut items = Vec::new();
        let mut stmt = connection.prepare(
            "SELECT id, display_name, created_at, updated_at, revision
             FROM local_accounts WHERE owner_user_id=?1 ORDER BY created_at, id",
        )?;
        let accounts = stmt
            .query_map(params![owner_user_id], account_from_row)?
            .collect::<Result<Vec<_>, _>>()?;
        for acc in &accounts {
            if let Ok(payload_json) = serde_json::to_string(acc) {
                items.push(CloudSyncItem {
                    entity_type: "profile".to_string(),
                    entity_id: acc.id.clone(),
                    revision: acc.revision,
                    deleted: false,
                    payload_json,
                    updated_at: acc.updated_at,
                    server_seq: 0,
                });
            }
        }

        let mut stmt = connection.prepare(
            "SELECT a.report_id, a.account_id, a.kind, a.confidence, a.question_count, a.answers,
                    a.completed_at, a.revision, a.sync_state
             FROM assessments a
             JOIN local_accounts p ON a.account_id=p.id
             WHERE p.owner_user_id=?1",
        )?;
        for row in stmt.query_map(params![owner_user_id], assessment_from_row)? {
            let item = row?;
            if let Ok(payload_json) = serde_json::to_string(&item) {
                items.push(CloudSyncItem {
                    entity_type: "assessment".to_string(),
                    entity_id: item.report_id.clone(),
                    revision: item.revision,
                    deleted: false,
                    payload_json,
                    updated_at: item.completed_at,
                    server_seq: 0,
                });
            }
        }

        let mut stmt = connection.prepare(
            "SELECT d.account_id, d.question_count, d.step, d.answers, d.updated_at, d.revision
             FROM assessment_drafts d
             JOIN local_accounts p ON d.account_id=p.id
             WHERE p.owner_user_id=?1",
        )?;
        for row in stmt.query_map(params![owner_user_id], draft_from_row)? {
            let item = row?;
            if let Ok(payload_json) = serde_json::to_string(&item) {
                items.push(CloudSyncItem {
                    entity_type: "draft".to_string(),
                    entity_id: format!("{}:{}", item.account_id, item.question_count),
                    revision: item.revision,
                    deleted: false,
                    payload_json,
                    updated_at: item.updated_at,
                    server_seq: 0,
                });
            }
        }

        let mut stmt = connection.prepare(
            "SELECT c.id, c.account_id, c.name, c.relation_role, c.kind, c.note, c.created_at, c.updated_at, c.revision
             FROM circle_contacts c
             JOIN local_accounts p ON c.account_id=p.id
             WHERE p.owner_user_id=?1",
        )?;
        for row in stmt.query_map(params![owner_user_id], circle_contact_from_row)? {
            let item = row?;
            if let Ok(payload_json) = serde_json::to_string(&item) {
                items.push(CloudSyncItem {
                    entity_type: "circle".to_string(),
                    entity_id: item.id.clone(),
                    revision: item.revision,
                    deleted: false,
                    payload_json,
                    updated_at: item.updated_at,
                    server_seq: 0,
                });
            }
        }

        let mut stmt = connection.prepare(
            "SELECT t.id, t.account_id, t.name, t.members_json, t.created_at, t.updated_at, t.revision
             FROM team_workspaces t
             JOIN local_accounts p ON t.account_id=p.id
             WHERE p.owner_user_id=?1",
        )?;
        for row in stmt.query_map(params![owner_user_id], team_workspace_from_row)? {
            let item = row?;
            if let Ok(payload_json) = serde_json::to_string(&item) {
                items.push(CloudSyncItem {
                    entity_type: "team".to_string(),
                    entity_id: item.id.clone(),
                    revision: item.revision,
                    deleted: false,
                    payload_json,
                    updated_at: item.updated_at,
                    server_seq: 0,
                });
            }
        }

        let mut stmt = connection.prepare(
            "SELECT g.account_id, g.kind, g.started_at
             FROM growth_plans g
             JOIN local_accounts p ON g.account_id=p.id
             WHERE p.owner_user_id=?1",
        )?;
        for row in stmt.query_map(params![owner_user_id], growth_plan_from_row)? {
            let item = row?;
            if let Ok(payload_json) = serde_json::to_string(&item) {
                items.push(CloudSyncItem {
                    entity_type: "growth_plan".to_string(),
                    entity_id: format!("{}:{}", item.account_id, item.kind),
                    revision: 1,
                    deleted: false,
                    payload_json,
                    updated_at: item.started_at,
                    server_seq: 0,
                });
            }
        }

        let mut stmt = connection.prepare(
            "SELECT g.account_id, g.kind, g.task_id, g.completed, g.proof_note, g.feeling, g.completed_at, g.updated_at
             FROM growth_checkins g
             JOIN local_accounts p ON g.account_id=p.id
             WHERE p.owner_user_id=?1",
        )?;
        for row in stmt.query_map(params![owner_user_id], growth_checkin_from_row)? {
            let item = row?;
            if let Ok(payload_json) = serde_json::to_string(&item) {
                items.push(CloudSyncItem {
                    entity_type: "growth_checkin".to_string(),
                    entity_id: format!("{}:{}:{}", item.account_id, item.kind, item.task_id),
                    revision: item.updated_at.max(1),
                    deleted: false,
                    payload_json,
                    updated_at: item.updated_at,
                    server_seq: 0,
                });
            }
        }

        let mut stmt = connection.prepare(
            "SELECT n.id, n.account_id, n.category, n.energy_level, n.title, n.body, n.created_at
             FROM growth_notes n
             JOIN local_accounts p ON n.account_id=p.id
             WHERE p.owner_user_id=?1",
        )?;
        for row in stmt.query_map(params![owner_user_id], growth_note_from_row)? {
            let item = row?;
            if let Ok(payload_json) = serde_json::to_string(&item) {
                items.push(CloudSyncItem {
                    entity_type: "growth_note".to_string(),
                    entity_id: item.id.clone(),
                    revision: 1,
                    deleted: false,
                    payload_json,
                    updated_at: item.created_at,
                    server_seq: 0,
                });
            }
        }

        // Append recorded tombstones so deletes propagate across devices
        let mut stmt = connection.prepare(
            "SELECT entity_type, entity_id, revision, created_at
             FROM sync_outbox WHERE account_id=?1 AND operation='delete'",
        )?;
        for row in stmt.query_map(params![owner_user_id], |r| {
            Ok(CloudSyncItem {
                entity_type: r.get(0)?,
                entity_id: r.get(1)?,
                revision: r.get(2)?,
                deleted: true,
                payload_json: "{}".to_string(),
                updated_at: r.get(3)?,
                server_seq: 0,
            })
        })? {
            items.push(row?);
        }

        Ok(items)
    }

    pub fn apply_remote_sync_items(
        &self,
        owner_user_id: &str,
        items: &[CloudSyncItem],
        new_cursor: i64,
    ) -> rusqlite::Result<usize> {
        let mut connection = self.open()?;
        let tx = connection.transaction()?;
        let mut applied = 0usize;

        // First apply profiles so child foreign keys always resolve cleanly
        for item in items.iter().filter(|i| i.entity_type == "profile") {
            if item.deleted {
                let count: i64 = tx.query_row(
                    "SELECT COUNT(*) FROM local_accounts WHERE owner_user_id=?1",
                    params![owner_user_id],
                    |r| r.get(0),
                )?;
                if count > 1 {
                    tx.execute(
                        "DELETE FROM local_accounts WHERE id=?1 AND owner_user_id=?2",
                        params![item.entity_id, owner_user_id],
                    )?;
                    applied += 1;
                }
                continue;
            }
            if let Ok(acc) = serde_json::from_str::<LocalAccount>(&item.payload_json) {
                if valid_entity_id(&acc.id) {
                    tx.execute(
                        "INSERT INTO local_accounts(id,display_name,created_at,updated_at,revision,provider,sync_state,owner_user_id)
                         VALUES(?1,?2,?3,?4,?5,?6,'synced',?7)
                         ON CONFLICT(id) DO UPDATE SET
                           display_name=excluded.display_name,
                           updated_at=MAX(local_accounts.updated_at, excluded.updated_at),
                           revision=MAX(local_accounts.revision, excluded.revision),
                           sync_state='synced',
                           owner_user_id=excluded.owner_user_id",
                        params![
                            acc.id,
                            normalize_name(&acc.display_name),
                            acc.created_at,
                            acc.updated_at,
                            acc.revision.max(1),
                            LOCAL_PROVIDER,
                            owner_user_id
                        ],
                    )?;
                    applied += 1;
                }
            }
        }

        for item in items.iter().filter(|i| i.entity_type != "profile") {
            match item.entity_type.as_str() {
                "assessment" => {
                    if let Ok(a) = serde_json::from_str::<StoredAssessment>(&item.payload_json) {
                        if valid_entity_id(&a.report_id)
                            && valid_entity_id(&a.account_id)
                            && is_valid_kind(&a.kind)
                        {
                            insert_assessment(&tx, &a)?;
                            applied += 1;
                        }
                    }
                }
                "draft" => {
                    if let Ok(d) = serde_json::from_str::<AssessmentDraft>(&item.payload_json) {
                        if valid_entity_id(&d.account_id) {
                            tx.execute(
                                "INSERT INTO assessment_drafts(account_id,question_count,step,answers,updated_at,revision,sync_state)
                                 VALUES(?1,?2,?3,?4,?5,?6,'synced')
                                 ON CONFLICT(account_id,question_count) DO UPDATE SET
                                   step=excluded.step,answers=excluded.answers,
                                   updated_at=MAX(assessment_drafts.updated_at, excluded.updated_at),
                                   revision=MAX(assessment_drafts.revision, excluded.revision)",
                                params![
                                    d.account_id,
                                    d.question_count as i64,
                                    d.step as i64,
                                    encode_answers(&d.answers),
                                    d.updated_at,
                                    d.revision.max(1)
                                ],
                            )?;
                            applied += 1;
                        }
                    }
                }
                "circle" => {
                    if item.deleted {
                        tx.execute(
                            "DELETE FROM circle_contacts WHERE id=?1",
                            params![item.entity_id],
                        )?;
                        applied += 1;
                    } else if let Ok(c) = serde_json::from_str::<CircleContact>(&item.payload_json)
                    {
                        if valid_entity_id(&c.id)
                            && valid_entity_id(&c.account_id)
                            && is_valid_kind(&c.kind)
                        {
                            tx.execute(
                                "INSERT INTO circle_contacts(id,account_id,name,relation_role,kind,note,created_at,updated_at,revision,sync_state)
                                 VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,'synced')
                                 ON CONFLICT(id) DO UPDATE SET
                                   name=excluded.name,relation_role=excluded.relation_role,kind=excluded.kind,
                                   note=excluded.note,updated_at=MAX(circle_contacts.updated_at, excluded.updated_at),
                                   revision=MAX(circle_contacts.revision, excluded.revision)",
                                params![
                                    c.id,
                                    c.account_id,
                                    normalize_short(&c.name, 24, "未命名联系人"),
                                    normalize_relation_role(&c.relation_role),
                                    c.kind,
                                    normalize_text(&c.note, 200),
                                    c.created_at,
                                    c.updated_at,
                                    c.revision.max(1)
                                ],
                            )?;
                            applied += 1;
                        }
                    }
                }
                "team" => {
                    if item.deleted {
                        tx.execute(
                            "DELETE FROM team_workspaces WHERE id=?1",
                            params![item.entity_id],
                        )?;
                        applied += 1;
                    } else if let Ok(t) = serde_json::from_str::<TeamWorkspace>(&item.payload_json)
                    {
                        if valid_entity_id(&t.id)
                            && valid_entity_id(&t.account_id)
                            && (2..=8).contains(&t.members.len())
                        {
                            let members_json =
                                serde_json::to_string(&t.members).unwrap_or_else(|_| "[]".into());
                            tx.execute(
                                "INSERT INTO team_workspaces(id,account_id,name,members_json,created_at,updated_at,revision,sync_state)
                                 VALUES(?1,?2,?3,?4,?5,?6,?7,'synced')
                                 ON CONFLICT(id) DO UPDATE SET
                                   name=excluded.name,members_json=excluded.members_json,
                                   updated_at=MAX(team_workspaces.updated_at, excluded.updated_at),
                                   revision=MAX(team_workspaces.revision, excluded.revision)",
                                params![
                                    t.id,
                                    t.account_id,
                                    normalize_short(&t.name, 32, "未命名团队"),
                                    members_json,
                                    t.created_at,
                                    t.updated_at,
                                    t.revision.max(1)
                                ],
                            )?;
                            applied += 1;
                        }
                    }
                }
                "growth_plan" => {
                    if let Ok(gp) = serde_json::from_str::<GrowthPlan>(&item.payload_json) {
                        if valid_entity_id(&gp.account_id) && is_valid_kind(&gp.kind) {
                            tx.execute(
                                "INSERT INTO growth_plans(account_id,kind,started_at)
                                 VALUES(?1,?2,?3)
                                 ON CONFLICT(account_id,kind) DO UPDATE SET started_at=MIN(growth_plans.started_at, excluded.started_at)",
                                params![gp.account_id, gp.kind, gp.started_at],
                            )?;
                            applied += 1;
                        }
                    }
                }
                "growth_checkin" => {
                    if let Ok(gc) = serde_json::from_str::<GrowthCheckin>(&item.payload_json) {
                        if valid_entity_id(&gc.account_id) && is_valid_kind(&gc.kind) {
                            tx.execute(
                                "INSERT INTO growth_checkins(account_id,kind,task_id,completed,proof_note,feeling,completed_at,updated_at)
                                 VALUES(?1,?2,?3,?4,?5,?6,?7,?8)
                                 ON CONFLICT(account_id,kind,task_id) DO UPDATE SET
                                   completed=excluded.completed,proof_note=excluded.proof_note,feeling=excluded.feeling,
                                   completed_at=excluded.completed_at,updated_at=MAX(growth_checkins.updated_at, excluded.updated_at)",
                                params![
                                    gc.account_id,
                                    gc.kind,
                                    normalize_short(&gc.task_id, 40, "task"),
                                    if gc.completed { 1 } else { 0 },
                                    normalize_text(&gc.proof_note, 400),
                                    normalize_feeling(&gc.feeling),
                                    gc.completed_at,
                                    gc.updated_at
                                ],
                            )?;
                            applied += 1;
                        }
                    }
                }
                "growth_note" => {
                    if item.deleted {
                        tx.execute(
                            "DELETE FROM growth_notes WHERE id=?1",
                            params![item.entity_id],
                        )?;
                        applied += 1;
                    } else if let Ok(gn) = serde_json::from_str::<GrowthNote>(&item.payload_json) {
                        if valid_entity_id(&gn.id) && valid_entity_id(&gn.account_id) {
                            tx.execute(
                                "INSERT INTO growth_notes(id,account_id,category,energy_level,title,body,created_at)
                                 VALUES(?1,?2,?3,?4,?5,?6,?7)
                                 ON CONFLICT(id) DO UPDATE SET
                                   category=excluded.category,energy_level=excluded.energy_level,title=excluded.title,body=excluded.body",
                                params![
                                    gn.id,
                                    gn.account_id,
                                    normalize_note_category(&gn.category),
                                    normalize_energy_level(&gn.energy_level),
                                    normalize_short(&gn.title, 60, "自我观察"),
                                    normalize_text(&gn.body, 1000),
                                    gn.created_at
                                ],
                            )?;
                            applied += 1;
                        }
                    }
                }
                _ => {}
            }
        }

        if new_cursor > 0 {
            tx.execute(
                "INSERT INTO app_state(key,value) VALUES(?1,?2)
                 ON CONFLICT(key) DO UPDATE SET value=excluded.value",
                params![
                    format!("sync_cursor:{owner_user_id}"),
                    new_cursor.to_string()
                ],
            )?;
        }
        tx.execute(
            "DELETE FROM sync_outbox WHERE account_id=?1 AND operation='delete'",
            params![owner_user_id],
        )?;
        switch_owner_user_tx(&tx, owner_user_id)?;
        tx.commit()?;
        Ok(applied)
    }

    pub fn active_account_id(&self) -> rusqlite::Result<String> {
        let connection = self.open()?;
        active_account_id(&connection)
    }

    pub fn find_assessment_by_id(
        &self,
        report_id: &str,
    ) -> rusqlite::Result<Option<StoredAssessment>> {
        let connection = self.open()?;
        connection
            .query_row(
                "SELECT report_id, account_id, kind, confidence, question_count, answers, completed_at, revision, sync_state
                 FROM assessments WHERE report_id = ?1",
                params![report_id],
                |row| {
                    let raw_answers: String = row.get(5)?;
                    Ok(StoredAssessment {
                        report_id: row.get(0)?,
                        account_id: row.get(1)?,
                        kind: row.get(2)?,
                        confidence: row.get::<_, i64>(3)?.clamp(0, 100) as u8,
                        question_count: row.get::<_, i64>(4)?.max(0) as usize,
                        answers: decode_answers(&raw_answers),
                        completed_at: row.get(6)?,
                        revision: row.get(7)?,
                        sync_state: row.get(8)?,
                    })
                },
            )
            .optional()
    }

    pub fn import_legacy_assessment(&self, assessment: &StoredAssessment) -> rusqlite::Result<()> {
        let connection = self.open()?;
        let exists = connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM assessments WHERE report_id=?1)",
            params![assessment.report_id],
            |row| row.get::<_, bool>(0),
        )?;
        if !exists {
            insert_assessment(&connection, assessment)?;
        }
        Ok(())
    }

    pub fn get_entitlement_value(&self, key: &str) -> rusqlite::Result<Option<String>> {
        let connection = self.open()?;
        connection
            .query_row(
                "SELECT value FROM entitlement_state WHERE key=?1",
                params![key],
                |row| row.get(0),
            )
            .optional()
    }

    pub fn set_entitlement_value(&self, key: &str, value: &str) -> rusqlite::Result<()> {
        let connection = self.open()?;
        connection.execute(
            "INSERT INTO entitlement_state(key,value,updated_at) VALUES(?1,?2,?3)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value, updated_at=excluded.updated_at",
            params![key, value, unix_time()],
        )?;
        Ok(())
    }

    pub fn clear_entitlement_value(&self, key: &str) -> rusqlite::Result<()> {
        let connection = self.open()?;
        connection.execute("DELETE FROM entitlement_state WHERE key=?1", params![key])?;
        Ok(())
    }

    pub fn clear_entitlement_keys(&self, keys: &[&str]) -> rusqlite::Result<()> {
        let mut connection = self.open()?;
        let tx = connection.transaction()?;
        for key in keys {
            tx.execute("DELETE FROM entitlement_state WHERE key=?1", params![key])?;
        }
        tx.commit()
    }

    pub fn record_entitlement_transaction(
        &self,
        record: &EntitlementTransaction,
    ) -> rusqlite::Result<bool> {
        let connection = self.open()?;
        let id = if record.id.trim().is_empty() {
            new_id("ent")
        } else {
            record.id.clone()
        };
        let created_at = if record.created_at > 0 {
            record.created_at
        } else {
            unix_time()
        };
        let inserted = connection.execute(
            "INSERT OR IGNORE INTO entitlement_transactions(
               id,event_id,provider,plan_code,product_id,action,receipt_ref,purchased_at,expires_at,note,created_at
             ) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
            params![
                id,
                record.event_id,
                record.provider,
                record.plan_code,
                record.product_id,
                record.action,
                record.receipt_ref,
                record.purchased_at,
                record.expires_at,
                record.note,
                created_at,
            ],
        )?;
        Ok(inserted > 0)
    }

    pub fn has_entitlement_event(&self, event_id: &str) -> rusqlite::Result<bool> {
        let connection = self.open()?;
        connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM entitlement_transactions WHERE event_id=?1)",
            params![event_id],
            |row| row.get(0),
        )
    }

    pub fn list_entitlement_transactions(
        &self,
        limit: usize,
    ) -> rusqlite::Result<Vec<EntitlementTransaction>> {
        let connection = self.open()?;
        let mut stmt = connection.prepare(
            "SELECT id,event_id,provider,plan_code,product_id,action,receipt_ref,purchased_at,expires_at,note,created_at
             FROM entitlement_transactions
             ORDER BY created_at DESC, rowid DESC
             LIMIT ?1",
        )?;
        let rows = stmt
            .query_map(params![limit.max(1) as i64], |row| {
                Ok(EntitlementTransaction {
                    id: row.get(0)?,
                    event_id: row.get(1)?,
                    provider: row.get(2)?,
                    plan_code: row.get(3)?,
                    product_id: row.get(4)?,
                    action: row.get(5)?,
                    receipt_ref: row.get(6)?,
                    purchased_at: row.get(7)?,
                    expires_at: row.get(8)?,
                    note: row.get(9)?,
                    created_at: row.get(10)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn export_backup_json(&self) -> Result<String, String> {
        let connection = self.open().map_err(|e| format!("open db: {e}"))?;
        let owner_id = active_owner_user_id(&connection);
        let active_id = active_account_id(&connection).map_err(|e| format!("active id: {e}"))?;

        let mut stmt = connection
            .prepare(
                "SELECT id, display_name, created_at, updated_at, revision
                 FROM local_accounts WHERE owner_user_id=?1 ORDER BY created_at, id",
            )
            .map_err(|e| e.to_string())?;
        let accounts = stmt
            .query_map(params![owner_id], account_from_row)
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;

        let mut stmt = connection
            .prepare(
                "SELECT a.report_id, a.account_id, a.kind, a.confidence, a.question_count, a.answers,
                        a.completed_at, a.revision, a.sync_state
                 FROM assessments a
                 JOIN local_accounts p ON a.account_id=p.id
                 WHERE p.owner_user_id=?1
                 ORDER BY a.completed_at DESC, a.rowid DESC",
            )
            .map_err(|e| e.to_string())?;
        let assessments = stmt
            .query_map(params![owner_id], assessment_from_row)
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;

        let mut stmt = connection
            .prepare(
                "SELECT d.account_id, d.question_count, d.step, d.answers, d.updated_at, d.revision
                 FROM assessment_drafts d
                 JOIN local_accounts p ON d.account_id=p.id
                 WHERE p.owner_user_id=?1
                 ORDER BY d.account_id, d.question_count",
            )
            .map_err(|e| e.to_string())?;
        let drafts = stmt
            .query_map(params![owner_id], draft_from_row)
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;

        let mut stmt = connection
            .prepare(
                "SELECT c.id, c.account_id, c.name, c.relation_role, c.kind, c.note, c.created_at, c.updated_at, c.revision
                 FROM circle_contacts c
                 JOIN local_accounts p ON c.account_id=p.id
                 WHERE p.owner_user_id=?1
                 ORDER BY c.updated_at DESC, c.id",
            )
            .map_err(|e| e.to_string())?;
        let circle_contacts = stmt
            .query_map(params![owner_id], circle_contact_from_row)
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;

        let mut stmt = connection
            .prepare(
                "SELECT t.id, t.account_id, t.name, t.members_json, t.created_at, t.updated_at, t.revision
                 FROM team_workspaces t
                 JOIN local_accounts p ON t.account_id=p.id
                 WHERE p.owner_user_id=?1
                 ORDER BY t.updated_at DESC, t.id",
            )
            .map_err(|e| e.to_string())?;
        let teams = stmt
            .query_map(params![owner_id], team_workspace_from_row)
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;

        let mut stmt = connection
            .prepare(
                "SELECT g.account_id, g.kind, g.started_at
                 FROM growth_plans g
                 JOIN local_accounts p ON g.account_id=p.id
                 WHERE p.owner_user_id=?1
                 ORDER BY g.account_id, g.kind",
            )
            .map_err(|e| e.to_string())?;
        let growth_plans = stmt
            .query_map(params![owner_id], growth_plan_from_row)
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;

        let mut stmt = connection
            .prepare(
                "SELECT g.account_id, g.kind, g.task_id, g.completed, g.proof_note, g.feeling, g.completed_at, g.updated_at
                 FROM growth_checkins g
                 JOIN local_accounts p ON g.account_id=p.id
                 WHERE p.owner_user_id=?1
                 ORDER BY g.account_id, g.kind, g.task_id",
            )
            .map_err(|e| e.to_string())?;
        let growth_checkins = stmt
            .query_map(params![owner_id], growth_checkin_from_row)
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;

        let mut stmt = connection
            .prepare(
                "SELECT n.id, n.account_id, n.category, n.energy_level, n.title, n.body, n.created_at
                 FROM growth_notes n
                 JOIN local_accounts p ON n.account_id=p.id
                 WHERE p.owner_user_id=?1
                 ORDER BY n.created_at DESC, n.id",
            )
            .map_err(|e| e.to_string())?;
        let growth_notes = stmt
            .query_map(params![owner_id], growth_note_from_row)
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;

        let bundle = AccountBackupBundle {
            format: "mbti-local-backup".to_string(),
            exported_at: unix_time(),
            active_account_id: active_id,
            accounts,
            assessments,
            drafts,
            circle_contacts,
            teams,
            growth_plans,
            growth_checkins,
            growth_notes,
        };
        serde_json::to_string_pretty(&bundle).map_err(|e| format!("encode backup: {e}"))
    }

    pub fn import_backup_json(&self, raw_json: &str) -> Result<BackupImportSummary, String> {
        if raw_json.trim().is_empty() || raw_json.len() > 4 * 1024 * 1024 {
            return Err("备份文件内容为空或超出允许体积上限（4MB）。".to_string());
        }
        let bundle: AccountBackupBundle = serde_json::from_str(raw_json)
            .map_err(|error| format!("备份 JSON 格式无效：{error}"))?;
        if bundle.format != "mbti-local-backup" {
            return Err("不支持的备份文件格式标记。".to_string());
        }
        if bundle.accounts.is_empty() {
            return Err("备份文件中不包含任何用户档案。".to_string());
        }
        for account in &bundle.accounts {
            if !valid_entity_id(&account.id) {
                return Err("备份中包含非法的档案标识。".to_string());
            }
        }
        for assessment in &bundle.assessments {
            if !valid_entity_id(&assessment.report_id)
                || !valid_entity_id(&assessment.account_id)
                || !is_valid_kind(&assessment.kind)
            {
                return Err("备份中包含非法的测评记录字段。".to_string());
            }
        }
        for contact in &bundle.circle_contacts {
            if !valid_entity_id(&contact.id)
                || !valid_entity_id(&contact.account_id)
                || !is_valid_kind(&contact.kind)
            {
                return Err("备份中包含非法的关系簿联系人字段。".to_string());
            }
        }
        for team in &bundle.teams {
            if !valid_entity_id(&team.id)
                || !valid_entity_id(&team.account_id)
                || team.members.len() < 2
                || team.members.len() > 8
                || !team.members.iter().all(|m| is_valid_kind(&m.kind))
            {
                return Err("备份中包含非法的团队工作区记录。".to_string());
            }
        }

        let mut connection = self.open().map_err(|e| format!("open db: {e}"))?;
        let owner_id = active_owner_user_id(&connection);
        let tx = connection
            .transaction()
            .map_err(|e| format!("begin tx: {e}"))?;
        let mut summary = BackupImportSummary::default();

        for account in &bundle.accounts {
            let name = normalize_name(&account.display_name);
            tx.execute(
                "INSERT INTO local_accounts(id,display_name,created_at,updated_at,revision,provider,sync_state,owner_user_id)
                 VALUES(?1,?2,?3,?4,?5,?6,'pending',?7)
                 ON CONFLICT(id) DO UPDATE SET
                   display_name=excluded.display_name,
                   updated_at=MAX(local_accounts.updated_at, excluded.updated_at),
                   revision=MAX(local_accounts.revision, excluded.revision),
                   owner_user_id=excluded.owner_user_id",
                params![
                    account.id,
                    name,
                    account.created_at,
                    account.updated_at,
                    account.revision.max(1),
                    LOCAL_PROVIDER,
                    owner_id
                ],
            )
            .map_err(|e| format!("import account: {e}"))?;
            summary.accounts_imported += 1;
        }

        for assessment in &bundle.assessments {
            insert_assessment(&tx, assessment).map_err(|e| format!("import assessment: {e}"))?;
            summary.assessments_imported += 1;
        }

        for draft in &bundle.drafts {
            if !valid_entity_id(&draft.account_id) {
                continue;
            }
            tx.execute(
                "INSERT INTO assessment_drafts(account_id,question_count,step,answers,updated_at,revision,sync_state)
                 VALUES(?1,?2,?3,?4,?5,?6,'pending')
                 ON CONFLICT(account_id,question_count) DO UPDATE SET
                   step=excluded.step,answers=excluded.answers,updated_at=excluded.updated_at,
                   revision=MAX(assessment_drafts.revision, excluded.revision)",
                params![
                    draft.account_id,
                    draft.question_count as i64,
                    draft.step as i64,
                    encode_answers(&draft.answers),
                    draft.updated_at,
                    draft.revision.max(1)
                ],
            )
            .map_err(|e| format!("import draft: {e}"))?;
        }

        for contact in &bundle.circle_contacts {
            tx.execute(
                "INSERT INTO circle_contacts(id,account_id,name,relation_role,kind,note,created_at,updated_at,revision,sync_state)
                 VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,'pending')
                 ON CONFLICT(id) DO UPDATE SET
                   name=excluded.name,relation_role=excluded.relation_role,kind=excluded.kind,
                   note=excluded.note,updated_at=excluded.updated_at,revision=excluded.revision",
                params![
                    contact.id,
                    contact.account_id,
                    normalize_short(&contact.name, 24, "未命名联系人"),
                    normalize_relation_role(&contact.relation_role),
                    contact.kind,
                    normalize_text(&contact.note, 200),
                    contact.created_at,
                    contact.updated_at,
                    contact.revision.max(1),
                ],
            )
            .map_err(|e| format!("import contact: {e}"))?;
            summary.contacts_imported += 1;
        }

        for team in &bundle.teams {
            let members_json =
                serde_json::to_string(&team.members).map_err(|e| format!("encode members: {e}"))?;
            tx.execute(
                "INSERT INTO team_workspaces(id,account_id,name,members_json,created_at,updated_at,revision,sync_state)
                 VALUES(?1,?2,?3,?4,?5,?6,?7,'pending')
                 ON CONFLICT(id) DO UPDATE SET
                   name=excluded.name,members_json=excluded.members_json,
                   updated_at=excluded.updated_at,revision=excluded.revision",
                params![
                    team.id,
                    team.account_id,
                    normalize_short(&team.name, 32, "未命名团队"),
                    members_json,
                    team.created_at,
                    team.updated_at,
                    team.revision.max(1),
                ],
            )
            .map_err(|e| format!("import team: {e}"))?;
            summary.teams_imported += 1;
        }

        for plan in &bundle.growth_plans {
            if !valid_entity_id(&plan.account_id) || !is_valid_kind(&plan.kind) {
                continue;
            }
            tx.execute(
                "INSERT INTO growth_plans(account_id,kind,started_at)
                 VALUES(?1,?2,?3)
                 ON CONFLICT(account_id,kind) DO UPDATE SET
                   started_at=MIN(growth_plans.started_at, excluded.started_at)",
                params![plan.account_id, plan.kind, plan.started_at],
            )
            .map_err(|e| format!("import growth plan: {e}"))?;
        }

        for checkin in &bundle.growth_checkins {
            if !valid_entity_id(&checkin.account_id) || !is_valid_kind(&checkin.kind) {
                continue;
            }
            tx.execute(
                "INSERT INTO growth_checkins(account_id,kind,task_id,completed,proof_note,feeling,completed_at,updated_at)
                 VALUES(?1,?2,?3,?4,?5,?6,?7,?8)
                 ON CONFLICT(account_id,kind,task_id) DO UPDATE SET
                   completed=excluded.completed,
                   proof_note=excluded.proof_note,
                   feeling=excluded.feeling,
                   completed_at=excluded.completed_at,
                   updated_at=excluded.updated_at",
                params![
                    checkin.account_id,
                    checkin.kind,
                    normalize_short(&checkin.task_id, 40, "task"),
                    if checkin.completed { 1 } else { 0 },
                    normalize_text(&checkin.proof_note, 400),
                    normalize_feeling(&checkin.feeling),
                    checkin.completed_at,
                    checkin.updated_at,
                ],
            )
            .map_err(|e| format!("import checkin: {e}"))?;
            summary.checkins_imported += 1;
        }

        for note in &bundle.growth_notes {
            if !valid_entity_id(&note.id) || !valid_entity_id(&note.account_id) {
                continue;
            }
            tx.execute(
                "INSERT INTO growth_notes(id,account_id,category,energy_level,title,body,created_at)
                 VALUES(?1,?2,?3,?4,?5,?6,?7)
                 ON CONFLICT(id) DO UPDATE SET
                   category=excluded.category,energy_level=excluded.energy_level,
                   title=excluded.title,body=excluded.body",
                params![
                    note.id,
                    note.account_id,
                    normalize_note_category(&note.category),
                    normalize_energy_level(&note.energy_level),
                    normalize_short(&note.title, 60, "自我观察"),
                    normalize_text(&note.body, 1000),
                    note.created_at,
                ],
            )
            .map_err(|e| format!("import note: {e}"))?;
            summary.notes_imported += 1;
        }

        if valid_entity_id(&bundle.active_account_id)
            && bundle
                .accounts
                .iter()
                .any(|item| item.id == bundle.active_account_id)
        {
            tx.execute(
                "INSERT INTO app_state(key,value) VALUES('active_account_id',?1)
                 ON CONFLICT(key) DO UPDATE SET value=excluded.value",
                params![bundle.active_account_id],
            )
            .map_err(|e| format!("switch active: {e}"))?;
        }

        tx.commit().map_err(|e| format!("commit backup: {e}"))?;
        Ok(summary)
    }
}

impl AccountRepository for SqliteAccountRepository {
    fn snapshot(&self) -> rusqlite::Result<AccountSnapshot> {
        let connection = self.open()?;
        let owner_id = active_owner_user_id(&connection);
        let active_id = active_account_id(&connection)?;
        let active = load_account(&connection, &active_id)?;

        let mut statement = connection.prepare(
            "SELECT id, display_name, created_at, updated_at, revision
             FROM local_accounts WHERE owner_user_id=?1 ORDER BY created_at, id",
        )?;
        let accounts = statement
            .query_map(params![owner_id], account_from_row)?
            .collect::<Result<Vec<_>, _>>()?;

        let mut statement = connection.prepare(
            "SELECT report_id, account_id, kind, confidence, question_count, answers,
                    completed_at, revision, sync_state
             FROM assessments WHERE account_id=?1
             ORDER BY completed_at DESC, rowid DESC",
        )?;
        let assessments = statement
            .query_map(params![active_id], assessment_from_row)?
            .collect::<Result<Vec<_>, _>>()?;
        let best = assessments
            .iter()
            .cloned()
            .max_by_key(|item| (item.question_count, item.completed_at));

        let mut statement = connection.prepare(
            "SELECT account_id,question_count,step,answers,updated_at,revision
             FROM assessment_drafts WHERE account_id=?1 ORDER BY question_count",
        )?;
        let drafts = statement
            .query_map(params![active_id], draft_from_row)?
            .collect::<Result<Vec<_>, _>>()?;

        let mut statement = connection.prepare(
            "SELECT id, account_id, name, relation_role, kind, note, created_at, updated_at, revision
             FROM circle_contacts WHERE account_id=?1 ORDER BY updated_at DESC, id",
        )?;
        let circle_contacts = statement
            .query_map(params![active_id], circle_contact_from_row)?
            .collect::<Result<Vec<_>, _>>()?;

        let mut statement = connection.prepare(
            "SELECT id, account_id, name, members_json, created_at, updated_at, revision
             FROM team_workspaces WHERE account_id=?1 ORDER BY updated_at DESC, id",
        )?;
        let teams = statement
            .query_map(params![active_id], team_workspace_from_row)?
            .collect::<Result<Vec<_>, _>>()?;

        let mut statement = connection.prepare(
            "SELECT account_id, kind, started_at
             FROM growth_plans WHERE account_id=?1 ORDER BY kind",
        )?;
        let growth_plans = statement
            .query_map(params![active_id], growth_plan_from_row)?
            .collect::<Result<Vec<_>, _>>()?;

        let mut statement = connection.prepare(
            "SELECT account_id, kind, task_id, completed, proof_note, feeling, completed_at, updated_at
             FROM growth_checkins WHERE account_id=?1 ORDER BY kind, task_id",
        )?;
        let growth_checkins = statement
            .query_map(params![active_id], growth_checkin_from_row)?
            .collect::<Result<Vec<_>, _>>()?;

        let mut statement = connection.prepare(
            "SELECT id, account_id, category, energy_level, title, body, created_at
             FROM growth_notes WHERE account_id=?1 ORDER BY created_at DESC, id",
        )?;
        let growth_notes = statement
            .query_map(params![active_id], growth_note_from_row)?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(AccountSnapshot {
            active,
            accounts,
            assessments,
            best,
            drafts,
            circle_contacts,
            teams,
            growth_plans,
            growth_checkins,
            growth_notes,
        })
    }

    fn create_account(&self, display_name: &str) -> rusqlite::Result<LocalAccount> {
        let mut connection = self.open()?;
        let owner_id = active_owner_user_id(&connection);
        let tx = connection.transaction()?;
        let now = unix_time();
        let id = new_id("local");
        let display_name = normalize_name(display_name);
        tx.execute(
            "INSERT INTO local_accounts(id,display_name,created_at,updated_at,provider,owner_user_id)
             VALUES(?1,?2,?3,?3,?4,?5)",
            params![id, display_name, now, LOCAL_PROVIDER, owner_id],
        )?;
        tx.execute(
            "INSERT INTO app_state(key,value) VALUES('active_account_id',?1)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![id],
        )?;
        tx.commit()?;
        Ok(LocalAccount {
            id,
            display_name,
            created_at: now,
            updated_at: now,
            revision: 1,
        })
    }

    fn rename_account(&self, account_id: &str, display_name: &str) -> rusqlite::Result<()> {
        let connection = self.open()?;
        let owner_id = active_owner_user_id(&connection);
        let changed = connection.execute(
            "UPDATE local_accounts SET display_name=?2, updated_at=?3, revision=revision+1,
             sync_state='pending' WHERE id=?1 AND owner_user_id=?4",
            params![
                account_id,
                normalize_name(display_name),
                unix_time(),
                owner_id
            ],
        )?;
        if changed == 0 {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        Ok(())
    }

    fn switch_account(&self, account_id: &str) -> rusqlite::Result<()> {
        let connection = self.open()?;
        let owner_id = active_owner_user_id(&connection);
        let exists = connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM local_accounts WHERE id=?1 AND owner_user_id=?2)",
            params![account_id, owner_id],
            |row| row.get::<_, bool>(0),
        )?;
        if !exists {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        connection.execute(
            "INSERT INTO app_state(key,value) VALUES('active_account_id',?1)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![account_id],
        )?;
        Ok(())
    }

    fn delete_account(&self, account_id: &str) -> rusqlite::Result<()> {
        let mut connection = self.open()?;
        let owner_id = active_owner_user_id(&connection);
        let tx = connection.transaction()?;
        let count: i64 = tx.query_row(
            "SELECT COUNT(*) FROM local_accounts WHERE owner_user_id=?1",
            params![owner_id],
            |r| r.get(0),
        )?;
        if count <= 1 {
            return Err(rusqlite::Error::InvalidParameterName(
                "cannot delete last account".to_string(),
            ));
        }
        let deleted = tx.execute(
            "DELETE FROM local_accounts WHERE id=?1 AND owner_user_id=?2",
            params![account_id, owner_id],
        )?;
        if deleted == 0 {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        let now = unix_time();
        tx.execute(
            "INSERT OR IGNORE INTO sync_outbox(account_id,entity_type,entity_id,revision,operation,created_at)
             VALUES(?1,'profile',?2,?3,'delete',?3)",
            params![owner_id, account_id, now],
        )?;
        let active: String = tx.query_row(
            "SELECT value FROM app_state WHERE key='active_account_id'",
            [],
            |r| r.get(0),
        )?;
        if active == account_id {
            let fallback: String = tx.query_row(
                "SELECT id FROM local_accounts WHERE owner_user_id=?1 ORDER BY created_at, id LIMIT 1",
                params![owner_id],
                |r| r.get(0),
            )?;
            tx.execute(
                "INSERT INTO app_state(key,value) VALUES('active_account_id',?1)
                 ON CONFLICT(key) DO UPDATE SET value=excluded.value",
                params![fallback],
            )?;
        }
        tx.commit()
    }

    fn record_assessment(&self, assessment: &StoredAssessment) -> rusqlite::Result<()> {
        let connection = self.open()?;
        insert_assessment(&connection, assessment)
    }

    fn save_draft(&self, draft: &AssessmentDraft) -> rusqlite::Result<()> {
        let connection = self.open()?;
        connection.execute(
            "INSERT INTO assessment_drafts(account_id,question_count,step,answers,updated_at,revision,sync_state)
             VALUES(?1,?2,?3,?4,?5,1,'pending')
             ON CONFLICT(account_id,question_count) DO UPDATE SET
               step=excluded.step,answers=excluded.answers,updated_at=excluded.updated_at,
               revision=assessment_drafts.revision+1,sync_state='pending'",
            params![
                draft.account_id,
                draft.question_count as i64,
                draft.step as i64,
                encode_answers(&draft.answers),
                draft.updated_at,
            ],
        )?;
        Ok(())
    }

    fn clear_draft(&self, account_id: &str, question_count: usize) -> rusqlite::Result<()> {
        let connection = self.open()?;
        connection.execute(
            "DELETE FROM assessment_drafts WHERE account_id=?1 AND question_count=?2",
            params![account_id, question_count as i64],
        )?;
        Ok(())
    }

    fn add_circle_contact(
        &self,
        account_id: &str,
        name: &str,
        relation_role: &str,
        kind: &str,
        note: &str,
    ) -> rusqlite::Result<CircleContact> {
        if !is_valid_kind(kind) {
            return Err(rusqlite::Error::InvalidParameterName(
                "invalid personality kind".to_string(),
            ));
        }
        let connection = self.open()?;
        let now = unix_time();
        let id = new_id("contact");
        let name = normalize_short(name, 24, "未命名联系人");
        let relation_role = normalize_relation_role(relation_role).to_string();
        let note = normalize_text(note, 200);
        connection.execute(
            "INSERT INTO circle_contacts(id,account_id,name,relation_role,kind,note,created_at,updated_at,revision,sync_state)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?7,1,'pending')",
            params![id, account_id, name, relation_role, kind, note, now],
        )?;
        connection.execute(
            "INSERT OR IGNORE INTO sync_outbox(account_id,entity_type,entity_id,revision,operation,created_at)
             VALUES(?1,'circle_contact',?2,1,'upsert',?3)",
            params![account_id, id, now],
        )?;
        Ok(CircleContact {
            id,
            account_id: account_id.to_string(),
            name,
            relation_role,
            kind: kind.to_string(),
            note,
            created_at: now,
            updated_at: now,
            revision: 1,
        })
    }

    fn delete_circle_contact(&self, account_id: &str, contact_id: &str) -> rusqlite::Result<()> {
        let connection = self.open()?;
        let owner_id = active_owner_user_id(&connection);
        connection.execute(
            "DELETE FROM circle_contacts WHERE id=?1 AND account_id=?2",
            params![contact_id, account_id],
        )?;
        let now = unix_time();
        connection.execute(
            "INSERT OR IGNORE INTO sync_outbox(account_id,entity_type,entity_id,revision,operation,created_at)
             VALUES(?1,'circle',?2,?3,'delete',?3)",
            params![owner_id, contact_id, now],
        )?;
        Ok(())
    }

    fn save_team_workspace(
        &self,
        account_id: &str,
        name: &str,
        members: &[TeamMember],
    ) -> rusqlite::Result<TeamWorkspace> {
        if members.len() < 2 || members.len() > 8 || !members.iter().all(|m| is_valid_kind(&m.kind))
        {
            return Err(rusqlite::Error::InvalidParameterName(
                "team must have 2..=8 valid members".to_string(),
            ));
        }
        let normalized_members = members
            .iter()
            .enumerate()
            .map(|(idx, member)| TeamMember {
                name: normalize_short(&member.name, 24, &format!("成员 {}", idx + 1)),
                role: normalize_short(&member.role, 24, "成员"),
                kind: member.kind.clone(),
            })
            .collect::<Vec<_>>();
        let members_json = serde_json::to_string(&normalized_members)
            .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;
        let connection = self.open()?;
        let now = unix_time();
        let id = new_id("team");
        let name = normalize_short(name, 32, "我的协作团队");
        connection.execute(
            "INSERT INTO team_workspaces(id,account_id,name,members_json,created_at,updated_at,revision,sync_state)
             VALUES(?1,?2,?3,?4,?5,?5,1,'pending')",
            params![id, account_id, name, members_json, now],
        )?;
        connection.execute(
            "INSERT OR IGNORE INTO sync_outbox(account_id,entity_type,entity_id,revision,operation,created_at)
             VALUES(?1,'team_workspace',?2,1,'upsert',?3)",
            params![account_id, id, now],
        )?;
        Ok(TeamWorkspace {
            id,
            account_id: account_id.to_string(),
            name,
            members: normalized_members,
            created_at: now,
            updated_at: now,
            revision: 1,
        })
    }

    fn delete_team_workspace(&self, account_id: &str, team_id: &str) -> rusqlite::Result<()> {
        let connection = self.open()?;
        let owner_id = active_owner_user_id(&connection);
        connection.execute(
            "DELETE FROM team_workspaces WHERE id=?1 AND account_id=?2",
            params![team_id, account_id],
        )?;
        let now = unix_time();
        connection.execute(
            "INSERT OR IGNORE INTO sync_outbox(account_id,entity_type,entity_id,revision,operation,created_at)
             VALUES(?1,'team',?2,?3,'delete',?3)",
            params![owner_id, team_id, now],
        )?;
        Ok(())
    }

    fn start_growth_plan(&self, account_id: &str, kind: &str) -> rusqlite::Result<GrowthPlan> {
        if !is_valid_kind(kind) {
            return Err(rusqlite::Error::InvalidParameterName(
                "invalid personality kind".to_string(),
            ));
        }
        let connection = self.open()?;
        let now = unix_time();
        connection.execute(
            "INSERT OR IGNORE INTO growth_plans(account_id,kind,started_at)
             VALUES(?1,?2,?3)",
            params![account_id, kind, now],
        )?;
        connection.query_row(
            "SELECT account_id, kind, started_at FROM growth_plans WHERE account_id=?1 AND kind=?2",
            params![account_id, kind],
            growth_plan_from_row,
        )
    }

    fn reset_growth_plan(&self, account_id: &str, kind: &str) -> rusqlite::Result<()> {
        if !is_valid_kind(kind) {
            return Err(rusqlite::Error::InvalidParameterName(
                "invalid personality kind".to_string(),
            ));
        }
        let mut connection = self.open()?;
        let tx = connection.transaction()?;
        let now = unix_time();
        tx.execute(
            "DELETE FROM growth_checkins WHERE account_id=?1 AND kind=?2",
            params![account_id, kind],
        )?;
        tx.execute(
            "INSERT INTO growth_plans(account_id,kind,started_at) VALUES(?1,?2,?3)
             ON CONFLICT(account_id,kind) DO UPDATE SET started_at=excluded.started_at",
            params![account_id, kind, now],
        )?;
        tx.commit()
    }

    fn record_growth_checkin(
        &self,
        account_id: &str,
        kind: &str,
        task_id: &str,
        completed: bool,
        proof_note: &str,
        feeling: &str,
    ) -> rusqlite::Result<()> {
        if !is_valid_kind(kind) {
            return Err(rusqlite::Error::InvalidParameterName(
                "invalid personality kind".to_string(),
            ));
        }
        let connection = self.open()?;
        let now = unix_time();
        if completed {
            connection.execute(
                "INSERT OR IGNORE INTO growth_plans(account_id,kind,started_at)
                 VALUES(?1,?2,?3)",
                params![account_id, kind, now],
            )?;
        }
        let clean_proof = if completed {
            normalize_text(proof_note, 400)
        } else {
            String::new()
        };
        let clean_feeling = if completed {
            normalize_feeling(feeling).to_string()
        } else {
            String::new()
        };
        let completed_at = if completed { now } else { 0 };
        connection.execute(
            "INSERT INTO growth_checkins(account_id,kind,task_id,completed,proof_note,feeling,completed_at,updated_at)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8)
             ON CONFLICT(account_id,kind,task_id) DO UPDATE SET
               completed=excluded.completed,
               proof_note=excluded.proof_note,
               feeling=excluded.feeling,
               completed_at=excluded.completed_at,
               updated_at=excluded.updated_at",
            params![
                account_id,
                kind,
                normalize_short(task_id, 40, "task"),
                if completed { 1 } else { 0 },
                clean_proof,
                clean_feeling,
                completed_at,
                now,
            ],
        )?;
        Ok(())
    }

    fn add_growth_note(
        &self,
        account_id: &str,
        category: &str,
        energy_level: &str,
        title: &str,
        body: &str,
    ) -> rusqlite::Result<GrowthNote> {
        let connection = self.open()?;
        let now = unix_time();
        let id = new_id("note");
        let category = normalize_note_category(category).to_string();
        let energy_level = normalize_energy_level(energy_level).to_string();
        let title = normalize_short(title, 60, "日常观察记录");
        let body = normalize_text(body, 1000);
        connection.execute(
            "INSERT INTO growth_notes(id,account_id,category,energy_level,title,body,created_at)
             VALUES(?1,?2,?3,?4,?5,?6,?7)",
            params![id, account_id, category, energy_level, title, body, now],
        )?;
        Ok(GrowthNote {
            id,
            account_id: account_id.to_string(),
            category,
            energy_level,
            title,
            body,
            created_at: now,
        })
    }

    fn delete_growth_note(&self, account_id: &str, note_id: &str) -> rusqlite::Result<()> {
        let connection = self.open()?;
        let owner_id = active_owner_user_id(&connection);
        connection.execute(
            "DELETE FROM growth_notes WHERE id=?1 AND account_id=?2",
            params![note_id, account_id],
        )?;
        let now = unix_time();
        connection.execute(
            "INSERT OR IGNORE INTO sync_outbox(account_id,entity_type,entity_id,revision,operation,created_at)
             VALUES(?1,'growth_note',?2,?3,'delete',?3)",
            params![owner_id, note_id, now],
        )?;
        Ok(())
    }
}

fn ensure_local_account_columns(tx: &Transaction<'_>) -> rusqlite::Result<()> {
    let mut existing = std::collections::HashSet::new();
    {
        let mut stmt = tx.prepare("PRAGMA table_info(local_accounts)")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(1))?;
        for col in rows {
            existing.insert(col?);
        }
    }
    if !existing.contains("owner_user_id") {
        tx.execute(
            "ALTER TABLE local_accounts ADD COLUMN owner_user_id TEXT NOT NULL DEFAULT 'guest'",
            [],
        )?;
    }
    Ok(())
}

fn active_owner_user_id(connection: &Connection) -> String {
    connection
        .query_row(
            "SELECT value FROM app_state WHERE key='active_owner_user_id'",
            [],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .ok()
        .flatten()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| GUEST_OWNER_ID.to_string())
}

fn switch_owner_user_tx(tx: &Transaction<'_>, owner_user_id: &str) -> rusqlite::Result<()> {
    let owner = if owner_user_id.trim().is_empty() {
        GUEST_OWNER_ID
    } else {
        owner_user_id.trim()
    };
    tx.execute(
        "INSERT INTO app_state(key,value) VALUES('active_owner_user_id',?1)
         ON CONFLICT(key) DO UPDATE SET value=excluded.value",
        params![owner],
    )?;
    ensure_namespace_default_account(tx, owner)
}

fn ensure_namespace_default_account(
    tx: &Transaction<'_>,
    owner_user_id: &str,
) -> rusqlite::Result<()> {
    let count: i64 = tx.query_row(
        "SELECT COUNT(*) FROM local_accounts WHERE owner_user_id=?1",
        params![owner_user_id],
        |row| row.get(0),
    )?;
    if count == 0 {
        let now = unix_time();
        let id = new_id("local");
        tx.execute(
            "INSERT INTO local_accounts(id,display_name,created_at,updated_at,provider,owner_user_id)
             VALUES(?1,'我的档案',?2,?2,?3,?4)",
            params![id, now, LOCAL_PROVIDER, owner_user_id],
        )?;
        tx.execute(
            "INSERT OR REPLACE INTO app_state(key,value) VALUES('active_account_id',?1)",
            params![id],
        )?;
        return Ok(());
    }
    let active: Option<String> = tx
        .query_row(
            "SELECT value FROM app_state WHERE key='active_account_id'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let active_belongs = active
        .as_deref()
        .map(|id| {
            tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM local_accounts WHERE id=?1 AND owner_user_id=?2)",
                params![id, owner_user_id],
                |r| r.get::<_, bool>(0),
            )
            .unwrap_or(false)
        })
        .unwrap_or(false);
    if !active_belongs {
        let id: String = tx.query_row(
            "SELECT id FROM local_accounts WHERE owner_user_id=?1 ORDER BY created_at, id LIMIT 1",
            params![owner_user_id],
            |row| row.get(0),
        )?;
        tx.execute(
            "INSERT OR REPLACE INTO app_state(key,value) VALUES('active_account_id',?1)",
            params![id],
        )?;
    }
    Ok(())
}

fn ensure_default_account(tx: &Transaction<'_>) -> rusqlite::Result<()> {
    let owner = tx
        .query_row(
            "SELECT value FROM app_state WHERE key='active_owner_user_id'",
            [],
            |row| row.get::<_, String>(0),
        )
        .optional()?
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| GUEST_OWNER_ID.to_string());
    tx.execute(
        "INSERT OR IGNORE INTO app_state(key,value) VALUES('active_owner_user_id',?1)",
        params![owner],
    )?;
    ensure_namespace_default_account(tx, &owner)
}

fn active_account_id(connection: &Connection) -> rusqlite::Result<String> {
    connection.query_row(
        "SELECT value FROM app_state WHERE key='active_account_id'",
        [],
        |row| row.get(0),
    )
}

fn load_account(connection: &Connection, id: &str) -> rusqlite::Result<LocalAccount> {
    connection.query_row(
        "SELECT id,display_name,created_at,updated_at,revision FROM local_accounts WHERE id=?1",
        params![id],
        account_from_row,
    )
}

fn account_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<LocalAccount> {
    Ok(LocalAccount {
        id: row.get(0)?,
        display_name: row.get(1)?,
        created_at: row.get(2)?,
        updated_at: row.get(3)?,
        revision: row.get(4)?,
    })
}

fn assessment_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<StoredAssessment> {
    Ok(StoredAssessment {
        report_id: row.get(0)?,
        account_id: row.get(1)?,
        kind: row.get(2)?,
        confidence: row.get::<_, i64>(3)?.clamp(0, 100) as u8,
        question_count: row.get::<_, i64>(4)?.max(0) as usize,
        answers: decode_answers(&row.get::<_, String>(5)?),
        completed_at: row.get(6)?,
        revision: row.get(7)?,
        sync_state: row.get(8)?,
    })
}

fn draft_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<AssessmentDraft> {
    Ok(AssessmentDraft {
        account_id: row.get(0)?,
        question_count: row.get::<_, i64>(1)?.max(0) as usize,
        step: row.get::<_, i64>(2)?.max(0) as usize,
        answers: decode_answers(&row.get::<_, String>(3)?),
        updated_at: row.get(4)?,
        revision: row.get(5)?,
    })
}

fn circle_contact_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<CircleContact> {
    Ok(CircleContact {
        id: row.get(0)?,
        account_id: row.get(1)?,
        name: row.get(2)?,
        relation_role: row.get(3)?,
        kind: row.get(4)?,
        note: row.get(5)?,
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
        revision: row.get(8)?,
    })
}

fn team_workspace_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<TeamWorkspace> {
    let members_raw: String = row.get(3)?;
    let members: Vec<TeamMember> = serde_json::from_str(&members_raw).unwrap_or_default();
    Ok(TeamWorkspace {
        id: row.get(0)?,
        account_id: row.get(1)?,
        name: row.get(2)?,
        members,
        created_at: row.get(4)?,
        updated_at: row.get(5)?,
        revision: row.get(6)?,
    })
}

fn ensure_growth_checkin_columns(tx: &Transaction<'_>) -> rusqlite::Result<()> {
    let mut existing = std::collections::HashSet::new();
    {
        let mut stmt = tx.prepare("PRAGMA table_info(growth_checkins)")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(1))?;
        for col in rows {
            existing.insert(col?);
        }
    }
    if !existing.contains("proof_note") {
        tx.execute(
            "ALTER TABLE growth_checkins ADD COLUMN proof_note TEXT NOT NULL DEFAULT ''",
            [],
        )?;
    }
    if !existing.contains("feeling") {
        tx.execute(
            "ALTER TABLE growth_checkins ADD COLUMN feeling TEXT NOT NULL DEFAULT ''",
            [],
        )?;
    }
    if !existing.contains("completed_at") {
        tx.execute(
            "ALTER TABLE growth_checkins ADD COLUMN completed_at INTEGER NOT NULL DEFAULT 0",
            [],
        )?;
    }
    Ok(())
}

fn growth_plan_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<GrowthPlan> {
    Ok(GrowthPlan {
        account_id: row.get(0)?,
        kind: row.get(1)?,
        started_at: row.get(2)?,
    })
}

fn growth_checkin_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<GrowthCheckin> {
    Ok(GrowthCheckin {
        account_id: row.get(0)?,
        kind: row.get(1)?,
        task_id: row.get(2)?,
        completed: row.get::<_, i64>(3)? != 0,
        proof_note: row.get(4)?,
        feeling: row.get(5)?,
        completed_at: row.get(6)?,
        updated_at: row.get(7)?,
    })
}

fn normalize_feeling(raw: &str) -> &'static str {
    match raw.trim() {
        "great" => "great",
        "stretched" => "stretched",
        "retry" => "retry",
        _ => "great",
    }
}

fn growth_note_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<GrowthNote> {
    Ok(GrowthNote {
        id: row.get(0)?,
        account_id: row.get(1)?,
        category: row.get(2)?,
        energy_level: row.get(3)?,
        title: row.get(4)?,
        body: row.get(5)?,
        created_at: row.get(6)?,
    })
}

fn insert_assessment(
    connection: &Connection,
    assessment: &StoredAssessment,
) -> rusqlite::Result<()> {
    connection.execute(
        "INSERT INTO assessments(report_id,account_id,kind,confidence,question_count,answers,
          completed_at,updated_at,revision,sync_state) VALUES(?1,?2,?3,?4,?5,?6,?7,?7,?8,?9)
         ON CONFLICT(report_id) DO UPDATE SET account_id=excluded.account_id,kind=excluded.kind,
          confidence=excluded.confidence,question_count=excluded.question_count,answers=excluded.answers,
          updated_at=excluded.updated_at,revision=assessments.revision+1,sync_state='pending'",
        params![
            assessment.report_id,
            assessment.account_id,
            assessment.kind,
            assessment.confidence as i64,
            assessment.question_count as i64,
            encode_answers(&assessment.answers),
            assessment.completed_at,
            assessment.revision,
            assessment.sync_state
        ],
    )?;
    connection.execute(
        "INSERT OR IGNORE INTO sync_outbox(account_id,entity_type,entity_id,revision,operation,created_at)
         VALUES(?1,'assessment',?2,?3,'upsert',?4)",
        params![
            assessment.account_id,
            assessment.report_id,
            assessment.revision,
            unix_time()
        ],
    )?;
    Ok(())
}

pub fn encode_answers(answers: &HashMap<String, i32>) -> String {
    let mut items = answers.iter().collect::<Vec<_>>();
    items.sort_by(|left, right| left.0.cmp(right.0));
    items
        .into_iter()
        .map(|(key, value)| format!("{key}={}", (*value).clamp(-3, 3)))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn decode_answers(value: &str) -> HashMap<String, i32> {
    value
        .lines()
        .filter_map(|line| {
            let (key, value) = line.split_once('=')?;
            if !key.starts_with('q') {
                return None;
            }
            Some((key.to_string(), value.parse::<i32>().ok()?.clamp(-3, 3)))
        })
        .collect()
}

pub fn relation_role_label(role: &str) -> &'static str {
    match role {
        "partner" => "伴侣",
        "friend" => "挚友",
        "colleague" => "同事",
        "manager" => "上级",
        "report" => "下属",
        "family" => "家人",
        "study" => "学习搭档",
        _ => "重要关系",
    }
}

pub fn energy_level_label(level: &str) -> &'static str {
    match level {
        "high" => "高能充能",
        "drained" => "明显消耗",
        _ => "状态平稳",
    }
}

fn normalize_relation_role(role: &str) -> &'static str {
    match role {
        "partner" => "partner",
        "friend" => "friend",
        "colleague" => "colleague",
        "manager" => "manager",
        "report" => "report",
        "family" => "family",
        "study" => "study",
        _ => "friend",
    }
}

fn normalize_note_category(cat: &str) -> &'static str {
    match cat {
        "career" => "career",
        "learning" => "learning",
        "love" => "love",
        "life" => "life",
        "friendship" => "friendship",
        _ => "growth",
    }
}

fn normalize_energy_level(level: &str) -> &'static str {
    match level {
        "high" => "high",
        "drained" => "drained",
        _ => "steady",
    }
}

fn normalize_name(name: &str) -> String {
    normalize_short(name, 24, "未命名档案")
}

fn normalize_short(input: &str, max_chars: usize, fallback: &str) -> String {
    let value = input.trim().chars().take(max_chars).collect::<String>();
    if value.is_empty() {
        fallback.to_string()
    } else {
        value
    }
}

fn normalize_text(input: &str, max_chars: usize) -> String {
    input.trim().chars().take(max_chars).collect()
}

fn valid_entity_id(id: &str) -> bool {
    (4..=96).contains(&id.len())
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn is_valid_kind(kind: &str) -> bool {
    matches!(
        kind,
        "INTJ"
            | "INTP"
            | "ENTJ"
            | "ENTP"
            | "INFJ"
            | "INFP"
            | "ENFJ"
            | "ENFP"
            | "ISTJ"
            | "ISFJ"
            | "ESTJ"
            | "ESFJ"
            | "ISTP"
            | "ISFP"
            | "ESTP"
            | "ESFP"
    )
}

pub fn unix_time() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_secs() as i64)
        .unwrap_or_default()
}

fn new_id(prefix: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos())
        .unwrap_or_default();
    let seq = ID_SEQ.fetch_add(1, Ordering::Relaxed);
    format!("{prefix}-{nanos:032x}-{seq:04x}")
}
