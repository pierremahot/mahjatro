use std::path::Path;
use std::sync::Mutex;

use rusqlite::{params, Connection, OptionalExtension};
use uuid::Uuid;

use mahjatro_core::{GameMode, ReplayPayload, ReplayVerification};

use crate::state::{
    sanitize_display_name, unix_now_secs, CloudSaveRecord, LeaderboardEntry, StoredReplay,
    UserProfile,
};

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn open(path: &str) -> Result<Self, String> {
        let conn = if path == ":memory:" {
            Connection::open_in_memory().map_err(|e| format!("sqlite open_in_memory: {e}"))?
        } else {
            if let Some(parent) = Path::new(path).parent() {
                if !parent.as_os_str().is_empty() {
                    std::fs::create_dir_all(parent)
                        .map_err(|e| format!("failed to create db dir: {e}"))?;
                }
            }
            Connection::open(path).map_err(|e| format!("sqlite open '{path}': {e}"))?
        };

        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA busy_timeout = 5000;
             PRAGMA foreign_keys = ON;

             CREATE TABLE IF NOT EXISTS users (
                 id TEXT PRIMARY KEY,
                 provider TEXT NOT NULL,
                 subject TEXT NOT NULL,
                 display_name TEXT NOT NULL,
                 share_scores INTEGER NOT NULL DEFAULT 1,
                 created_at INTEGER NOT NULL,
                 UNIQUE(provider, subject)
             );

             CREATE TABLE IF NOT EXISTS cloud_saves (
                 user_id TEXT PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
                 revision INTEGER NOT NULL,
                 meta_payload TEXT NOT NULL,
                 active_run_payload TEXT,
                 updated_at INTEGER NOT NULL
             );

             CREATE TABLE IF NOT EXISTS replays (
                 replay_id TEXT PRIMARY KEY,
                 user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
                 mode_json TEXT NOT NULL,
                 official_score INTEGER NOT NULL,
                 official_time_ms INTEGER NOT NULL,
                 is_purist INTEGER NOT NULL,
                 payload_json TEXT NOT NULL,
                 verification_json TEXT NOT NULL,
                 created_at INTEGER NOT NULL
             );

             CREATE INDEX IF NOT EXISTS idx_replays_score
                 ON replays (official_score DESC, official_time_ms ASC);",
        )
        .map_err(|e| format!("sqlite schema init: {e}"))?;

        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    pub fn upsert_user(
        &self,
        provider: &str,
        subject: &str,
        suggested_name: &str,
    ) -> Result<UserProfile, rusqlite::Error> {
        let conn = self.conn.lock().expect("db lock");
        if let Some(existing) = conn
            .query_row(
                "SELECT id, display_name, provider, share_scores, created_at
                 FROM users WHERE provider = ?1 AND subject = ?2",
                params![provider, subject],
                |row| {
                    let id_s: String = row.get(0)?;
                    let id = Uuid::parse_str(&id_s).unwrap_or_else(|_| Uuid::nil());
                    Ok(UserProfile {
                        id,
                        display_name: row.get(1)?,
                        provider: row.get(2)?,
                        share_scores: row.get::<_, i64>(3)? != 0,
                        created_at: row.get::<_, i64>(4)?.max(0) as u64,
                    })
                },
            )
            .optional()?
        {
            return Ok(existing);
        }

        let id = Uuid::new_v4();
        let display_name = sanitize_display_name(suggested_name)
            .unwrap_or_else(|| format!("Joueur{}", &id.to_string()[..6]));
        let created_at = unix_now_secs();
        conn.execute(
            "INSERT INTO users (id, provider, subject, display_name, share_scores, created_at)
             VALUES (?1, ?2, ?3, ?4, 1, ?5)",
            params![
                id.to_string(),
                provider,
                subject,
                display_name,
                created_at as i64
            ],
        )?;
        Ok(UserProfile {
            id,
            display_name,
            provider: provider.to_string(),
            share_scores: true,
            created_at,
        })
    }

    pub fn get_user(&self, user_id: Uuid) -> Result<Option<UserProfile>, rusqlite::Error> {
        let conn = self.conn.lock().expect("db lock");
        conn.query_row(
            "SELECT id, display_name, provider, share_scores, created_at
             FROM users WHERE id = ?1",
            params![user_id.to_string()],
            |row| {
                let id_s: String = row.get(0)?;
                let id = Uuid::parse_str(&id_s).unwrap_or(user_id);
                Ok(UserProfile {
                    id,
                    display_name: row.get(1)?,
                    provider: row.get(2)?,
                    share_scores: row.get::<_, i64>(3)? != 0,
                    created_at: row.get::<_, i64>(4)?.max(0) as u64,
                })
            },
        )
        .optional()
    }

    pub fn update_user_settings(
        &self,
        user_id: Uuid,
        display_name: Option<&str>,
        share_scores: Option<bool>,
    ) -> Result<Option<UserProfile>, rusqlite::Error> {
        let Some(mut user) = self.get_user(user_id)? else {
            return Ok(None);
        };
        if let Some(name) = display_name {
            user.display_name = name.to_string();
        }
        if let Some(share) = share_scores {
            user.share_scores = share;
        }
        let conn = self.conn.lock().expect("db lock");
        conn.execute(
            "UPDATE users SET display_name = ?1, share_scores = ?2 WHERE id = ?3",
            params![
                user.display_name,
                i64::from(user.share_scores),
                user_id.to_string()
            ],
        )?;
        Ok(Some(user))
    }

    pub fn get_cloud_save(
        &self,
        user_id: Uuid,
    ) -> Result<Option<CloudSaveRecord>, rusqlite::Error> {
        let conn = self.conn.lock().expect("db lock");
        conn.query_row(
            "SELECT revision, meta_payload, active_run_payload, updated_at
             FROM cloud_saves WHERE user_id = ?1",
            params![user_id.to_string()],
            |row| {
                Ok(CloudSaveRecord {
                    revision: row.get::<_, i64>(0)?.max(0) as u64,
                    meta_payload: row.get(1)?,
                    active_run_payload: row.get(2)?,
                    updated_at: row.get::<_, i64>(3)?.max(0) as u64,
                })
            },
        )
        .optional()
    }

    pub fn put_cloud_save(
        &self,
        user_id: Uuid,
        meta_payload: &str,
        active_run_payload: Option<&str>,
    ) -> Result<CloudSaveRecord, rusqlite::Error> {
        let conn = self.conn.lock().expect("db lock");
        let cur_rev: Option<i64> = conn
            .query_row(
                "SELECT revision FROM cloud_saves WHERE user_id = ?1",
                params![user_id.to_string()],
                |row| row.get(0),
            )
            .optional()?;
        let next_rev = cur_rev.unwrap_or(0).saturating_add(1);
        let updated_at = unix_now_secs();
        conn.execute(
            "INSERT INTO cloud_saves (user_id, revision, meta_payload, active_run_payload, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(user_id) DO UPDATE SET
                 revision = excluded.revision,
                 meta_payload = excluded.meta_payload,
                 active_run_payload = excluded.active_run_payload,
                 updated_at = excluded.updated_at",
            params![
                user_id.to_string(),
                next_rev,
                meta_payload,
                active_run_payload,
                updated_at as i64
            ],
        )?;
        Ok(CloudSaveRecord {
            revision: next_rev as u64,
            meta_payload: meta_payload.to_string(),
            active_run_payload: active_run_payload.map(str::to_string),
            updated_at,
        })
    }

    pub fn insert_replay(
        &self,
        entry: &LeaderboardEntry,
        payload: &ReplayPayload,
        verification: &ReplayVerification,
    ) -> Result<(), rusqlite::Error> {
        let mode_json = serde_json::to_string(&entry.mode).unwrap_or_default();
        let payload_json = serde_json::to_string(payload).unwrap_or_default();
        let verification_json = serde_json::to_string(verification).unwrap_or_default();
        let conn = self.conn.lock().expect("db lock");
        conn.execute(
            "INSERT INTO replays (
                replay_id, user_id, mode_json, official_score, official_time_ms,
                is_purist, payload_json, verification_json, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                entry.replay_id.to_string(),
                entry.user_id.to_string(),
                mode_json,
                entry.official_score,
                entry.official_time_ms as i64,
                i64::from(entry.is_purist),
                payload_json,
                verification_json,
                entry.created_at as i64,
            ],
        )?;
        Ok(())
    }

    pub fn list_leaderboard(&self, limit: usize) -> Result<Vec<LeaderboardEntry>, rusqlite::Error> {
        let conn = self.conn.lock().expect("db lock");
        let mut stmt = conn.prepare(
            "SELECT r.replay_id, r.user_id, u.display_name, r.mode_json,
                    r.official_score, r.official_time_ms, r.is_purist, r.created_at
             FROM replays r
             INNER JOIN users u ON u.id = r.user_id
             WHERE u.share_scores = 1
             ORDER BY r.official_score DESC, r.official_time_ms ASC
             LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            let rid_s: String = row.get(0)?;
            let uid_s: String = row.get(1)?;
            let mode_s: String = row.get(3)?;
            let mode: GameMode = serde_json::from_str(&mode_s)
                .unwrap_or(GameMode::ClassicPreset { preset_id: 0 });
            Ok(LeaderboardEntry {
                replay_id: Uuid::parse_str(&rid_s).unwrap_or_else(|_| Uuid::nil()),
                user_id: Uuid::parse_str(&uid_s).unwrap_or_else(|_| Uuid::nil()),
                display_name: row.get(2)?,
                mode,
                official_score: row.get(4)?,
                official_time_ms: row.get::<_, i64>(5)?.max(0) as u64,
                is_purist: row.get::<_, i64>(6)? != 0,
                created_at: row.get::<_, i64>(7)?.max(0) as u64,
            })
        })?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item?);
        }
        Ok(out)
    }

    pub fn get_public_replay(
        &self,
        replay_id: Uuid,
    ) -> Result<Option<StoredReplay>, rusqlite::Error> {
        let conn = self.conn.lock().expect("db lock");
        let row_opt = conn
            .query_row(
                "SELECT r.replay_id, r.user_id, u.display_name, r.mode_json,
                        r.official_score, r.official_time_ms, r.is_purist, r.created_at,
                        r.payload_json, r.verification_json
                 FROM replays r
                 INNER JOIN users u ON u.id = r.user_id
                 WHERE r.replay_id = ?1 AND u.share_scores = 1",
                params![replay_id.to_string()],
                |row| {
                    let rid_s: String = row.get(0)?;
                    let uid_s: String = row.get(1)?;
                    let mode_s: String = row.get(3)?;
                    let payload_s: String = row.get(8)?;
                    let verif_s: String = row.get(9)?;
                    Ok((
                        rid_s,
                        uid_s,
                        row.get::<_, String>(2)?,
                        mode_s,
                        row.get::<_, i64>(4)?,
                        row.get::<_, i64>(5)?,
                        row.get::<_, i64>(6)? != 0,
                        row.get::<_, i64>(7)?,
                        payload_s,
                        verif_s,
                    ))
                },
            )
            .optional()?;

        let Some((
            rid_s,
            uid_s,
            display_name,
            mode_s,
            official_score,
            official_time_ms,
            is_purist,
            created_at,
            payload_s,
            verif_s,
        )) = row_opt
        else {
            return Ok(None);
        };

        let Ok(mode) = serde_json::from_str::<GameMode>(&mode_s) else {
            return Ok(None);
        };
        let Ok(payload) = serde_json::from_str::<ReplayPayload>(&payload_s) else {
            return Ok(None);
        };
        let Ok(verification) = serde_json::from_str::<ReplayVerification>(&verif_s) else {
            return Ok(None);
        };

        Ok(Some(StoredReplay {
            entry: LeaderboardEntry {
                replay_id: Uuid::parse_str(&rid_s).unwrap_or(replay_id),
                user_id: Uuid::parse_str(&uid_s).unwrap_or_else(|_| Uuid::nil()),
                display_name,
                mode,
                official_score,
                official_time_ms: official_time_ms.max(0) as u64,
                is_purist,
                created_at: created_at.max(0) as u64,
            },
            payload,
            verification,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sqlite_persists_user_and_cloud_save_across_reopen() {
        let tmp = std::env::temp_dir().join(format!("mahjatro_test_{}.db", Uuid::new_v4()));
        let path_str = tmp.to_string_lossy().to_string();

        let uid = {
            let db = Database::open(&path_str).expect("open db");
            let u = db.upsert_user("github", "42", "Pierre").expect("upsert");
            db.put_cloud_save(u.id, "save_version=2\nclassic_wins=9\n", None)
                .expect("put save");
            u.id
        };

        {
            let db2 = Database::open(&path_str).expect("reopen db");
            let u2 = db2.get_user(uid).expect("get").expect("user persisted");
            assert_eq!(u2.display_name, "Pierre");
            let save = db2
                .get_cloud_save(uid)
                .expect("get save")
                .expect("save persisted");
            assert_eq!(save.revision, 1);
            assert!(save.meta_payload.contains("classic_wins=9"));
        }

        let _ = std::fs::remove_file(&tmp);
        let _ = std::fs::remove_file(format!("{path_str}-wal"));
        let _ = std::fs::remove_file(format!("{path_str}-shm"));
    }
}
