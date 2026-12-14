#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod db;
mod env;
mod logs;
mod paths;
mod procs;
mod security;

use commands::{misc, mix, pgweb, phoenix, postgres, projects, runtime, system, terminal};
use tauri::{Manager, RunEvent};

fn main() {
    paths::ensure_dirs().expect("Impossible de créer les dossiers de données MEPPO");
    let _ = security::load();
    env::seed_hex_cache();

    let app = tauri::Builder::default()
        .manage(procs::AppState::default())
        .setup(|app| {
            let st = app.state::<procs::AppState>();
            st.logs.push(app.handle(), "meppo", &format!("MEPPO {} démarré", env!("CARGO_PKG_VERSION")));
            // Premier lancement : installe Hex et Phoenix depuis les archives embarquées.
            let marker = paths::local_dir().join(".bootstrapped");
            if !marker.exists() {
                let handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    let hex = runtime::install_runtime(handle.clone(), "hex".into()).await;
                    let phx = runtime::install_runtime(handle.clone(), "phoenix".into()).await;
                    if hex.is_ok() && phx.is_ok() { let _ = std::fs::write(paths::local_dir().join(".bootstrapped"), "1"); }
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            system::get_system_status,
            runtime::get_runtime_versions, runtime::install_runtime, runtime::check_compatibility, runtime::check_updates,
            postgres::postgres_status, postgres::postgres_init, postgres::postgres_register_service,
            postgres::start_postgresql, postgres::stop_postgresql, postgres::restart_postgresql,
            postgres::pg_list_databases, postgres::pg_create_database, postgres::pg_drop_database,
            postgres::pg_list_roles, postgres::pg_create_role, postgres::pg_set_permissions,
            postgres::pg_connections, postgres::pg_backup, postgres::pg_restore_backup, postgres::pg_list_backups,
            pgweb::pgweb_status, pgweb::start_pgweb, pgweb::stop_pgweb,
            projects::list_projects, projects::create_project, projects::import_project,
            projects::delete_project, projects::rename_project, projects::set_project_port,
            phoenix::start_phoenix, phoenix::stop_phoenix,
            mix::run_mix_command, mix::get_mix_history,
            terminal::open_terminal, terminal::terminal_write, terminal::terminal_close,
            misc::get_process_logs, misc::list_log_categories, misc::read_log_file,
            misc::get_port_status, misc::check_port_free,
            misc::get_settings, misc::set_setting, misc::open_path,
        ])
        .build(tauri::generate_context!())
        .expect("Erreur au démarrage de MEPPO");

    app.run(|handle, event| {
        // Arrêt propre : on ne termine que les processus lancés par MEPPO.
        if let RunEvent::Exit = event {
            let st = handle.state::<procs::AppState>();
            tauri::async_runtime::block_on(async {
                let ids: Vec<String> = st.procs.map.lock().await.keys().cloned().collect();
                for id in ids { let _ = procs::stop(handle, &st, &id).await; }
            });
        }
    });
}
