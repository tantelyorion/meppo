use crate::{commands::projects::{get_project, projects_dir}, db, env, procs::{self, resolve}};
use serde_json::{json, Value};
use tauri::AppHandle;

/// Exécute `mix <args>` dans le répertoire du projet (sans shell : pas d'injection de commande).
#[tauri::command]
pub async fn run_mix_command(app: AppHandle, project: Option<String>, args: Vec<String>) -> Result<Value, String> {
    if args.is_empty() { return Err("Commande Mix vide.".into()); }
    let cwd = match &project {
        Some(p) => get_project(p)?.0,
        None => projects_dir(),
    };
    if !cwd.exists() { return Err(format!("Dossier introuvable : {}", cwd.display())); }
    let offline = db::get_setting("hex_offline", "1") == "1";
    let extra = if offline { vec![("HEX_OFFLINE".to_string(), "1".to_string())] } else { vec![] };
    let (code, output) = procs::run(&app, "mix", &resolve(&env::script("mix")), &args, Some(cwd.as_path()), &extra).await?;
    let _ = db::open()?.execute(
        "INSERT INTO mix_history(project,command,exit_code,ran_at) VALUES(?1,?2,?3,?4)",
        rusqlite::params![project, args.join(" "), code, chrono::Local::now().to_rfc3339()],
    );
    Ok(json!({ "code": code, "output": output }))
}

#[tauri::command]
pub async fn get_mix_history(limit: Option<i64>) -> Result<Value, String> {
    let conn = db::open()?;
    let mut st = conn.prepare("SELECT project,command,exit_code,ran_at FROM mix_history ORDER BY id DESC LIMIT ?1").map_err(|e| e.to_string())?;
    let rows = st.query_map([limit.unwrap_or(50)], |r| Ok(json!({
        "project": r.get::<_, Option<String>>(0)?, "command": r.get::<_, String>(1)?,
        "code": r.get::<_, Option<i64>>(2)?, "at": r.get::<_, String>(3)?,
    }))).map_err(|e| e.to_string())?;
    Ok(json!(rows.flatten().collect::<Vec<_>>()))
}
