use crate::models::{ConfigFormat, SavedServer, SavedSubscription, ServerProfile, SubscriptionGroup, SubscriptionProfile};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{self, Connection, Error as SqlError, params, types::Type};

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn new(db_path: &Path) -> anyhow::Result<Self> {
        let conn = Connection::open(db_path)?;
        conn.execute("PRAGMA foreign_keys = ON;", [])?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.init_tables()?;
        Ok(db)
    }

    pub fn in_memory() -> anyhow::Result<Self> {
        let conn = Connection::open_in_memory()?;
        conn.execute("PRAGMA foreign_keys = ON;", [])?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.init_tables()?;
        Ok(db)
    }

    fn init_tables(&self) -> anyhow::Result<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute_batch(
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

    pub fn insert_server(
        &self,
        profile: &ServerProfile,
        sub_id: Option<i64>,
    ) -> anyhow::Result<i64> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let date_time_now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() as i64;
        conn.execute(
            "INSERT INTO servers (
                subscription_id, name, proxy_port, protocol, transport,
                security, config_format, raw_config, created_at
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                sub_id,
                profile.name,
                profile.proxy_port,
                profile.protocol,
                profile.transport,
                profile.security,
                profile.config_format.as_str(),
                profile.raw_config,
                date_time_now
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn insert_subscription(
        &self,
        sub: &SubscriptionProfile,
        servers: &[ServerProfile],
    ) -> anyhow::Result<i64> {
        let date_time_now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() as i64;
        let mut conn = self.conn.lock().expect("db mutex poisoned");
        let tx = conn.transaction()?;
        tx.execute(
            "INSERT INTO subscriptions (
                url, name, description, auto_reload, traffic, telegram, info,
                client_app, hwid, device, expired_at, created_at
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                sub.url,
                sub.name,
                sub.description,
                sub.auto_reload,
                sub.traffic,
                sub.telegram,
                sub.info,
                sub.client_app,
                sub.hwid,
                sub.device,
                sub.expired_at,
                date_time_now
            ],
        )?;
        let sub_id = tx.last_insert_rowid();
        {
            let mut stmt = tx.prepare(
                "INSERT INTO servers (
                    subscription_id, name, proxy_port, protocol, transport,
                    security, config_format, raw_config, created_at
                )
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            )?;
            for server in servers {
                stmt.execute(params![
                    sub_id,
                    server.name,
                    server.proxy_port,
                    server.protocol,
                    server.transport,
                    server.security,
                    server.config_format.as_str(),
                    server.raw_config,
                    date_time_now
                ])?;
            }
        }
        tx.commit()?;
        Ok(sub_id)
    }

    pub fn get_standalone_servers(&self) -> anyhow::Result<Vec<SavedServer>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT *
            FROM servers
            WHERE subscription_id IS NULL
            ORDER BY id DESC",
        )?;
        let profile_iter = stmt
            .query_map([], Self::server_to_saved_server)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(profile_iter)
    }

    pub fn get_servers_by_sub(&self, sub_id: i64) -> anyhow::Result<Vec<SavedServer>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT *
            FROM servers
            WHERE subscription_id = ?1
            ORDER BY id DESC",
        )?;
        let profile_iter = stmt
            .query_map([sub_id], Self::server_to_saved_server)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(profile_iter)
    }

    pub fn get_subscriptions_with_servers(&self) -> anyhow::Result<Vec<SubscriptionGroup>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn.prepare(
            "
            SELECT
                *
            FROM subscriptions",
        )?;
        let profile_subs_iter = stmt
            .query_map([], Self::subscription_to_saved_subscription)?
            .collect::<Result<Vec<_>, _>>()?;
        let mut stmt = conn.prepare(
            "
            SELECT
                *
            FROM servers
            WHERE subscription_id IS NOT NULL",
        )?;
        let mut servers_map: HashMap<i64, Vec<SavedServer>> =
            stmt.query_map([], Self::server_to_saved_server)?.try_fold(
                HashMap::<i64, Vec<SavedServer>>::new(),
                |mut acc, row_res| -> rusqlite::Result<_> {
                    let server = row_res?;
                    if let Some(sub_id) = server.sub_id {
                        acc.entry(sub_id).or_default().push(server);
                    }
                    Ok(acc)
                },
            )?;
        let subs_group: Vec<SubscriptionGroup> = profile_subs_iter.into_iter()
            .map(|sub| {
                let server_vec = servers_map.remove(&sub.id).unwrap_or_default();
                SubscriptionGroup {
                    subscription: sub,
                    servers: server_vec,
                }
            })
            .collect::<Vec<_>>();

        Ok(subs_group)
    }

    pub fn get_server_row_config(&self, id: i64) -> anyhow::Result<String> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT
                    id, subscription_id, created_at, name, proxy_port, config_format,
                    protocol, transport, security, raw_config
                FROM servers
                WHERE id = ?1",
        )?;
        let server = stmt.query_row([id], Self::server_to_saved_server)?;
        Ok(server.profile.raw_config)
    }

    pub fn delete_server(&self, id: i64) -> anyhow::Result<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute(
            "DELETE
                FROM servers
                WHERE id = ?1
            ",
            [id],
        )?;
        Ok(())
    }

    pub fn delete_subscription(&self, id: i64) -> anyhow::Result<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute(
            "DELETE
                FROM subscriptions
                WHERE id = ?1
            ",
            [id],
        )?;
        Ok(())
    }

    fn server_to_saved_server(row: &rusqlite::Row) -> rusqlite::Result<SavedServer> {
        let raw_format: String = row.get("config_format")?;
        let format = ConfigFormat::try_from(raw_format.as_str())
            .map_err(|e| SqlError::FromSqlConversionFailure(0, Type::Text, e.into()))?;
        Ok(SavedServer {
            id: row.get("id")?,
            sub_id: row.get("subscription_id")?,
            created_at: row.get("created_at")?,
            profile: ServerProfile {
                name: row.get("name")?,
                proxy_port: row.get("proxy_port")?,
                config_format: format,
                protocol: row.get("protocol")?,
                transport: row.get("transport")?,
                security: row.get("security")?,
                raw_config: row.get("raw_config")?,
            },
        })
    }

    fn subscription_to_saved_subscription(
        row: &rusqlite::Row,
    ) -> rusqlite::Result<SavedSubscription> {
        Ok(SavedSubscription {
            id: row.get("id")?,
            created_at: row.get("created_at")?,
            profile: SubscriptionProfile {
                url: row.get("url")?,
                name: row.get("name")?,
                description: row.get("description")?,
                auto_reload: row.get("auto_reload")?,
                traffic: row.get("traffic")?,
                telegram: row.get("telegram")?,
                info: row.get("info")?,
                client_app: row.get("client_app")?,
                hwid: row.get("hwid")?,
                device: row.get("device")?,
                expired_at: row.get("expired_at")?,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server_profile() -> ServerProfile {
        ServerProfile {
            proxy_port: 10808,
            name: "test_name".to_string(),
            config_format: ConfigFormat::Json,
            protocol: "test_procol".to_string(),
            transport: "test_transport".to_string(),
            security: "test_security".to_string(),
            raw_config: "test_raw_config".to_string(),
        }
    }

    fn subscription_profile() -> SubscriptionProfile {
        SubscriptionProfile {
            url: "test_url".to_string(),
            name: "test_name".to_string(),
            description: "test_description".to_string(),
            auto_reload: 1,
            traffic: 1,
            telegram: "test_telegram".to_string(),
            info: "test_info".to_string(),
            client_app: "test_client_app".to_string(),
            hwid: "test_hwid".to_string(),
            device: "test_device".to_string(),
            expired_at: 1,
        }
    }
    #[test]
    fn test_db_flow() -> anyhow::Result<()> {
       let db = Database::in_memory()?;
       let server_profile = server_profile();
       let sub_profile = subscription_profile();
       db.insert_server(&server_profile, None)?;
       db.insert_subscription(&sub_profile, &[server_profile.clone(), server_profile.clone()])?;
       Ok(())
    }
}