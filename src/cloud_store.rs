use crate::account_store::{
    unix_time, AccountBackupBundle, AccountSnapshot, AssessmentDraft, BackupImportSummary,
    CircleContact, CloudSyncItem, GrowthCheckin, GrowthNote, GrowthPlan, LocalAccount,
    StoredAssessment, TeamMember, TeamWorkspace,
};
use crate::entitlement::{
    mask_phone_display, stack_duration_expiry, subtract_duration_expiry, SKU_PASS_30D,
};
use rusqlite::{params, Connection, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static CLOUD_ID_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudUser {
    pub id: String,
    pub phone_e164: String,
    pub phone_verified_at: i64,
    pub email: Option<String>,
    pub email_verified_at: Option<i64>,
    #[serde(skip_serializing)]
    pub password_hash: Option<String>,
    pub nickname: String,
    pub status: String,
    pub created_at: i64,
    pub updated_at: i64,
}

impl CloudUser {
    pub fn phone_masked(&self) -> String {
        mask_phone_display(&self.phone_e164)
    }

    pub fn has_password(&self) -> bool {
        self.password_hash
            .as_deref()
            .map(|h| !h.trim().is_empty())
            .unwrap_or(false)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingAuthTicket {
    pub ticket: String,
    pub provider: String,
    pub subject_id: String,
    pub open_id: String,
    pub email: Option<String>,
    pub password_hash: Option<String>,
    pub nickname: String,
    pub expires_at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudSessionRecord {
    pub id: String,
    pub user_id: String,
    pub device_id: String,
    pub platform: String,
    pub device_name: String,
    pub expires_at: i64,
    pub created_at: i64,
    pub last_seen_at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudEntitlementState {
    pub user_id: String,
    pub plan_code: String,
    pub access_expires_at: Option<i64>,
    pub updated_at: i64,
    pub version: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaymentOrder {
    pub order_no: String,
    pub user_id: String,
    pub sku_code: String,
    pub quantity: i64,
    pub amount_fen: i64,
    pub currency: String,
    pub channel: String,
    pub status: String,
    pub channel_trade_no: Option<String>,
    pub created_at: i64,
    pub paid_at: Option<i64>,
    pub expires_at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudLedgerEntry {
    pub id: String,
    pub event_id: String,
    pub user_id: String,
    pub order_no: Option<String>,
    pub delta_days: i64,
    pub expires_after: Option<i64>,
    pub action: String,
    pub note: String,
    pub created_at: i64,
}

#[derive(Clone, Debug)]
pub struct SqliteCloudRepository {
    path: PathBuf,
}

impl SqliteCloudRepository {
    pub fn new(path: impl AsRef<Path>) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
        }
    }

    pub fn open(&self) -> rusqlite::Result<Connection> {
        let connection = Connection::open(&self.path)?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.busy_timeout(std::time::Duration::from_secs(5))?;
        Ok(connection)
    }

    pub fn initialize(&self) -> rusqlite::Result<()> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;
        }
        let mut connection = self.open()?;
        let tx = connection.transaction()?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS users (
               id TEXT PRIMARY KEY,
               phone_e164 TEXT NOT NULL,
               phone_active_key TEXT UNIQUE,
               phone_verified_at INTEGER NOT NULL,
               email TEXT,
               email_active_key TEXT UNIQUE,
               email_verified_at INTEGER,
               password_hash TEXT,
               nickname TEXT NOT NULL DEFAULT '',
               status TEXT NOT NULL DEFAULT 'active',
               created_at INTEGER NOT NULL,
               updated_at INTEGER NOT NULL,
               deleted_at INTEGER
             );
             CREATE TABLE IF NOT EXISTS user_oauth_bindings (
               id TEXT PRIMARY KEY,
               user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
               provider TEXT NOT NULL,
               subject_id TEXT NOT NULL,
               open_id TEXT NOT NULL DEFAULT '',
               nickname TEXT NOT NULL DEFAULT '',
               created_at INTEGER NOT NULL,
               UNIQUE(provider, subject_id)
             );
             CREATE TABLE IF NOT EXISTS verification_codes (
               id TEXT PRIMARY KEY,
               channel TEXT NOT NULL,
               target TEXT NOT NULL,
               purpose TEXT NOT NULL,
               code_hash TEXT NOT NULL,
               attempts INTEGER NOT NULL DEFAULT 0,
               expires_at INTEGER NOT NULL,
               consumed_at INTEGER,
               client_ip TEXT NOT NULL DEFAULT '',
               created_at INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_vcode_target_time
               ON verification_codes(channel, target, created_at DESC);
             CREATE TABLE IF NOT EXISTS pending_auth_tickets (
               ticket TEXT PRIMARY KEY,
               provider TEXT NOT NULL,
               subject_id TEXT NOT NULL,
               open_id TEXT NOT NULL DEFAULT '',
               email TEXT,
               password_hash TEXT,
               nickname TEXT NOT NULL DEFAULT '',
               expires_at INTEGER NOT NULL,
               consumed_at INTEGER,
               created_at INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS user_sessions (
               id TEXT PRIMARY KEY,
               user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
               token_hash TEXT NOT NULL UNIQUE,
               device_id TEXT NOT NULL DEFAULT '',
               platform TEXT NOT NULL,
               device_name TEXT NOT NULL DEFAULT '',
               expires_at INTEGER NOT NULL,
               revoked_at INTEGER,
               created_at INTEGER NOT NULL,
               last_seen_at INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_sessions_user
               ON user_sessions(user_id, revoked_at);
             CREATE TABLE IF NOT EXISTS user_entitlements (
               user_id TEXT PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
               plan_code TEXT NOT NULL DEFAULT 'free',
               access_expires_at INTEGER,
               updated_at INTEGER NOT NULL,
               version INTEGER NOT NULL DEFAULT 1
             );
             CREATE TABLE IF NOT EXISTS payment_orders (
               order_no TEXT PRIMARY KEY,
               user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
               sku_code TEXT NOT NULL,
               quantity INTEGER NOT NULL DEFAULT 1,
               amount_fen INTEGER NOT NULL,
               currency TEXT NOT NULL DEFAULT 'CNY',
               channel TEXT NOT NULL,
               status TEXT NOT NULL DEFAULT 'pending',
               channel_trade_no TEXT UNIQUE,
               client_ip TEXT NOT NULL DEFAULT '',
               created_at INTEGER NOT NULL,
               paid_at INTEGER,
               expires_at INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_orders_user_created
               ON payment_orders(user_id, created_at DESC);
             CREATE TABLE IF NOT EXISTS entitlement_ledger (
               id TEXT PRIMARY KEY,
               event_id TEXT NOT NULL UNIQUE,
               user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
               order_no TEXT,
               delta_days INTEGER NOT NULL DEFAULT 0,
               expires_after INTEGER,
               action TEXT NOT NULL,
               note TEXT NOT NULL DEFAULT '',
               created_at INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_ledger_user_created
               ON entitlement_ledger(user_id, created_at DESC);
             CREATE TABLE IF NOT EXISTS cloud_sync_records (
               user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
               entity_type TEXT NOT NULL,
               entity_id TEXT NOT NULL,
               revision INTEGER NOT NULL,
               deleted INTEGER NOT NULL DEFAULT 0,
               payload_json TEXT NOT NULL,
               updated_at INTEGER NOT NULL,
               server_seq INTEGER NOT NULL,
               PRIMARY KEY(user_id, entity_type, entity_id)
             );
             CREATE INDEX IF NOT EXISTS idx_sync_user_seq
               ON cloud_sync_records(user_id, server_seq ASC);
             CREATE TABLE IF NOT EXISTS web_guest_records (
               guest_id TEXT NOT NULL,
               entity_type TEXT NOT NULL,
               entity_id TEXT NOT NULL,
               payload_json TEXT NOT NULL,
               updated_at INTEGER NOT NULL,
               PRIMARY KEY(guest_id, entity_type, entity_id)
             );
             CREATE INDEX IF NOT EXISTS idx_guest_updated
               ON web_guest_records(updated_at);",
        )?;
        tx.commit()
    }

    pub fn find_active_user_by_id(&self, user_id: &str) -> rusqlite::Result<Option<CloudUser>> {
        let conn = self.open()?;
        conn.query_row(
            "SELECT id,phone_e164,phone_verified_at,email,email_verified_at,password_hash,nickname,status,created_at,updated_at
             FROM users WHERE id=?1 AND status='active'",
            params![user_id],
            cloud_user_from_row,
        )
        .optional()
    }

    pub fn find_active_user_by_phone(
        &self,
        phone_e164: &str,
    ) -> rusqlite::Result<Option<CloudUser>> {
        let conn = self.open()?;
        conn.query_row(
            "SELECT id,phone_e164,phone_verified_at,email,email_verified_at,password_hash,nickname,status,created_at,updated_at
             FROM users WHERE phone_active_key=?1 AND status='active'",
            params![phone_e164],
            cloud_user_from_row,
        )
        .optional()
    }

    pub fn find_active_user_by_email(&self, email: &str) -> rusqlite::Result<Option<CloudUser>> {
        let conn = self.open()?;
        conn.query_row(
            "SELECT id,phone_e164,phone_verified_at,email,email_verified_at,password_hash,nickname,status,created_at,updated_at
             FROM users WHERE email_active_key=?1 AND status='active'",
            params![email.to_ascii_lowercase()],
            cloud_user_from_row,
        )
        .optional()
    }

    pub fn find_user_by_oauth(
        &self,
        provider: &str,
        subject_id: &str,
    ) -> rusqlite::Result<Option<CloudUser>> {
        let conn = self.open()?;
        conn.query_row(
            "SELECT u.id,u.phone_e164,u.phone_verified_at,u.email,u.email_verified_at,u.password_hash,u.nickname,u.status,u.created_at,u.updated_at
             FROM user_oauth_bindings b
             JOIN users u ON b.user_id=u.id
             WHERE b.provider=?1 AND b.subject_id=?2 AND u.status='active'",
            params![provider, subject_id],
            cloud_user_from_row,
        )
        .optional()
    }

    pub fn create_user_with_phone(
        &self,
        phone_e164: &str,
        email: Option<&str>,
        password_hash: Option<&str>,
        nickname: &str,
        now_unix: i64,
    ) -> rusqlite::Result<CloudUser> {
        let mut conn = self.open()?;
        let tx = conn.transaction()?;
        let id = new_cloud_id("usr");
        let email_key = email.map(|e| e.trim().to_ascii_lowercase());
        let nick = if nickname.trim().is_empty() {
            format!("用户{}", &phone_e164[phone_e164.len().saturating_sub(4)..])
        } else {
            nickname.trim().chars().take(24).collect()
        };
        tx.execute(
            "INSERT INTO users(
               id,phone_e164,phone_active_key,phone_verified_at,email,email_active_key,email_verified_at,
               password_hash,nickname,status,created_at,updated_at
             ) VALUES(?1,?2,?2,?3,?4,?5,?6,?7,?8,'active',?3,?3)",
            params![
                id,
                phone_e164,
                now_unix,
                email_key.as_deref(),
                email_key.as_deref(),
                email_key.as_ref().map(|_| now_unix),
                password_hash,
                nick
            ],
        )?;
        tx.execute(
            "INSERT INTO user_entitlements(user_id,plan_code,access_expires_at,updated_at,version)
             VALUES(?1,'free',NULL,?2,1)",
            params![id, now_unix],
        )?;
        ensure_user_default_profile_tx(&tx, &id, now_unix)?;
        tx.commit()?;
        Ok(CloudUser {
            id,
            phone_e164: phone_e164.to_string(),
            phone_verified_at: now_unix,
            email: email_key,
            email_verified_at: email.map(|_| now_unix),
            password_hash: password_hash.map(str::to_string),
            nickname: nick,
            status: "active".to_string(),
            created_at: now_unix,
            updated_at: now_unix,
        })
    }

    pub fn attach_oauth_binding(
        &self,
        user_id: &str,
        provider: &str,
        subject_id: &str,
        open_id: &str,
        nickname: &str,
        now_unix: i64,
    ) -> rusqlite::Result<()> {
        let conn = self.open()?;
        conn.execute(
            "INSERT INTO user_oauth_bindings(id,user_id,provider,subject_id,open_id,nickname,created_at)
             VALUES(?1,?2,?3,?4,?5,?6,?7)
             ON CONFLICT(provider,subject_id) DO UPDATE SET
               user_id=excluded.user_id,open_id=excluded.open_id,nickname=excluded.nickname",
            params![
                new_cloud_id("oab"),
                user_id,
                provider,
                subject_id,
                open_id,
                nickname,
                now_unix
            ],
        )?;
        Ok(())
    }

    pub fn bind_user_email(
        &self,
        user_id: &str,
        email: &str,
        now_unix: i64,
    ) -> rusqlite::Result<()> {
        let lower = email.trim().to_ascii_lowercase();
        let conn = self.open()?;
        conn.execute(
            "UPDATE users SET email=?2,email_active_key=?2,email_verified_at=?3,updated_at=?3
             WHERE id=?1 AND status='active'",
            params![user_id, lower, now_unix],
        )?;
        Ok(())
    }

    pub fn set_user_password(
        &self,
        user_id: &str,
        password_hash: &str,
        now_unix: i64,
    ) -> rusqlite::Result<()> {
        let conn = self.open()?;
        conn.execute(
            "UPDATE users SET password_hash=?2,updated_at=?3 WHERE id=?1 AND status='active'",
            params![user_id, password_hash, now_unix],
        )?;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn store_verification_code(
        &self,
        channel: &str,
        target: &str,
        purpose: &str,
        code_hash: &str,
        client_ip: &str,
        expires_at: i64,
        now_unix: i64,
    ) -> rusqlite::Result<String> {
        let conn = self.open()?;
        let id = new_cloud_id("vc");
        conn.execute(
            "INSERT INTO verification_codes(id,channel,target,purpose,code_hash,attempts,expires_at,client_ip,created_at)
             VALUES(?1,?2,?3,?4,?5,0,?6,?7,?8)",
            params![id, channel, target, purpose, code_hash, expires_at, client_ip, now_unix],
        )?;
        Ok(id)
    }

    pub fn count_recent_codes(
        &self,
        channel: &str,
        target: &str,
        purpose: &str,
        since_unix: i64,
    ) -> rusqlite::Result<(i64, Option<i64>)> {
        let conn = self.open()?;
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM verification_codes WHERE channel=?1 AND target=?2 AND created_at>=?3",
            params![channel, target, since_unix],
            |r| r.get(0),
        )?;
        let last: Option<i64> = conn
            .query_row(
                "SELECT MAX(created_at) FROM verification_codes WHERE channel=?1 AND target=?2 AND purpose=?3",
                params![channel, target, purpose],
                |r| r.get(0),
            )
            .optional()?
            .flatten();
        Ok((count, last))
    }

    pub fn consume_verification_code(
        &self,
        channel: &str,
        target: &str,
        purpose: &str,
        expected_hash: &str,
        now_unix: i64,
    ) -> rusqlite::Result<bool> {
        let mut conn = self.open()?;
        let tx = conn.transaction()?;
        let row: Option<(String, String, i64, i64)> = tx
            .query_row(
                "SELECT id, code_hash, attempts, expires_at
                 FROM verification_codes
                 WHERE channel=?1 AND target=?2 AND purpose=?3 AND consumed_at IS NULL
                 ORDER BY created_at DESC LIMIT 1",
                params![channel, target, purpose],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()?;
        let Some((id, stored_hash, attempts, expires_at)) = row else {
            return Ok(false);
        };
        if now_unix >= expires_at || attempts >= 5 {
            tx.execute(
                "UPDATE verification_codes SET consumed_at=?2 WHERE id=?1",
                params![id, now_unix],
            )?;
            tx.commit()?;
            return Ok(false);
        }
        if stored_hash != expected_hash {
            let new_attempts = attempts + 1;
            if new_attempts >= 5 {
                tx.execute(
                    "UPDATE verification_codes SET attempts=?2, consumed_at=?3 WHERE id=?1",
                    params![id, new_attempts, now_unix],
                )?;
            } else {
                tx.execute(
                    "UPDATE verification_codes SET attempts=?2 WHERE id=?1",
                    params![id, new_attempts],
                )?;
            }
            tx.commit()?;
            return Ok(false);
        }
        tx.execute(
            "UPDATE verification_codes SET consumed_at=?2 WHERE id=?1",
            params![id, now_unix],
        )?;
        tx.commit()?;
        Ok(true)
    }

    pub fn create_pending_ticket(
        &self,
        ticket: &PendingAuthTicket,
        now_unix: i64,
    ) -> rusqlite::Result<()> {
        let conn = self.open()?;
        conn.execute(
            "INSERT INTO pending_auth_tickets(
               ticket,provider,subject_id,open_id,email,password_hash,nickname,expires_at,created_at
             ) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![
                ticket.ticket,
                ticket.provider,
                ticket.subject_id,
                ticket.open_id,
                ticket.email,
                ticket.password_hash,
                ticket.nickname,
                ticket.expires_at,
                now_unix
            ],
        )?;
        Ok(())
    }

    pub fn consume_pending_ticket(
        &self,
        ticket_id: &str,
        now_unix: i64,
    ) -> rusqlite::Result<Option<PendingAuthTicket>> {
        let mut conn = self.open()?;
        let tx = conn.transaction()?;
        let row: Option<PendingAuthTicket> = tx
            .query_row(
                "SELECT ticket,provider,subject_id,open_id,email,password_hash,nickname,expires_at
                 FROM pending_auth_tickets
                 WHERE ticket=?1 AND consumed_at IS NULL AND expires_at > ?2",
                params![ticket_id, now_unix],
                |r| {
                    Ok(PendingAuthTicket {
                        ticket: r.get(0)?,
                        provider: r.get(1)?,
                        subject_id: r.get(2)?,
                        open_id: r.get(3)?,
                        email: r.get(4)?,
                        password_hash: r.get(5)?,
                        nickname: r.get(6)?,
                        expires_at: r.get(7)?,
                    })
                },
            )
            .optional()?;
        if row.is_some() {
            tx.execute(
                "UPDATE pending_auth_tickets SET consumed_at=?2 WHERE ticket=?1",
                params![ticket_id, now_unix],
            )?;
        }
        tx.commit()?;
        Ok(row)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn create_session(
        &self,
        user_id: &str,
        token_hash: &str,
        device_id: &str,
        platform: &str,
        device_name: &str,
        expires_at: i64,
        now_unix: i64,
    ) -> rusqlite::Result<CloudSessionRecord> {
        let conn = self.open()?;
        let id = new_cloud_id("ses");
        conn.execute(
            "INSERT INTO user_sessions(id,user_id,token_hash,device_id,platform,device_name,expires_at,created_at,last_seen_at)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?8)",
            params![id, user_id, token_hash, device_id, platform, device_name, expires_at, now_unix],
        )?;
        Ok(CloudSessionRecord {
            id,
            user_id: user_id.to_string(),
            device_id: device_id.to_string(),
            platform: platform.to_string(),
            device_name: device_name.to_string(),
            expires_at,
            created_at: now_unix,
            last_seen_at: now_unix,
        })
    }

    pub fn lookup_session_user(
        &self,
        token_hash: &str,
        now_unix: i64,
    ) -> rusqlite::Result<Option<CloudUser>> {
        let conn = self.open()?;
        let user: Option<CloudUser> = conn
            .query_row(
                "SELECT u.id,u.phone_e164,u.phone_verified_at,u.email,u.email_verified_at,u.password_hash,u.nickname,u.status,u.created_at,u.updated_at
                 FROM user_sessions s
                 JOIN users u ON s.user_id=u.id
                 WHERE s.token_hash=?1 AND s.revoked_at IS NULL AND s.expires_at > ?2 AND u.status='active'",
                params![token_hash, now_unix],
                cloud_user_from_row,
            )
            .optional()?;
        if let Some(ref u) = user {
            let _ = conn.execute(
                "UPDATE user_sessions SET last_seen_at=?2 WHERE token_hash=?1 AND last_seen_at < ?2 - 60",
                params![token_hash, now_unix],
            );
            let _ = u;
        }
        Ok(user)
    }

    pub fn revoke_session_by_hash(&self, token_hash: &str, now_unix: i64) -> rusqlite::Result<()> {
        let conn = self.open()?;
        conn.execute(
            "UPDATE user_sessions SET revoked_at=?2 WHERE token_hash=?1 AND revoked_at IS NULL",
            params![token_hash, now_unix],
        )?;
        Ok(())
    }

    pub fn delete_user_account(&self, user_id: &str, now_unix: i64) -> rusqlite::Result<()> {
        let mut conn = self.open()?;
        let tx = conn.transaction()?;
        let deleted_phone = format!("deleted:{user_id}:{now_unix}");
        tx.execute(
            "UPDATE users
             SET status='deleted',
                 phone_e164=?2,
                 phone_active_key=NULL,
                 email=NULL,
                 email_active_key=NULL,
                 password_hash=NULL,
                 nickname='已注销用户',
                 updated_at=?3,
                 deleted_at=?3
             WHERE id=?1 AND status='active'",
            params![user_id, deleted_phone, now_unix],
        )?;
        tx.execute(
            "DELETE FROM user_oauth_bindings WHERE user_id=?1",
            params![user_id],
        )?;
        tx.execute(
            "UPDATE user_sessions SET revoked_at=?2 WHERE user_id=?1 AND revoked_at IS NULL",
            params![user_id, now_unix],
        )?;
        tx.execute(
            "DELETE FROM cloud_sync_records WHERE user_id=?1",
            params![user_id],
        )?;
        tx.commit()
    }

    pub fn get_entitlement(&self, user_id: &str) -> rusqlite::Result<CloudEntitlementState> {
        let conn = self.open()?;
        conn.query_row(
            "SELECT user_id,plan_code,access_expires_at,updated_at,version
             FROM user_entitlements WHERE user_id=?1",
            params![user_id],
            |r| {
                Ok(CloudEntitlementState {
                    user_id: r.get(0)?,
                    plan_code: r.get(1)?,
                    access_expires_at: r.get(2)?,
                    updated_at: r.get(3)?,
                    version: r.get(4)?,
                })
            },
        )
        .optional()
        .map(|opt| {
            opt.unwrap_or(CloudEntitlementState {
                user_id: user_id.to_string(),
                plan_code: "free".to_string(),
                access_expires_at: None,
                updated_at: 0,
                version: 1,
            })
        })
    }

    pub fn list_ledger(
        &self,
        user_id: &str,
        limit: usize,
    ) -> rusqlite::Result<Vec<CloudLedgerEntry>> {
        let conn = self.open()?;
        let mut stmt = conn.prepare(
            "SELECT id,event_id,user_id,order_no,delta_days,expires_after,action,note,created_at
             FROM entitlement_ledger WHERE user_id=?1
             ORDER BY created_at DESC, rowid DESC LIMIT ?2",
        )?;
        let rows = stmt
            .query_map(params![user_id, limit.max(1) as i64], |r| {
                Ok(CloudLedgerEntry {
                    id: r.get(0)?,
                    event_id: r.get(1)?,
                    user_id: r.get(2)?,
                    order_no: r.get(3)?,
                    delta_days: r.get(4)?,
                    expires_after: r.get(5)?,
                    action: r.get(6)?,
                    note: r.get(7)?,
                    created_at: r.get(8)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn create_payment_order(
        &self,
        user_id: &str,
        sku_code: &str,
        quantity: i64,
        amount_fen: i64,
        channel: &str,
        client_ip: &str,
        now_unix: i64,
    ) -> rusqlite::Result<PaymentOrder> {
        let conn = self.open()?;
        let order_no = format!(
            "ord_{now_unix}_{:04x}",
            CLOUD_ID_SEQ.fetch_add(1, Ordering::Relaxed) & 0xffff
        );
        let expires_at = now_unix + 1800;
        conn.execute(
            "INSERT INTO payment_orders(
               order_no,user_id,sku_code,quantity,amount_fen,currency,channel,status,client_ip,created_at,expires_at
             ) VALUES(?1,?2,?3,?4,?5,'CNY',?6,'pending',?7,?8,?9)",
            params![order_no, user_id, sku_code, quantity, amount_fen, channel, client_ip, now_unix, expires_at],
        )?;
        Ok(PaymentOrder {
            order_no,
            user_id: user_id.to_string(),
            sku_code: sku_code.to_string(),
            quantity,
            amount_fen,
            currency: "CNY".to_string(),
            channel: channel.to_string(),
            status: "pending".to_string(),
            channel_trade_no: None,
            created_at: now_unix,
            paid_at: None,
            expires_at,
        })
    }

    pub fn get_payment_order(&self, order_no: &str) -> rusqlite::Result<Option<PaymentOrder>> {
        let conn = self.open()?;
        conn.query_row(
            "SELECT order_no,user_id,sku_code,quantity,amount_fen,currency,channel,status,channel_trade_no,created_at,paid_at,expires_at
             FROM payment_orders WHERE order_no=?1",
            params![order_no],
            payment_order_from_row,
        )
        .optional()
    }

    pub fn has_ledger_event(&self, event_id: &str) -> rusqlite::Result<bool> {
        let conn = self.open()?;
        conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM entitlement_ledger WHERE event_id=?1)",
            params![event_id],
            |r| r.get(0),
        )
    }

    pub fn mark_order_paid_and_grant(
        &self,
        order_no: &str,
        channel_trade_no: &str,
        event_id: &str,
        delta_days: i64,
        note: &str,
        now_unix: i64,
    ) -> rusqlite::Result<(bool, CloudEntitlementState)> {
        let mut conn = self.open()?;
        let tx = conn.transaction()?;
        let order = tx
            .query_row(
                "SELECT order_no,user_id,sku_code,quantity,amount_fen,currency,channel,status,channel_trade_no,created_at,paid_at,expires_at
                 FROM payment_orders WHERE order_no=?1",
                params![order_no],
                payment_order_from_row,
            )
            .optional()?
            .ok_or(rusqlite::Error::QueryReturnedNoRows)?;

        let dup: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM entitlement_ledger WHERE event_id=?1)",
            params![event_id],
            |r| r.get(0),
        )?;
        if dup || order.status == "paid" {
            let state = load_entitlement_tx(&tx, &order.user_id)?;
            return Ok((false, state));
        }

        tx.execute(
            "UPDATE payment_orders SET status='paid', channel_trade_no=?2, paid_at=?3 WHERE order_no=?1",
            params![order_no, channel_trade_no, now_unix],
        )?;
        let new_state = apply_duration_tx(
            &tx,
            &order.user_id,
            &order.sku_code,
            Some(order_no),
            event_id,
            delta_days,
            "grant_duration",
            note,
            now_unix,
        )?;
        tx.commit()?;
        Ok((true, new_state))
    }

    /// Directly grant stacked duration days (for Apple IAP or Ed25519 redemption code).
    #[allow(clippy::too_many_arguments)]
    pub fn apply_duration_grant(
        &self,
        user_id: &str,
        sku_code: &str,
        event_id: &str,
        order_no: Option<&str>,
        delta_days: i64,
        action: &str,
        note: &str,
        now_unix: i64,
    ) -> rusqlite::Result<(bool, CloudEntitlementState)> {
        let mut conn = self.open()?;
        let tx = conn.transaction()?;
        let dup: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM entitlement_ledger WHERE event_id=?1)",
            params![event_id],
            |r| r.get(0),
        )?;
        if dup {
            let state = load_entitlement_tx(&tx, user_id)?;
            return Ok((false, state));
        }
        let state = apply_duration_tx(
            &tx, user_id, sku_code, order_no, event_id, delta_days, action, note, now_unix,
        )?;
        tx.commit()?;
        Ok((true, state))
    }

    pub fn apply_refund_revoke(
        &self,
        order_no: &str,
        refund_event_id: &str,
        revoke_days: i64,
        note: &str,
        now_unix: i64,
    ) -> rusqlite::Result<(bool, CloudEntitlementState)> {
        let mut conn = self.open()?;
        let tx = conn.transaction()?;
        let order = tx
            .query_row(
                "SELECT order_no,user_id,sku_code,quantity,amount_fen,currency,channel,status,channel_trade_no,created_at,paid_at,expires_at
                 FROM payment_orders WHERE order_no=?1",
                params![order_no],
                payment_order_from_row,
            )
            .optional()?
            .ok_or(rusqlite::Error::QueryReturnedNoRows)?;

        let dup: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM entitlement_ledger WHERE event_id=?1)",
            params![refund_event_id],
            |r| r.get(0),
        )?;
        if dup {
            let state = load_entitlement_tx(&tx, &order.user_id)?;
            return Ok((false, state));
        }

        tx.execute(
            "UPDATE payment_orders SET status='refunded' WHERE order_no=?1",
            params![order_no],
        )?;
        let current = load_entitlement_tx(&tx, &order.user_id)?;
        let new_exp = subtract_duration_expiry(current.access_expires_at, now_unix, revoke_days);
        let new_plan = if new_exp.map(|t| t > now_unix).unwrap_or(false) {
            current.plan_code.clone()
        } else {
            "free".to_string()
        };
        tx.execute(
            "INSERT INTO user_entitlements(user_id,plan_code,access_expires_at,updated_at,version)
             VALUES(?1,?2,?3,?4,1)
             ON CONFLICT(user_id) DO UPDATE SET
               plan_code=excluded.plan_code,
               access_expires_at=excluded.access_expires_at,
               updated_at=excluded.updated_at,
               version=user_entitlements.version+1",
            params![order.user_id, new_plan, new_exp, now_unix],
        )?;
        tx.execute(
            "INSERT INTO entitlement_ledger(id,event_id,user_id,order_no,delta_days,expires_after,action,note,created_at)
             VALUES(?1,?2,?3,?4,?5,?6,'refund_revoke',?7,?8)",
            params![
                new_cloud_id("ldg"),
                refund_event_id,
                order.user_id,
                order_no,
                -revoke_days.abs(),
                new_exp,
                note,
                now_unix
            ],
        )?;
        let final_state = load_entitlement_tx(&tx, &order.user_id)?;
        tx.commit()?;
        Ok((true, final_state))
    }

    pub fn push_sync_batch(
        &self,
        user_id: &str,
        items: &[CloudSyncItem],
        now_unix: i64,
    ) -> rusqlite::Result<i64> {
        let mut conn = self.open()?;
        let tx = conn.transaction()?;
        let mut max_seq: i64 = tx.query_row(
            "SELECT COALESCE(MAX(server_seq), 0) FROM cloud_sync_records WHERE user_id=?1",
            params![user_id],
            |r| r.get(0),
        )?;
        for item in items {
            let existing: Option<(i64, i64)> = tx
                .query_row(
                    "SELECT revision, updated_at FROM cloud_sync_records
                     WHERE user_id=?1 AND entity_type=?2 AND entity_id=?3",
                    params![user_id, item.entity_type, item.entity_id],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            let should_apply = match existing {
                None => true,
                Some((rev, upd)) => {
                    item.revision > rev || (item.revision == rev && item.updated_at >= upd)
                }
            };
            if should_apply {
                max_seq += 1;
                let upd = if item.updated_at > 0 {
                    item.updated_at
                } else {
                    now_unix
                };
                tx.execute(
                    "INSERT INTO cloud_sync_records(user_id,entity_type,entity_id,revision,deleted,payload_json,updated_at,server_seq)
                     VALUES(?1,?2,?3,?4,?5,?6,?7,?8)
                     ON CONFLICT(user_id,entity_type,entity_id) DO UPDATE SET
                       revision=excluded.revision,
                       deleted=excluded.deleted,
                       payload_json=excluded.payload_json,
                       updated_at=excluded.updated_at,
                       server_seq=excluded.server_seq",
                    params![
                        user_id,
                        item.entity_type,
                        item.entity_id,
                        item.revision.max(1),
                        if item.deleted { 1 } else { 0 },
                        item.payload_json,
                        upd,
                        max_seq
                    ],
                )?;
            }
        }
        tx.commit()?;
        Ok(max_seq)
    }

    pub fn pull_sync_since(
        &self,
        user_id: &str,
        since_seq: i64,
    ) -> rusqlite::Result<(Vec<CloudSyncItem>, i64)> {
        let conn = self.open()?;
        let mut stmt = conn.prepare(
            "SELECT entity_type,entity_id,revision,deleted,payload_json,updated_at,server_seq
             FROM cloud_sync_records
             WHERE user_id=?1 AND server_seq > ?2
             ORDER BY server_seq ASC",
        )?;
        let items = stmt
            .query_map(params![user_id, since_seq], |r| {
                Ok(CloudSyncItem {
                    entity_type: r.get(0)?,
                    entity_id: r.get(1)?,
                    revision: r.get(2)?,
                    deleted: r.get::<_, i64>(3)? != 0,
                    payload_json: r.get(4)?,
                    updated_at: r.get(5)?,
                    server_seq: r.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let max_seq: i64 = conn.query_row(
            "SELECT COALESCE(MAX(server_seq), 0) FROM cloud_sync_records WHERE user_id=?1",
            params![user_id],
            |r| r.get(0),
        )?;
        Ok((items, max_seq))
    }

    // ==================== Web Multi-User / Guest Domain Snapshot Helpers ====================

    pub fn user_snapshot(&self, user_id: &str) -> rusqlite::Result<AccountSnapshot> {
        let conn = self.open()?;
        let active_id: Option<String> = conn
            .query_row(
                "SELECT payload_json FROM cloud_sync_records
                 WHERE user_id=?1 AND entity_type='active_profile' AND entity_id='active' AND deleted=0",
                params![user_id],
                |r| r.get::<_, String>(0),
            )
            .optional()?
            .and_then(|raw| serde_json::from_str::<String>(&raw).ok());

        let mut stmt = conn.prepare(
            "SELECT entity_type,entity_id,revision,deleted,payload_json,updated_at,server_seq
             FROM cloud_sync_records WHERE user_id=?1 AND deleted=0 ORDER BY server_seq ASC",
        )?;
        let rows = stmt
            .query_map(params![user_id], sync_item_from_row)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(build_snapshot_from_items(&rows, active_id.as_deref()))
    }

    pub fn guest_snapshot(&self, guest_id: Option<&str>) -> rusqlite::Result<AccountSnapshot> {
        let Some(gid) = guest_id.filter(|s| !s.trim().is_empty()) else {
            return Ok(build_snapshot_from_items(&[], None));
        };
        let conn = self.open()?;
        let active_id: Option<String> = conn
            .query_row(
                "SELECT payload_json FROM web_guest_records
                 WHERE guest_id=?1 AND entity_type='active_profile' AND entity_id='active'",
                params![gid],
                |r| r.get::<_, String>(0),
            )
            .optional()?
            .and_then(|raw| serde_json::from_str::<String>(&raw).ok());
        let mut stmt = conn.prepare(
            "SELECT entity_type,entity_id,1,0,payload_json,updated_at,0
             FROM web_guest_records WHERE guest_id=?1 AND entity_type!='active_profile' ORDER BY updated_at ASC",
        )?;
        let rows = stmt
            .query_map(params![gid], sync_item_from_row)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(build_snapshot_from_items(&rows, active_id.as_deref()))
    }

    pub fn guest_record_count(&self) -> rusqlite::Result<i64> {
        let conn = self.open()?;
        conn.query_row("SELECT COUNT(*) FROM web_guest_records", [], |r| r.get(0))
    }

    pub fn purge_expired_guests(&self, cutoff_unix: i64) -> rusqlite::Result<usize> {
        let conn = self.open()?;
        conn.execute(
            "DELETE FROM web_guest_records WHERE updated_at < ?1",
            params![cutoff_unix],
        )
    }

    pub fn save_domain_item(
        &self,
        owner: &WebOwner<'_>,
        entity_type: &str,
        entity_id: &str,
        payload_json: &str,
        now_unix: i64,
    ) -> rusqlite::Result<()> {
        match owner {
            WebOwner::User(uid) => {
                let mut conn = self.open()?;
                let tx = conn.transaction()?;
                upsert_cloud_sync_tx(
                    &tx,
                    uid,
                    entity_type,
                    entity_id,
                    false,
                    payload_json,
                    now_unix,
                )?;
                tx.commit()
            }
            WebOwner::Guest(gid) => {
                let conn = self.open()?;
                conn.execute(
                    "INSERT INTO web_guest_records(guest_id,entity_type,entity_id,payload_json,updated_at)
                     VALUES(?1,?2,?3,?4,?5)
                     ON CONFLICT(guest_id,entity_type,entity_id) DO UPDATE SET
                       payload_json=excluded.payload_json,updated_at=excluded.updated_at",
                    params![gid, entity_type, entity_id, payload_json, now_unix],
                )?;
                Ok(())
            }
        }
    }

    pub fn delete_domain_item(
        &self,
        owner: &WebOwner<'_>,
        entity_type: &str,
        entity_id: &str,
        now_unix: i64,
    ) -> rusqlite::Result<()> {
        match owner {
            WebOwner::User(uid) => {
                let mut conn = self.open()?;
                let tx = conn.transaction()?;
                upsert_cloud_sync_tx(&tx, uid, entity_type, entity_id, true, "{}", now_unix)?;
                tx.commit()
            }
            WebOwner::Guest(gid) => {
                let conn = self.open()?;
                conn.execute(
                    "DELETE FROM web_guest_records WHERE guest_id=?1 AND entity_type=?2 AND entity_id=?3",
                    params![gid, entity_type, entity_id],
                )?;
                Ok(())
            }
        }
    }

    pub fn find_assessment_for_owner(
        &self,
        owner: &WebOwner<'_>,
        report_id: &str,
    ) -> rusqlite::Result<Option<StoredAssessment>> {
        let conn = self.open()?;
        let raw: Option<String> = match owner {
            WebOwner::User(uid) => conn
                .query_row(
                    "SELECT payload_json FROM cloud_sync_records
                     WHERE user_id=?1 AND entity_type='assessment' AND entity_id=?2 AND deleted=0",
                    params![uid, report_id],
                    |r| r.get(0),
                )
                .optional()?,
            WebOwner::Guest(gid) => conn
                .query_row(
                    "SELECT payload_json FROM web_guest_records
                     WHERE guest_id=?1 AND entity_type='assessment' AND entity_id=?2",
                    params![gid, report_id],
                    |r| r.get(0),
                )
                .optional()?,
        };
        Ok(raw.and_then(|s| serde_json::from_str::<StoredAssessment>(&s).ok()))
    }

    pub fn find_any_assessment_by_id(
        &self,
        report_id: &str,
    ) -> rusqlite::Result<Option<StoredAssessment>> {
        let conn = self.open()?;
        if let Some(raw) = conn
            .query_row(
                "SELECT payload_json FROM cloud_sync_records
                 WHERE entity_type='assessment' AND entity_id=?1 AND deleted=0 LIMIT 1",
                params![report_id],
                |r| r.get::<_, String>(0),
            )
            .optional()?
        {
            if let Ok(a) = serde_json::from_str::<StoredAssessment>(&raw) {
                return Ok(Some(a));
            }
        }
        if let Some(raw) = conn
            .query_row(
                "SELECT payload_json FROM web_guest_records
                 WHERE entity_type='assessment' AND entity_id=?1 LIMIT 1",
                params![report_id],
                |r| r.get::<_, String>(0),
            )
            .optional()?
        {
            return Ok(serde_json::from_str::<StoredAssessment>(&raw).ok());
        }
        Ok(None)
    }

    pub fn merge_web_guest_into_user(
        &self,
        guest_id: &str,
        user_id: &str,
        now_unix: i64,
    ) -> rusqlite::Result<usize> {
        let mut conn = self.open()?;
        let tx = conn.transaction()?;
        let rows: Vec<(String, String, String, i64)> = {
            let mut stmt = tx.prepare(
                "SELECT entity_type,entity_id,payload_json,updated_at
                 FROM web_guest_records WHERE guest_id=?1 AND entity_type!='active_profile'",
            )?;
            let mapped = stmt
                .query_map(params![guest_id], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
                })?
                .collect::<Result<Vec<_>, _>>()?;
            mapped
        };
        let count = rows.len();
        for (et, eid, payload, upd) in rows {
            upsert_cloud_sync_tx(&tx, user_id, &et, &eid, false, &payload, upd.max(now_unix))?;
        }
        tx.execute(
            "DELETE FROM web_guest_records WHERE guest_id=?1",
            params![guest_id],
        )?;
        tx.commit()?;
        Ok(count)
    }

    pub fn export_backup_json_for_snapshot(snapshot: &AccountSnapshot) -> Result<String, String> {
        let bundle = AccountBackupBundle {
            format: "mbti-local-backup".to_string(),
            exported_at: unix_time(),
            active_account_id: snapshot.active.id.clone(),
            accounts: snapshot.accounts.clone(),
            assessments: snapshot.assessments.clone(),
            drafts: snapshot.drafts.clone(),
            circle_contacts: snapshot.circle_contacts.clone(),
            teams: snapshot.teams.clone(),
            growth_plans: snapshot.growth_plans.clone(),
            growth_checkins: snapshot.growth_checkins.clone(),
            growth_notes: snapshot.growth_notes.clone(),
        };
        serde_json::to_string_pretty(&bundle).map_err(|e| format!("encode backup: {e}"))
    }

    pub fn import_backup_for_owner(
        &self,
        owner: &WebOwner<'_>,
        raw_json: &str,
        now_unix: i64,
    ) -> Result<BackupImportSummary, String> {
        let bundle: AccountBackupBundle =
            serde_json::from_str(raw_json).map_err(|e| format!("备份 JSON 格式无效：{e}"))?;
        if bundle.format != "mbti-local-backup" || bundle.accounts.is_empty() {
            return Err("不支持的备份文件格式或不包含有效档案。".to_string());
        }
        let mut summary = BackupImportSummary::default();
        for acc in &bundle.accounts {
            let json = serde_json::to_string(acc).map_err(|e| e.to_string())?;
            self.save_domain_item(owner, "profile", &acc.id, &json, now_unix)
                .map_err(|e| e.to_string())?;
            summary.accounts_imported += 1;
        }
        for a in &bundle.assessments {
            let json = serde_json::to_string(a).map_err(|e| e.to_string())?;
            self.save_domain_item(owner, "assessment", &a.report_id, &json, now_unix)
                .map_err(|e| e.to_string())?;
            summary.assessments_imported += 1;
        }
        for d in &bundle.drafts {
            let json = serde_json::to_string(d).map_err(|e| e.to_string())?;
            let id = format!("{}:{}", d.account_id, d.question_count);
            self.save_domain_item(owner, "draft", &id, &json, now_unix)
                .map_err(|e| e.to_string())?;
        }
        for c in &bundle.circle_contacts {
            let json = serde_json::to_string(c).map_err(|e| e.to_string())?;
            self.save_domain_item(owner, "circle", &c.id, &json, now_unix)
                .map_err(|e| e.to_string())?;
            summary.contacts_imported += 1;
        }
        for t in &bundle.teams {
            let json = serde_json::to_string(t).map_err(|e| e.to_string())?;
            self.save_domain_item(owner, "team", &t.id, &json, now_unix)
                .map_err(|e| e.to_string())?;
            summary.teams_imported += 1;
        }
        for gp in &bundle.growth_plans {
            let json = serde_json::to_string(gp).map_err(|e| e.to_string())?;
            let id = format!("{}:{}", gp.account_id, gp.kind);
            self.save_domain_item(owner, "growth_plan", &id, &json, now_unix)
                .map_err(|e| e.to_string())?;
        }
        for gc in &bundle.growth_checkins {
            let json = serde_json::to_string(gc).map_err(|e| e.to_string())?;
            let id = format!("{}:{}:{}", gc.account_id, gc.kind, gc.task_id);
            self.save_domain_item(owner, "growth_checkin", &id, &json, now_unix)
                .map_err(|e| e.to_string())?;
            summary.checkins_imported += 1;
        }
        for gn in &bundle.growth_notes {
            let json = serde_json::to_string(gn).map_err(|e| e.to_string())?;
            self.save_domain_item(owner, "growth_note", &gn.id, &json, now_unix)
                .map_err(|e| e.to_string())?;
            summary.notes_imported += 1;
        }
        let active_json =
            serde_json::to_string(&bundle.active_account_id).map_err(|e| e.to_string())?;
        self.save_domain_item(owner, "active_profile", "active", &active_json, now_unix)
            .map_err(|e| e.to_string())?;
        Ok(summary)
    }
}

#[derive(Clone, Copy, Debug)]
pub enum WebOwner<'a> {
    User(&'a str),
    Guest(&'a str),
}

fn upsert_cloud_sync_tx(
    tx: &Transaction<'_>,
    user_id: &str,
    entity_type: &str,
    entity_id: &str,
    deleted: bool,
    payload_json: &str,
    now_unix: i64,
) -> rusqlite::Result<()> {
    let next_seq: i64 = tx.query_row(
        "SELECT COALESCE(MAX(server_seq), 0) + 1 FROM cloud_sync_records WHERE user_id=?1",
        params![user_id],
        |r| r.get(0),
    )?;
    let next_rev: i64 = tx
        .query_row(
            "SELECT revision + 1 FROM cloud_sync_records
             WHERE user_id=?1 AND entity_type=?2 AND entity_id=?3",
            params![user_id, entity_type, entity_id],
            |r| r.get(0),
        )
        .optional()?
        .unwrap_or(1);
    tx.execute(
        "INSERT INTO cloud_sync_records(user_id,entity_type,entity_id,revision,deleted,payload_json,updated_at,server_seq)
         VALUES(?1,?2,?3,?4,?5,?6,?7,?8)
         ON CONFLICT(user_id,entity_type,entity_id) DO UPDATE SET
           revision=excluded.revision,
           deleted=excluded.deleted,
           payload_json=excluded.payload_json,
           updated_at=excluded.updated_at,
           server_seq=excluded.server_seq",
        params![
            user_id,
            entity_type,
            entity_id,
            next_rev,
            if deleted { 1 } else { 0 },
            payload_json,
            now_unix,
            next_seq
        ],
    )?;
    Ok(())
}

fn ensure_user_default_profile_tx(
    tx: &Transaction<'_>,
    user_id: &str,
    now_unix: i64,
) -> rusqlite::Result<()> {
    let pid = format!("local-{user_id}-main");
    let acc = LocalAccount {
        id: pid.clone(),
        display_name: "我的档案".to_string(),
        created_at: now_unix,
        updated_at: now_unix,
        revision: 1,
    };
    let payload = serde_json::to_string(&acc).unwrap_or_else(|_| "{}".into());
    upsert_cloud_sync_tx(tx, user_id, "profile", &pid, false, &payload, now_unix)?;
    let active_json = serde_json::to_string(&pid).unwrap_or_else(|_| "\"\"".into());
    upsert_cloud_sync_tx(
        tx,
        user_id,
        "active_profile",
        "active",
        false,
        &active_json,
        now_unix,
    )?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn apply_duration_tx(
    tx: &Transaction<'_>,
    user_id: &str,
    sku_code: &str,
    order_no: Option<&str>,
    event_id: &str,
    delta_days: i64,
    action: &str,
    note: &str,
    now_unix: i64,
) -> rusqlite::Result<CloudEntitlementState> {
    let current = load_entitlement_tx(tx, user_id)?;
    let new_exp = stack_duration_expiry(current.access_expires_at, now_unix, delta_days);
    let plan = if sku_code.trim().is_empty() {
        SKU_PASS_30D.to_string()
    } else {
        sku_code.trim().to_string()
    };
    tx.execute(
        "INSERT INTO user_entitlements(user_id,plan_code,access_expires_at,updated_at,version)
         VALUES(?1,?2,?3,?4,1)
         ON CONFLICT(user_id) DO UPDATE SET
           plan_code=excluded.plan_code,
           access_expires_at=excluded.access_expires_at,
           updated_at=excluded.updated_at,
           version=user_entitlements.version+1",
        params![user_id, plan, new_exp, now_unix],
    )?;
    tx.execute(
        "INSERT INTO entitlement_ledger(id,event_id,user_id,order_no,delta_days,expires_after,action,note,created_at)
         VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        params![
            new_cloud_id("ldg"),
            event_id,
            user_id,
            order_no,
            delta_days,
            new_exp,
            action,
            note,
            now_unix
        ],
    )?;
    load_entitlement_tx(tx, user_id)
}

fn load_entitlement_tx(
    tx: &Transaction<'_>,
    user_id: &str,
) -> rusqlite::Result<CloudEntitlementState> {
    tx.query_row(
        "SELECT user_id,plan_code,access_expires_at,updated_at,version
         FROM user_entitlements WHERE user_id=?1",
        params![user_id],
        |r| {
            Ok(CloudEntitlementState {
                user_id: r.get(0)?,
                plan_code: r.get(1)?,
                access_expires_at: r.get(2)?,
                updated_at: r.get(3)?,
                version: r.get(4)?,
            })
        },
    )
    .optional()
    .map(|opt| {
        opt.unwrap_or(CloudEntitlementState {
            user_id: user_id.to_string(),
            plan_code: "free".to_string(),
            access_expires_at: None,
            updated_at: 0,
            version: 1,
        })
    })
}

fn build_snapshot_from_items(items: &[CloudSyncItem], active_id: Option<&str>) -> AccountSnapshot {
    let mut accounts = Vec::new();
    let mut all_assessments = Vec::new();
    let mut all_drafts = Vec::new();
    let mut all_circle = Vec::new();
    let mut all_teams = Vec::new();
    let mut all_plans = Vec::new();
    let mut all_checkins = Vec::new();
    let mut all_notes = Vec::new();

    for item in items.iter().filter(|i| !i.deleted) {
        match item.entity_type.as_str() {
            "profile" => {
                if let Ok(acc) = serde_json::from_str::<LocalAccount>(&item.payload_json) {
                    accounts.push(acc);
                }
            }
            "assessment" => {
                if let Ok(a) = serde_json::from_str::<StoredAssessment>(&item.payload_json) {
                    all_assessments.push(a);
                }
            }
            "draft" => {
                if let Ok(d) = serde_json::from_str::<AssessmentDraft>(&item.payload_json) {
                    all_drafts.push(d);
                }
            }
            "circle" => {
                if let Ok(c) = serde_json::from_str::<CircleContact>(&item.payload_json) {
                    all_circle.push(c);
                }
            }
            "team" => {
                if let Ok(t) = serde_json::from_str::<TeamWorkspace>(&item.payload_json) {
                    all_teams.push(t);
                }
            }
            "growth_plan" => {
                if let Ok(gp) = serde_json::from_str::<GrowthPlan>(&item.payload_json) {
                    all_plans.push(gp);
                }
            }
            "growth_checkin" => {
                if let Ok(gc) = serde_json::from_str::<GrowthCheckin>(&item.payload_json) {
                    all_checkins.push(gc);
                }
            }
            "growth_note" => {
                if let Ok(gn) = serde_json::from_str::<GrowthNote>(&item.payload_json) {
                    all_notes.push(gn);
                }
            }
            _ => {}
        }
    }

    accounts.sort_by(|a, b| a.created_at.cmp(&b.created_at).then(a.id.cmp(&b.id)));
    if accounts.is_empty() {
        accounts.push(LocalAccount {
            id: "guest-default".to_string(),
            display_name: "我的档案".to_string(),
            created_at: unix_time(),
            updated_at: unix_time(),
            revision: 1,
        });
    }
    let active = active_id
        .and_then(|aid| accounts.iter().find(|a| a.id == aid))
        .cloned()
        .unwrap_or_else(|| accounts[0].clone());
    let aid = active.id.clone();

    let known_ids: HashSet<&str> = accounts.iter().map(|a| a.id.as_str()).collect();
    let keep_for_active =
        |target: &str| target == aid || (accounts.len() == 1 && !known_ids.contains(target));

    let mut assessments: Vec<_> = all_assessments
        .into_iter()
        .filter(|a| keep_for_active(&a.account_id))
        .collect();
    assessments.sort_by_key(|a| std::cmp::Reverse(a.completed_at));
    let best = assessments
        .iter()
        .cloned()
        .max_by_key(|a| (a.question_count, a.completed_at));

    let drafts = all_drafts
        .into_iter()
        .filter(|d| keep_for_active(&d.account_id))
        .collect();
    let mut circle_contacts: Vec<_> = all_circle
        .into_iter()
        .filter(|c| keep_for_active(&c.account_id))
        .collect();
    circle_contacts.sort_by_key(|a| std::cmp::Reverse(a.updated_at));
    let mut teams: Vec<_> = all_teams
        .into_iter()
        .filter(|t| keep_for_active(&t.account_id))
        .collect();
    teams.sort_by_key(|a| std::cmp::Reverse(a.updated_at));
    let growth_plans = all_plans
        .into_iter()
        .filter(|p| keep_for_active(&p.account_id))
        .collect();
    let growth_checkins = all_checkins
        .into_iter()
        .filter(|c| keep_for_active(&c.account_id))
        .collect();
    let mut growth_notes: Vec<_> = all_notes
        .into_iter()
        .filter(|n| keep_for_active(&n.account_id))
        .collect();
    growth_notes.sort_by_key(|a| std::cmp::Reverse(a.created_at));

    AccountSnapshot {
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
    }
}

fn sync_item_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<CloudSyncItem> {
    Ok(CloudSyncItem {
        entity_type: row.get(0)?,
        entity_id: row.get(1)?,
        revision: row.get(2)?,
        deleted: row.get::<_, i64>(3)? != 0,
        payload_json: row.get(4)?,
        updated_at: row.get(5)?,
        server_seq: row.get(6)?,
    })
}

fn cloud_user_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<CloudUser> {
    Ok(CloudUser {
        id: row.get(0)?,
        phone_e164: row.get(1)?,
        phone_verified_at: row.get(2)?,
        email: row.get(3)?,
        email_verified_at: row.get(4)?,
        password_hash: row.get(5)?,
        nickname: row.get(6)?,
        status: row.get(7)?,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
    })
}

fn payment_order_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<PaymentOrder> {
    Ok(PaymentOrder {
        order_no: row.get(0)?,
        user_id: row.get(1)?,
        sku_code: row.get(2)?,
        quantity: row.get(3)?,
        amount_fen: row.get(4)?,
        currency: row.get(5)?,
        channel: row.get(6)?,
        status: row.get(7)?,
        channel_trade_no: row.get(8)?,
        created_at: row.get(9)?,
        paid_at: row.get(10)?,
        expires_at: row.get(11)?,
    })
}

pub fn normalize_team_members(members: Vec<TeamMember>) -> Vec<TeamMember> {
    members
        .into_iter()
        .take(8)
        .enumerate()
        .map(|(i, m)| TeamMember {
            name: if m.name.trim().is_empty() {
                format!("成员 {}", i + 1)
            } else {
                m.name.trim().chars().take(24).collect()
            },
            role: if m.role.trim().is_empty() {
                "成员".to_string()
            } else {
                m.role.trim().chars().take(24).collect()
            },
            kind: m.kind,
        })
        .collect()
}

pub fn new_cloud_id(prefix: &str) -> String {
    let mut rnd = [0u8; 8];
    let _ = getrandom::getrandom(&mut rnd);
    let seq = CLOUD_ID_SEQ.fetch_add(1, Ordering::Relaxed);
    let hex: String = rnd.iter().map(|b| format!("{b:02x}")).collect();
    format!("{prefix}_{hex}_{seq:04x}")
}
