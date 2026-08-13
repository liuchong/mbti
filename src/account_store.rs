use rusqlite::{params, Connection, OptionalExtension, Transaction};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const LOCAL_PROVIDER: &str = "local-sqlite";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalAccount {
    pub id: String,
    pub display_name: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub revision: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssessmentDraft {
    pub account_id: String,
    pub question_count: usize,
    pub step: usize,
    pub answers: HashMap<String, i32>,
    pub updated_at: i64,
    pub revision: i64,
}

#[derive(Clone, Debug)]
pub struct AccountSnapshot {
    pub active: LocalAccount,
    pub accounts: Vec<LocalAccount>,
    pub assessments: Vec<StoredAssessment>,
    pub best: Option<StoredAssessment>,
    pub drafts: Vec<AssessmentDraft>,
}

/// Storage contract used by the assessment domain. A future server, WebDAV or
/// cloud-drive implementation can satisfy the same contract without changing
/// scoring, reports, or account-facing UI.
pub trait AccountRepository {
    fn snapshot(&self) -> rusqlite::Result<AccountSnapshot>;
    fn create_account(&self, display_name: &str) -> rusqlite::Result<LocalAccount>;
    fn rename_account(&self, account_id: &str, display_name: &str) -> rusqlite::Result<()>;
    fn switch_account(&self, account_id: &str) -> rusqlite::Result<()>;
    fn record_assessment(&self, assessment: &StoredAssessment) -> rusqlite::Result<()>;
    fn save_draft(&self, draft: &AssessmentDraft) -> rusqlite::Result<()>;
    fn clear_draft(&self, account_id: &str, question_count: usize) -> rusqlite::Result<()>;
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
/// Implementations exchange versioned domain records, never SQLite files.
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
            "PRAGMA user_version = 1;
             CREATE TABLE IF NOT EXISTS local_accounts (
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
             );",
        )?;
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

    pub fn active_account_id(&self) -> rusqlite::Result<String> {
        let connection = self.open()?;
        active_account_id(&connection)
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
}

impl AccountRepository for SqliteAccountRepository {
    fn snapshot(&self) -> rusqlite::Result<AccountSnapshot> {
        let connection = self.open()?;
        let active_id = active_account_id(&connection)?;
        let active = load_account(&connection, &active_id)?;
        let mut statement = connection.prepare(
            "SELECT id, display_name, created_at, updated_at, revision
             FROM local_accounts ORDER BY created_at, id",
        )?;
        let accounts = statement
            .query_map([], account_from_row)?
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
        Ok(AccountSnapshot {
            active,
            accounts,
            assessments,
            best,
            drafts,
        })
    }

    fn create_account(&self, display_name: &str) -> rusqlite::Result<LocalAccount> {
        let mut connection = self.open()?;
        let tx = connection.transaction()?;
        let now = unix_time();
        let id = new_id("local");
        let display_name = normalize_name(display_name);
        tx.execute(
            "INSERT INTO local_accounts(id,display_name,created_at,updated_at,provider)
             VALUES(?1,?2,?3,?3,?4)",
            params![id, display_name, now, LOCAL_PROVIDER],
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
        let changed = connection.execute(
            "UPDATE local_accounts SET display_name=?2, updated_at=?3, revision=revision+1,
             sync_state='pending' WHERE id=?1",
            params![account_id, normalize_name(display_name), unix_time()],
        )?;
        if changed == 0 {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        Ok(())
    }

    fn switch_account(&self, account_id: &str) -> rusqlite::Result<()> {
        let connection = self.open()?;
        let exists = connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM local_accounts WHERE id=?1)",
            params![account_id],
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
}

fn ensure_default_account(tx: &Transaction<'_>) -> rusqlite::Result<()> {
    let count: i64 = tx.query_row("SELECT COUNT(*) FROM local_accounts", [], |row| row.get(0))?;
    if count == 0 {
        let now = unix_time();
        let id = new_id("local");
        tx.execute(
            "INSERT INTO local_accounts(id,display_name,created_at,updated_at,provider)
             VALUES(?1,'我的档案',?2,?2,?3)",
            params![id, now, LOCAL_PROVIDER],
        )?;
        tx.execute(
            "INSERT OR REPLACE INTO app_state(key,value) VALUES('active_account_id',?1)",
            params![id],
        )?;
    }
    let active: Option<String> = tx
        .query_row(
            "SELECT value FROM app_state WHERE key='active_account_id'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    if active.is_none() {
        let id: String = tx.query_row(
            "SELECT id FROM local_accounts ORDER BY created_at LIMIT 1",
            [],
            |row| row.get(0),
        )?;
        tx.execute(
            "INSERT OR REPLACE INTO app_state(key,value) VALUES('active_account_id',?1)",
            params![id],
        )?;
    }
    Ok(())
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
        params![assessment.report_id, assessment.account_id, assessment.kind,
            assessment.confidence as i64, assessment.question_count as i64,
            encode_answers(&assessment.answers), assessment.completed_at,
            assessment.revision, assessment.sync_state],
    )?;
    connection.execute(
        "INSERT OR IGNORE INTO sync_outbox(account_id,entity_type,entity_id,revision,operation,created_at)
         VALUES(?1,'assessment',?2,?3,'upsert',?4)",
        params![assessment.account_id, assessment.report_id, assessment.revision, unix_time()],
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

fn normalize_name(name: &str) -> String {
    let value = name.trim().chars().take(24).collect::<String>();
    if value.is_empty() {
        "未命名档案".to_string()
    } else {
        value
    }
}

fn unix_time() -> i64 {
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
    format!("{prefix}-{nanos:032x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accounts_and_assessments_are_isolated_and_switchable() {
        let root = std::env::temp_dir().join(new_id("mbti-account-test"));
        let store = SqliteAccountRepository::new(root.join("profiles.sqlite3"));
        store.initialize().unwrap();
        let first = store.snapshot().unwrap().active;
        let second = store.create_account("家庭成员").unwrap();
        let assessment = StoredAssessment {
            report_id: "intp-test-account".into(),
            account_id: second.id.clone(),
            kind: "INTP".into(),
            confidence: 72,
            question_count: 40,
            answers: HashMap::from([("q001".into(), -3)]),
            completed_at: unix_time(),
            revision: 1,
            sync_state: "pending".into(),
        };
        store.record_assessment(&assessment).unwrap();
        store
            .save_draft(&AssessmentDraft {
                account_id: second.id.clone(),
                question_count: 80,
                step: 41,
                answers: HashMap::from([("q001".into(), -3)]),
                updated_at: unix_time(),
                revision: 1,
            })
            .unwrap();
        assert_eq!(store.snapshot().unwrap().drafts[0].step, 41);
        store.clear_draft(&second.id, 80).unwrap();
        assert!(store.snapshot().unwrap().drafts.is_empty());
        assert_eq!(store.snapshot().unwrap().best.unwrap().kind, "INTP");
        store.switch_account(&first.id).unwrap();
        assert!(store.snapshot().unwrap().best.is_none());
        store.rename_account(&first.id, "工作档案").unwrap();
        assert_eq!(store.snapshot().unwrap().active.display_name, "工作档案");
        let _ = std::fs::remove_dir_all(root);
    }
}
