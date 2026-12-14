//! Base de configuration SQLite de MEPPO.
use crate::paths;
use rusqlite::Connection;

pub fn open() -> Result<Connection, String> {
    let path = paths::config_dir().join("meppo.sqlite");
    let conn = Connection::open(path).map_err(|e| e.to_string())?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS projects (
            name TEXT PRIMARY KEY, kind TEXT NOT NULL, dir TEXT NOT NULL,
            elixir TEXT, otp TEXT, phoenix TEXT, db_name TEXT,
            port INTEGER NOT NULL DEFAULT 4000, created_at TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS mix_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT, project TEXT, command TEXT NOT NULL,
            exit_code INTEGER, ran_at TEXT NOT NULL);",
    )
    .map_err(|e| e.to_string())?;
    Ok(conn)
}

pub fn get_setting(key: &str, default: &str) -> String {
    open()
        .ok()
        .and_then(|c| c.query_row("SELECT value FROM settings WHERE key=?1", [key], |r| r.get::<_, String>(0)).ok())
        .unwrap_or_else(|| default.to_string())
}

pub fn set_setting(key: &str, value: &str) -> Result<(), String> {
    open()?
        .execute("INSERT INTO settings(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value", [key, value])
        .map_err(|e| e.to_string())?;
    Ok(())
}
