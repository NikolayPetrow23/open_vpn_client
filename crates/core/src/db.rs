use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use crate::models::{ConfigFormat, SavedServer, ServerProfile};

use rusqlite::{params, Connection, Error as SqlError, types::Type};

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new(db_path: &Path) -> anyhow::Result<Self> {
        let conn = Connection::open(db_path)?;
        conn.execute("PRAGMA foreign_keys = ON;", [])?;
        let db = Self{conn};
        db.init_tables()?;
        Ok(db)
    }

    pub fn in_memory() -> anyhow::Result<Self> {
        let conn = Connection::open_in_memory()?;
        conn.execute("PRAGMA foreign_keys = ON;", [])?;
        let db = Self{conn};
        db.init_tables()?;
        Ok(db)
    }

    fn init_tables(&self) -> anyhow::Result<()> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS subscriptions (
                id          INTEGER PRIMARY KEY,
                url         TEXT NOT NULL UNIQUE,
                name        TEXT,
                description TEXT,
                auto_reload INTEGER,
                traffic     INTEGER,
                telegram    TEXT,
                info        TEXT,
                client_app  TEXT,
                hwid        TEXT,
                device      TEXT,
                expired_at  INTEGER,
                created_at  INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS servers (
                id              INTEGER PRIMARY KEY,
                subscription_id INTEGER REFERENCES subscriptions(id) ON DELETE CASCADE,
                name            TEXT NOT NULL,
                proxy_port      INTEGER,
                protocol        TEXT NOT NULL,
                transport       TEXT,
                security        TEXT,
                config_format   TEXT NOT NULL,
                raw_config      TEXT NOT NULL,
                created_at      INTEGER NOT NULL
            );",
        )?;
        Ok(())
    }

    pub fn insert_server(&self, profile: &ServerProfile, sub_id: Option<i64>) -> anyhow::Result<i64> {
        let date_time_now = SystemTime::now()
            .duration_since(UNIX_EPOCH)?
            .as_secs() as i64;
        self.conn.execute(
            "INSERT INTO servers
                subscription_id, name, proxy_port, protocol, transport,
                security, config_format, raw_config, created_at
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                sub_id, profile.server_name, profile.proxy_port,
                profile.protocol, profile.transport, profile.security,
                profile.config_format.as_str(), profile.raw_config, date_time_now
            ]
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn get_standalone_servers(&self) -> anyhow::Result<Vec<SavedServer>> {
        let mut stmt = self.conn.prepare(
            "SELECT (
                    id, created_at, name, proxy_port, config_format,
                    protocol, transport, security, raw_config
                )
                FROM servers
                WHERE subscription_id IS NULL
                ORDER BY id DESC"
        )?;
        let profile_iter = stmt.query_map([], |row| {
            let raw_format: String = row.get(4)?;
            let format = ConfigFormat::try_from(raw_format.as_str())
                .map_err(|e| SqlError::FromSqlConversionFailure(0, Type::Text, e.into()))?;
            Ok(SavedServer {
                id: row.get(0)?,
                created_at: row.get(1)?,
                profile: ServerProfile {
                    server_name: row.get(2)?,
                    proxy_port: row.get(3)?,
                    config_format: format,
                    protocol: row.get(5)?,
                    transport: row.get(6)?,
                    security: row.get(7)?,
                    raw_config: row.get(8)?,
                }
            })
        })?;
    }

    pub fn get_servers_by_sub() {

    }

    pub fn delete_server() {

    }
}