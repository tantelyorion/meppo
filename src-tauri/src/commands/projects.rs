//! Project Manager : fiche de configuration par projet, projets indépendants.
use crate::{commands::{postgres, runtime}, db, env, paths, procs::{self, resolve, AppState}};
use rusqlite::params;
use serde::Serialize;
use std::path::PathBuf;
use tauri::{AppHandle, State};

#[derive(Serialize)]
pub struct Project {
    pub name: String, pub kind: String, pub dir: String,
    pub elixir: Option<String>, pub otp: Option<String>, pub phoenix: Option<String>,
    pub db_name: Option<String>, pub port: i64, pub created_at: String, pub running: bool,
}

pub fn projects_dir() -> PathBuf {
    PathBuf::from(db::get_setting("projects_dir", &paths::default_projects_dir().to_string_lossy()))
}

fn valid_name(n: &str) -> bool {
    let mut c = n.chars();
    matches!(c.next(), Some(f) if f.is_ascii_lowercase())
        && n.len() <= 40 && c.all(|x| x.is_ascii_lowercase() || x.is_ascii_digit() || x == '_')
}

pub fn get_project(name: &str) -> Result<(PathBuf, i64), String> {
    db::open()?
        .query_row("SELECT dir, port FROM projects WHERE name=?1", [name], |r| Ok((PathBuf::from(r.get::<_, String>(0)?), r.get::<_, i64>(1)?)))
        .map_err(|_| format!("Projet introuvable : {name}"))
}

#[tauri::command]
pub async fn list_projects(state: State<'_, AppState>) -> Result<Vec<Project>, String> {
    let rows: Vec<Project> = {
        let conn = db::open()?;
        let mut st = conn.prepare("SELECT name,kind,dir,elixir,otp,phoenix,db_name,port,created_at FROM projects ORDER BY created_at DESC").map_err(|e| e.to_string())?;
        let it = st.query_map([], |r| Ok(Project {
            name: r.get(0)?, kind: r.get(1)?, dir: r.get(2)?, elixir: r.get(3)?, otp: r.get(4)?,
            phoenix: r.get(5)?, db_name: r.get(6)?, port: r.get(7)?, created_at: r.get(8)?, running: false,
        })).map_err(|e| e.to_string())?;
        let v: Vec<Project> = it.flatten().collect();
        v
    };
    let mut out = vec![];
    for mut p in rows {
        p.running = procs::is_running(&state, &format!("phx:{}", p.name)).await;
        out.push(p);
    }
    Ok(out)
}

/// kind : elixir | phoenix | liveview | api ; ecto : active PostgreSQL + Ecto.
#[tauri::command]
pub async fn create_project(app: AppHandle, name: String, kind: String, ecto: bool) -> Result<String, String> {
    if !valid_name(&name) { return Err("Nom invalide : minuscules, chiffres et _, en commençant par une lettre.".into()); }
    let base = projects_dir();
    std::fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    let dir = base.join(&name);
    if dir.exists() { return Err(format!("Le dossier {} existe déjà.", dir.display())); }
    let mix = resolve(&env::script("mix"));
    let offline = vec![("HEX_OFFLINE".to_string(), "1".to_string())];

    let args: Vec<String> = match kind.as_str() {
        "elixir" => vec!["new".into(), name.clone()],
        "phoenix" | "liveview" | "api" => {
            let mut a = vec!["phx.new".to_string(), name.clone(), "--no-install".into()];
            match kind.as_str() {
                "phoenix" => a.push("--no-live".into()),
                "api" => a.extend(["--no-html".into(), "--no-assets".into(), "--no-live".into()]),
                _ => {}
            }
            if !ecto { a.push("--no-ecto".into()); }
            a
        }
        _ => return Err("Type de projet inconnu.".into()),
    };
    let (code, out) = procs::run(&app, "mix", &mix, &args, Some(base.as_path()), &[("MIX_ENV".into(), "dev".into())]).await?;
    if code != 0 { return Err(out); }

    let default_port: i64 = db::get_setting("phoenix_default_port", "4000").parse().unwrap_or(4000);
    let is_phx = kind != "elixir";
    if is_phx {
        let (c, o) = procs::run(&app, "mix", &mix, &["deps.get".to_string()], Some(dir.as_path()), &offline).await?;
        if c != 0 { return Err(format!("Projet créé, mais mix deps.get a échoué (cache Hex hors ligne incomplet ?)\n{o}")); }
        if default_port != 4000 { patch_port(&dir, default_port)?; }
        if ecto { patch_ecto(&dir)?; }
    }

    let v = runtime::versions_inner().await;
    let g = |k: &str| v[k].as_str().map(String::from);
    db::open()?.execute(
        "INSERT INTO projects(name,kind,dir,elixir,otp,phoenix,db_name,port,created_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        params![name, kind, dir.to_string_lossy(), g("elixir"), g("otp"), if is_phx { g("phoenix") } else { None },
                if is_phx && ecto { Some(format!("{name}_dev")) } else { None }, default_port,
                chrono::Local::now().to_rfc3339()],
    ).map_err(|e| e.to_string())?;
    Ok(dir.to_string_lossy().to_string())
}

/// Importe un projet Mix existant dans MEPPO.
#[tauri::command]
pub async fn import_project(dir: String) -> Result<String, String> {
    let path = PathBuf::from(&dir);
    let mix_exs = std::fs::read_to_string(path.join("mix.exs")).map_err(|_| "mix.exs introuvable dans ce dossier.".to_string())?;
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    if !valid_name(&name) { return Err("Le nom du dossier doit être un nom d'application Elixir valide.".into()); }
    let kind = if mix_exs.contains(":phoenix") { "phoenix" } else { "elixir" };
    let v = runtime::versions_inner().await;
    db::open()?.execute(
        "INSERT OR IGNORE INTO projects(name,kind,dir,elixir,otp,port,created_at) VALUES(?1,?2,?3,?4,?5,4000,?6)",
        params![name, kind, dir, v["elixir"].as_str(), v["otp"].as_str(), chrono::Local::now().to_rfc3339()],
    ).map_err(|e| e.to_string())?;
    Ok(name)
}

/// Supprime l'entrée du projet. Les runtimes et bases PostgreSQL ne sont jamais touchés.
#[tauri::command]
pub async fn delete_project(app: AppHandle, state: State<'_, AppState>, name: String, confirm: String, delete_files: bool) -> Result<(), String> {
    if confirm != name { return Err("Saisissez le nom exact du projet pour confirmer.".into()); }
    let (dir, _) = get_project(&name)?;
    procs::stop(&app, &state, &format!("phx:{name}")).await?;
    db::open()?.execute("DELETE FROM projects WHERE name=?1", [&name]).map_err(|e| e.to_string())?;
    if delete_files {
        if !dir.starts_with(projects_dir()) { return Err("Dossier hors du répertoire des projets : fichiers conservés.".into()); }
        std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn rename_project(state: State<'_, AppState>, old: String, new: String) -> Result<(), String> {
    if !valid_name(&new) { return Err("Nouveau nom invalide.".into()); }
    if procs::is_running(&state, &format!("phx:{old}")).await { return Err("Arrêtez le projet avant de le renommer.".into()); }
    let (dir, _) = get_project(&old)?;
    let target = dir.with_file_name(&new);
    if target.exists() { return Err("Un dossier portant ce nom existe déjà.".into()); }
    std::fs::rename(&dir, &target).map_err(|e| e.to_string())?;
    db::open()?.execute("UPDATE projects SET name=?1, dir=?2 WHERE name=?3", params![new, target.to_string_lossy(), old]).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn set_project_port(name: String, port: i64) -> Result<(), String> {
    if !(1024..=65535).contains(&port) { return Err("Port invalide (1024–65535).".into()); }
    let (dir, _) = get_project(&name)?;
    patch_port(&dir, port)?;
    db::open()?.execute("UPDATE projects SET port=?1 WHERE name=?2", params![port, name]).map_err(|e| e.to_string())?;
    Ok(())
}

/// Remplace le port HTTP dans config/dev.exs (premier `port: N` après `http:`).
fn patch_port(dir: &std::path::Path, port: i64) -> Result<(), String> {
    let f = dir.join("config/dev.exs");
    let Ok(text) = std::fs::read_to_string(&f) else { return Ok(()) };
    let Some(h) = text.find("http: [") else { return Ok(()) };
    let Some(rel) = text[h..].find("port: ") else { return Ok(()) };
    let start = h + rel + 6;
    let end = start + text[start..].chars().take_while(|c| c.is_ascii_digit()).count();
    let mut out = text.clone();
    out.replace_range(start..end, &port.to_string());
    std::fs::write(f, out).map_err(|e| e.to_string())
}

/// Branche Ecto sur le PostgreSQL géré par MEPPO (dev et test).
fn patch_ecto(dir: &std::path::Path) -> Result<(), String> {
    let (user, pass, port) = postgres::connection_info()?;
    for file in ["config/dev.exs", "config/test.exs"] {
        let f = dir.join(file);
        let Ok(mut t) = std::fs::read_to_string(&f) else { continue };
        t = t.replace("username: \"postgres\"", &format!("username: \"{user}\""))
             .replace("password: \"postgres\"", &format!("password: \"{pass}\""))
             .replace("hostname: \"localhost\"", "hostname: \"127.0.0.1\"");
        if port != 5432 { t = t.replace("hostname: \"127.0.0.1\"", &format!("hostname: \"127.0.0.1\",\n  port: {port}")); }
        std::fs::write(f, t).map_err(|e| e.to_string())?;
    }
    Ok(())
}
