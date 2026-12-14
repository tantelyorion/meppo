//! pgweb : interface web légère pour explorer et interroger PostgreSQL.
//! Lancé uniquement sur 127.0.0.1, avec les identifiants transmis par variables d'environnement.
use crate::{commands::postgres, db, paths, procs::{self, AppState}, security};
use serde_json::{json, Value};
use tauri::{AppHandle, State};

const ID: &str = "pgweb";

fn port() -> u16 { db::get_setting("pgweb_port", "8081").parse().unwrap_or(8081) }

#[tauri::command]
pub async fn pgweb_status(state: State<'_, AppState>) -> Result<Value, String> {
    let running = procs::is_running(&state, ID).await;
    Ok(json!({
        "installed": paths::pgweb_exe().exists(),
        "running": running,
        "port": port(),
        "url": format!("http://127.0.0.1:{}", port()),
    }))
}

#[tauri::command]
pub async fn start_pgweb(app: AppHandle, state: State<'_, AppState>, database: Option<String>) -> Result<String, String> {
    let exe = paths::pgweb_exe();
    if !exe.exists() { return Err(format!("pgweb est introuvable : {}. Lancez scripts/fetch-components.ps1.", exe.display())); }
    let (user, pass, pg_port) = postgres::connection_info()?;
    security::register(&pass);
    let db_name = database.filter(|d| security::valid_ident(d)).unwrap_or_else(|| "postgres".into());
    let p = port();
    let args = vec![
        "--bind".into(), "127.0.0.1".into(), "--listen".into(), p.to_string(),
        "--ssl".into(), "disable".into(), "--skip-open".into(),
    ];
    let extra = vec![
        ("PGHOST".into(), "127.0.0.1".into()), ("PGPORT".into(), pg_port.to_string()),
        ("PGUSER".into(), user), ("PGPASSWORD".into(), pass), ("PGDATABASE".into(), db_name),
    ];
    procs::spawn(&app, &state, ID, "pgweb", "pgweb", &exe, &args, None, &extra, Some(p)).await?;
    Ok(format!("http://127.0.0.1:{p}"))
}

#[tauri::command]
pub async fn stop_pgweb(app: AppHandle, state: State<'_, AppState>) -> Result<bool, String> {
    procs::stop(&app, &state, ID).await
}
