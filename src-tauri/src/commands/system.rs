use crate::{db, paths, procs::{self, AppState}};
use serde_json::{json, Value};
use sysinfo::System;
use tauri::State;

#[tauri::command]
pub async fn get_system_status(state: State<'_, AppState>) -> Result<Value, String> {
    let mut sys = System::new();
    sys.refresh_cpu_usage();
    tokio::time::sleep(std::time::Duration::from_millis(250)).await;
    sys.refresh_cpu_usage();
    sys.refresh_memory();
    let projects: i64 = db::open()?
        .query_row("SELECT COUNT(*) FROM projects", [], |r| r.get(0))
        .unwrap_or(0);
    let running = procs::running_ids(&state).await;
    let pg = crate::commands::postgres::status_inner().await;
    Ok(json!({
        "version": env!("CARGO_PKG_VERSION"),
        "cpu": sys.global_cpu_usage(),
        "mem_used": sys.used_memory(),
        "mem_total": sys.total_memory(),
        "projects": projects,
        "postgres": pg,
        "running": running.iter().map(|(id, pid, port, label)| json!({"id": id, "pid": pid, "port": port, "label": label})).collect::<Vec<_>>(),
        "paths": {
            "install": paths::install_dir(),
            "data": paths::data_dir(),
            "projects": db::get_setting("projects_dir", &paths::default_projects_dir().to_string_lossy()),
        }
    }))
}
