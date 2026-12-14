//! Journaux, ports, paramètres et ouverture de dossiers.
use crate::{db, paths, procs::{self, AppState}};
use serde_json::{json, Value};
use std::{collections::HashMap, net::TcpListener, path::PathBuf};
use tauri::State;

pub const CATEGORIES: &[&str] = &["meppo", "erlang", "elixir", "postgresql", "pgweb", "phoenix", "mix", "install", "update", "terminal"];

#[tauri::command]
pub async fn get_process_logs(state: State<'_, AppState>, category: String, limit: Option<usize>) -> Result<Value, String> {
    Ok(json!(state.logs.get(&category, limit.unwrap_or(500))))
}

#[tauri::command]
pub async fn list_log_categories() -> Result<Vec<&'static str>, String> { Ok(CATEGORIES.to_vec()) }

/// Renvoie la fin du fichier journal (2 Mo max) pour l'exportation.
#[tauri::command]
pub async fn read_log_file(category: String) -> Result<String, String> {
    if !CATEGORIES.contains(&category.as_str()) { return Err("Catégorie inconnue.".into()); }
    let bytes = std::fs::read(paths::logs_dir().join(format!("{category}.log"))).unwrap_or_default();
    let start = bytes.len().saturating_sub(2 * 1024 * 1024);
    Ok(String::from_utf8_lossy(&bytes[start..]).to_string())
}

fn label_for(port: u16) -> Option<&'static str> {
    match port {
        4000 => Some("Phoenix"), 5432 => Some("PostgreSQL"), 4369 => Some("EPMD"),
        8081 => Some("pgweb"), 9000..=9100 => Some("Personnalisé"), _ => None,
    }
}

#[tauri::command]
pub async fn get_port_status(state: State<'_, AppState>) -> Result<Value, String> {
    if !cfg!(windows) { return Ok(json!([])); }
    let (_, out, _) = procs::capture(&PathBuf::from("netstat"), &procs::s(&["-ano", "-p", "TCP"]), None, &[]).await?;
    let managed: HashMap<u32, String> = procs::running_ids(&state).await.into_iter().map(|(_, pid, _, label)| (pid, label)).collect();
    let mut sys = sysinfo::System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let mut seen = std::collections::HashSet::new();
    let mut rows = vec![];
    for l in out.lines().filter(|l| l.contains("LISTENING")) {
        let cols: Vec<&str> = l.split_whitespace().collect();
        if cols.len() < 5 { continue; }
        let Some(port) = cols[1].rsplit(':').next().and_then(|p| p.parse::<u16>().ok()) else { continue };
        let pid: u32 = cols[4].parse().unwrap_or(0);
        if !seen.insert((port, pid)) { continue; }
        let name = sys.process(sysinfo::Pid::from_u32(pid)).map(|p| p.name().to_string_lossy().to_string()).unwrap_or_else(|| "?".into());
        rows.push(json!({
            "port": port, "pid": pid, "process": name,
            "service": label_for(port), "managed": managed.contains_key(&pid),
            "watched": label_for(port).is_some(),
        }));
    }
    rows.sort_by_key(|r| r["port"].as_u64());
    Ok(json!(rows))
}

#[tauri::command]
pub async fn check_port_free(port: u16) -> Result<bool, String> {
    Ok(TcpListener::bind(("127.0.0.1", port)).is_ok())
}

const SETTING_KEYS: &[&str] = &["projects_dir", "phoenix_default_port", "pg_port", "pgweb_port", "hex_offline"];

#[tauri::command]
pub async fn get_settings() -> Result<Value, String> {
    Ok(json!({
        "projects_dir": db::get_setting("projects_dir", &paths::default_projects_dir().to_string_lossy()),
        "phoenix_default_port": db::get_setting("phoenix_default_port", "4000"),
        "pg_port": db::get_setting("pg_port", "5432"),
        "pgweb_port": db::get_setting("pgweb_port", "8081"),
        "hex_offline": db::get_setting("hex_offline", "1"),
    }))
}

#[tauri::command]
pub async fn set_setting(key: String, value: String) -> Result<(), String> {
    if !SETTING_KEYS.contains(&key.as_str()) { return Err("Paramètre inconnu.".into()); }
    if key.ends_with("_port") && !value.parse::<u16>().map(|p| p >= 1024).unwrap_or(false) { return Err("Port invalide (1024–65535).".into()); }
    db::set_setting(&key, &value)
}

/// Ouvre un dossier existant ou une URL locale (jamais d'exécution arbitraire).
#[tauri::command]
pub async fn open_path(target: String) -> Result<(), String> {
    let local_url = target.starts_with("http://127.0.0.1:") || target.starts_with("http://localhost:");
    let is_dir = PathBuf::from(&target).is_dir();
    if !local_url && !is_dir { return Err("Cible refusée : seuls les dossiers et les URL locales sont ouverts.".into()); }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut c = if local_url { let mut c = std::process::Command::new("cmd"); c.args(["/C", "start", "", &target]); c }
                    else { let mut c = std::process::Command::new("explorer"); c.arg(&target); c };
        c.creation_flags(0x0800_0000);
        c.spawn().map_err(|e| e.to_string())?;
    }
    #[cfg(not(windows))]
    { std::process::Command::new("xdg-open").arg(&target).spawn().map_err(|e| e.to_string())?; }
    Ok(())
}
