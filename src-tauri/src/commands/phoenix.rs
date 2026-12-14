use crate::{commands::projects::get_project, env, procs::{self, resolve, s, AppState}};
use std::net::TcpListener;
use tauri::{AppHandle, State};

fn port_free(port: u16) -> bool { TcpListener::bind(("127.0.0.1", port)).is_ok() }

#[tauri::command]
pub async fn start_phoenix(app: AppHandle, state: State<'_, AppState>, name: String) -> Result<String, String> {
    let (dir, port) = get_project(&name)?;
    let port = port as u16;
    if !port_free(port) {
        return Err(format!("Le port {port} est déjà occupé. Changez le port du projet ou libérez-le (voir Ports)."));
    }
    let mix = resolve(&env::script("mix"));
    let extra = vec![("PORT".to_string(), port.to_string())];
    procs::spawn(&app, &state, &format!("phx:{name}"), "phoenix", &format!("Phoenix ({name})"),
                 &mix, &s(&["phx.server"]), Some(dir.as_path()), &extra, Some(port)).await?;
    Ok(format!("http://localhost:{port}"))
}

#[tauri::command]
pub async fn stop_phoenix(app: AppHandle, state: State<'_, AppState>, name: String) -> Result<bool, String> {
    procs::stop(&app, &state, &format!("phx:{name}")).await
}
