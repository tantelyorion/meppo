//! PostgreSQL Manager : serveur fourni et administré exclusivement par MEPPO.
use crate::{db, env, paths, procs::{self, resolve, s}, security};
use serde_json::{json, Value};
use std::{net::{SocketAddr, TcpStream}, path::PathBuf, time::Duration};
use tauri::AppHandle;

const SERVICE: &str = "MEPPO-PostgreSQL";

pub fn pg_port() -> u16 { db::get_setting("pg_port", "5432").parse().unwrap_or(5432) }
fn data() -> PathBuf { paths::pg_data_dir() }
fn bin(name: &str) -> PathBuf { resolve(&env::exe(name)) }

fn port_open(port: u16) -> bool {
    let addr: SocketAddr = ([127, 0, 0, 1], port).into();
    TcpStream::connect_timeout(&addr, Duration::from_millis(400)).is_ok()
}

async fn service_registered() -> bool {
    if !cfg!(windows) { return false; }
    matches!(procs::capture(&PathBuf::from("sc"), &s(&["query", SERVICE]), None, &[]).await, Ok((0, _, _)))
}

pub async fn status_inner() -> Value {
    let port = pg_port();
    json!({
        "initialized": data().join("PG_VERSION").exists(),
        "running": port_open(port),
        "service": service_registered().await,
        "port": port,
        "host": "127.0.0.1",
    })
}

#[tauri::command]
pub async fn postgres_status() -> Result<Value, String> { Ok(status_inner().await) }

/// Initialise le cluster (initdb) avec un mot de passe généré, écoute locale uniquement.
#[tauri::command]
pub async fn postgres_init(app: AppHandle) -> Result<String, String> {
    if data().join("PG_VERSION").exists() { return Ok("Le cluster est déjà initialisé.".into()); }
    let secrets = security::ensure()?;
    let pwfile = paths::config_dir().join(".pgpass.tmp");
    std::fs::write(&pwfile, &secrets.pg_password).map_err(|e| e.to_string())?;
    let args = vec![
        "-D".into(), data().to_string_lossy().to_string(),
        "-U".into(), secrets.pg_superuser.clone(),
        format!("--pwfile={}", pwfile.display()),
        "-A".into(), "scram-sha-256".into(),
        "-E".into(), "UTF8".into(),
    ];
    let res = procs::run(&app, "postgresql", &bin("initdb"), &args, None, &[]).await;
    let _ = std::fs::remove_file(&pwfile);
    let (code, out) = res?;
    if code != 0 { return Err(out); }
    let conf = data().join("postgresql.conf");
    let mut text = std::fs::read_to_string(&conf).unwrap_or_default();
    text.push_str(&format!(
        "\n# --- MEPPO ---\nlisten_addresses = '127.0.0.1'\nport = {}\nlog_destination = 'stderr'\n", pg_port()
    ));
    std::fs::write(conf, text).map_err(|e| e.to_string())?;
    Ok(out)
}

/// Enregistre PostgreSQL comme service Windows (nécessite les droits administrateur).
#[tauri::command]
pub async fn postgres_register_service(app: AppHandle) -> Result<String, String> {
    if service_registered().await { return Ok("Service déjà enregistré.".into()); }
    let mut args = vec![
        "register".into(), "-N".into(), SERVICE.into(),
        "-D".into(), data().to_string_lossy().to_string(), "-S".into(), "auto".into(),
    ];
    let secrets = security::load();
    if let Some(acct) = &secrets.pg_service_account {
        args.extend(["-U".into(), acct.clone()]);
    }
    let (code, out) = procs::run(&app, "postgresql", &bin("pg_ctl"), &args, None, &[]).await?;
    if code == 0 { Ok(out) } else { Err(format!("{out}\nAstuce : relancez MEPPO en administrateur pour enregistrer le service.")) }
}

#[tauri::command]
pub async fn start_postgresql(app: AppHandle) -> Result<String, String> {
    if port_open(pg_port()) { return Ok("PostgreSQL est déjà démarré.".into()); }
    if !data().join("PG_VERSION").exists() { postgres_init(app.clone()).await?; }
    let (code, out) = if service_registered().await {
        procs::run(&app, "postgresql", &PathBuf::from("sc"), &s(&["start", SERVICE]), None, &[]).await?
    } else {
        let log = paths::logs_dir().join("postgresql-server.log");
        let args = vec![
            "start".into(), "-w".into(), "-D".into(), data().to_string_lossy().to_string(),
            "-l".into(), log.to_string_lossy().to_string(),
        ];
        procs::run(&app, "postgresql", &bin("pg_ctl"), &args, None, &[]).await?
    };
    if code != 0 { return Err(out); }
    for _ in 0..20 {
        if port_open(pg_port()) { return Ok("PostgreSQL démarré.".into()); }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    Err("PostgreSQL n'a pas répondu à temps. Consultez les journaux.".into())
}

#[tauri::command]
pub async fn stop_postgresql(app: AppHandle) -> Result<String, String> {
    if !port_open(pg_port()) { return Ok("PostgreSQL est déjà arrêté.".into()); }
    let (code, out) = if service_registered().await {
        procs::run(&app, "postgresql", &PathBuf::from("sc"), &s(&["stop", SERVICE]), None, &[]).await?
    } else {
        let args = s(&["stop", "-m", "fast", "-w", "-D", &data().to_string_lossy()]);
        procs::run(&app, "postgresql", &bin("pg_ctl"), &args, None, &[]).await?
    };
    if code == 0 { Ok("PostgreSQL arrêté proprement.".into()) } else { Err(out) }
}

#[tauri::command]
pub async fn restart_postgresql(app: AppHandle) -> Result<String, String> {
    stop_postgresql(app.clone()).await?;
    for _ in 0..20 {
        if !port_open(pg_port()) { break; }
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
    start_postgresql(app).await
}

// ---------- Requêtes d'administration ----------

fn pg_env() -> Result<(Vec<(String, String)>, String), String> {
    let sec = security::load();
    if sec.pg_password.is_empty() { return Err("PostgreSQL n'est pas initialisé.".into()); }
    Ok((vec![("PGPASSWORD".into(), sec.pg_password)], sec.pg_superuser))
}

fn conn_args(user: &str, db: &str) -> Vec<String> {
    vec!["-h".into(), "127.0.0.1".into(), "-p".into(), pg_port().to_string(), "-U".into(), user.into(), "-d".into(), db.into()]
}

async fn psql(db: &str, sql: &str) -> Result<String, String> {
    let (envv, user) = pg_env()?;
    let mut args = conn_args(&user, db);
    args.extend(["-X".into(), "-At".into(), "-F".into(), "|".into(), "-v".into(), "ON_ERROR_STOP=1".into(), "-c".into(), sql.into()]);
    let (code, out, err) = procs::capture(&bin("psql"), &args, None, &envv).await?;
    if code == 0 { Ok(out) } else { Err(security::redact(err.trim())) }
}

fn rows(out: &str) -> Vec<Vec<String>> {
    out.lines().filter(|l| !l.is_empty()).map(|l| l.split('|').map(String::from).collect()).collect()
}

fn lit(v: &str) -> String { v.replace('\'', "''") }

#[tauri::command]
pub async fn pg_list_databases() -> Result<Value, String> {
    let out = psql("postgres", "SELECT d.datname, r.rolname, pg_database_size(d.datname) FROM pg_database d JOIN pg_roles r ON r.oid=d.datdba WHERE NOT d.datistemplate ORDER BY 1").await?;
    Ok(json!(rows(&out).into_iter().map(|r| json!({"name": r[0], "owner": r[1], "size": r[2].parse::<i64>().unwrap_or(0)})).collect::<Vec<_>>()))
}

#[tauri::command]
pub async fn pg_create_database(name: String, owner: Option<String>) -> Result<(), String> {
    if !security::valid_ident(&name) { return Err("Nom invalide : minuscules, chiffres et _ uniquement.".into()); }
    let mut sql = format!("CREATE DATABASE \"{name}\" ENCODING 'UTF8'");
    if let Some(o) = owner.filter(|o| !o.is_empty()) {
        if !security::valid_ident(&o) { return Err("Nom de rôle invalide.".into()); }
        sql.push_str(&format!(" OWNER \"{o}\""));
    }
    psql("postgres", &sql).await.map(|_| ())
}

/// Suppression sécurisée : confirmation explicite + sauvegarde automatique préalable.
#[tauri::command]
pub async fn pg_drop_database(app: AppHandle, name: String, confirm: String) -> Result<String, String> {
    if !security::valid_ident(&name) { return Err("Nom invalide.".into()); }
    if confirm != name { return Err("Saisissez le nom exact de la base pour confirmer.".into()); }
    if matches!(name.as_str(), "postgres" | "template0" | "template1") { return Err("Base système protégée.".into()); }
    let backup = pg_backup(app, name.clone()).await?;
    psql("postgres", &format!("DROP DATABASE \"{name}\"")).await?;
    Ok(format!("Base supprimée. Sauvegarde conservée : {backup}"))
}

#[tauri::command]
pub async fn pg_list_roles() -> Result<Value, String> {
    let out = psql("postgres", "SELECT rolname, rolsuper, rolcreatedb, rolcanlogin FROM pg_roles WHERE rolname !~ '^pg_' ORDER BY 1").await?;
    Ok(json!(rows(&out).into_iter().map(|r| json!({"name": r[0], "superuser": r[1]=="t", "createdb": r[2]=="t", "login": r[3]=="t"})).collect::<Vec<_>>()))
}

#[tauri::command]
pub async fn pg_create_role(name: String, password: String, createdb: bool) -> Result<(), String> {
    if !security::valid_ident(&name) { return Err("Nom de rôle invalide.".into()); }
    if password.len() < 8 { return Err("Mot de passe trop court (8 caractères minimum).".into()); }
    security::register(&password);
    let opt = if createdb { "CREATEDB" } else { "NOCREATEDB" };
    psql("postgres", &format!("CREATE ROLE \"{name}\" LOGIN {opt} PASSWORD '{}'", lit(&password))).await.map(|_| ())
}

#[tauri::command]
pub async fn pg_set_permissions(database: String, role: String, grant: bool) -> Result<(), String> {
    if !security::valid_ident(&database) || !security::valid_ident(&role) { return Err("Identifiant invalide.".into()); }
    let sql = if grant { format!("GRANT ALL PRIVILEGES ON DATABASE \"{database}\" TO \"{role}\"") }
              else { format!("REVOKE ALL PRIVILEGES ON DATABASE \"{database}\" FROM \"{role}\"") };
    psql("postgres", &sql).await.map(|_| ())
}

#[tauri::command]
pub async fn pg_connections() -> Result<Value, String> {
    let out = psql("postgres", "SELECT pid, COALESCE(datname,''), COALESCE(usename,''), COALESCE(application_name,''), COALESCE(state,'') FROM pg_stat_activity WHERE pid <> pg_backend_pid() AND backend_type='client backend' ORDER BY 1").await?;
    Ok(json!(rows(&out).into_iter().map(|r| json!({"pid": r[0], "database": r[1], "user": r[2], "app": r[3], "state": r[4]})).collect::<Vec<_>>()))
}

#[tauri::command]
pub async fn pg_backup(app: AppHandle, database: String) -> Result<String, String> {
    if !security::valid_ident(&database) { return Err("Nom invalide.".into()); }
    let (envv, user) = pg_env()?;
    let file = paths::backups_dir().join(format!("{database}-{}.dump", chrono::Local::now().format("%Y%m%d-%H%M%S")));
    let mut args = conn_args(&user, &database);
    args.extend(["-Fc".into(), "-f".into(), file.to_string_lossy().to_string()]);
    let (code, out) = procs::run(&app, "postgresql", &bin("pg_dump"), &args, None, &envv).await?;
    if code == 0 { Ok(file.to_string_lossy().to_string()) } else { Err(out) }
}

#[tauri::command]
pub async fn pg_restore_backup(app: AppHandle, database: String, file: String) -> Result<String, String> {
    if !security::valid_ident(&database) { return Err("Nom invalide.".into()); }
    let path = PathBuf::from(&file);
    if !path.starts_with(paths::backups_dir()) || !path.exists() { return Err("Sauvegarde introuvable dans le dossier de sauvegardes MEPPO.".into()); }
    let (envv, user) = pg_env()?;
    let mut args = conn_args(&user, &database);
    args.extend(["--clean".into(), "--if-exists".into(), file]);
    let (code, out) = procs::run(&app, "postgresql", &bin("pg_restore"), &args, None, &envv).await?;
    if code == 0 { Ok("Restauration terminée.".into()) } else { Err(out) }
}

#[tauri::command]
pub async fn pg_list_backups() -> Result<Value, String> {
    let mut v: Vec<Value> = std::fs::read_dir(paths::backups_dir()).map_err(|e| e.to_string())?
        .flatten()
        .filter(|e| e.path().extension().map(|x| x == "dump").unwrap_or(false))
        .map(|e| json!({"file": e.path(), "name": e.file_name().to_string_lossy(), "size": e.metadata().map(|m| m.len()).unwrap_or(0)}))
        .collect();
    v.sort_by(|a, b| b["name"].as_str().cmp(&a["name"].as_str()));
    Ok(json!(v))
}

/// Informations de connexion pour les projets Phoenix (utilisées par la configuration Ecto).
pub fn connection_info() -> Result<(String, String, u16), String> {
    let sec = security::load();
    if sec.pg_password.is_empty() { return Err("PostgreSQL n'est pas initialisé.".into()); }
    Ok((sec.pg_superuser, sec.pg_password, pg_port()))
}
