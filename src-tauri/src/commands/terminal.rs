//! Terminal intégré : PowerShell, CMD ou IEx avec l'environnement privé de MEPPO.
use crate::{commands::projects::projects_dir, env, procs::{self, resolve, s, AppState}};
use std::{path::PathBuf, sync::atomic::{AtomicU32, Ordering}};
use tauri::{AppHandle, State};

static COUNTER: AtomicU32 = AtomicU32::new(1);

#[tauri::command]
pub async fn open_terminal(app: AppHandle, state: State<'_, AppState>, shell: String, cwd: Option<String>) -> Result<String, String> {
    let dir = cwd.map(PathBuf::from).unwrap_or_else(projects_dir);
    let (program, args): (PathBuf, Vec<String>) = match shell.as_str() {
        "powershell" => (PathBuf::from("powershell.exe"), s(&["-NoLogo", "-NoProfile", "-Command", "-"])),
        "cmd" => (PathBuf::from("cmd.exe"), s(&["/Q", "/K"])),
        "iex" => (resolve(&env::script("iex")), vec![]),
        _ => return Err("Shell inconnu.".into()),
    };
    let id = format!("term:{}", COUNTER.fetch_add(1, Ordering::SeqCst));
    procs::spawn(&app, &state, &id, "terminal", &format!("Terminal {shell}"), &program, &args, Some(dir.as_path()), &[], None).await?;
    Ok(id)
}

#[tauri::command]
pub async fn terminal_write(state: State<'_, AppState>, id: String, text: String) -> Result<(), String> {
    procs::write_stdin(&state, &id, &format!("{text}\r\n")).await
}

#[tauri::command]
pub async fn terminal_close(app: AppHandle, state: State<'_, AppState>, id: String) -> Result<bool, String> {
    procs::stop(&app, &state, &id).await
}
