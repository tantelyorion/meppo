//! Process Manager : démarrage, arrêt, surveillance et journalisation.
//! MEPPO ne termine jamais un processus qu'il n'a pas lancé lui-même.
use crate::{env, logs::LogStore, paths, security};
use std::{collections::HashMap, path::{Path, PathBuf}, process::Stdio, time::Duration};
use tauri::{AppHandle, Manager};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    process::{Child, ChildStdin, Command},
    sync::{mpsc, Mutex},
};

pub struct Managed {
    pub pid: u32,
    pub child: Child,
    pub stdin: Option<ChildStdin>,
    pub category: String,
    pub label: String,
    pub port: Option<u16>,
}

#[derive(Default)]
pub struct Procs { pub map: Mutex<HashMap<String, Managed>> }

#[derive(Default)]
pub struct AppState { pub procs: Procs, pub logs: LogStore }

pub fn s(v: &[&str]) -> Vec<String> { v.iter().map(|x| x.to_string()).collect() }

/// Cherche un exécutable dans les dossiers privés de MEPPO avant le PATH.
pub fn resolve(name: &str) -> PathBuf {
    for dir in [paths::elixir_bin(), paths::erlang_bin(), paths::pg_bin()] {
        let p = dir.join(name);
        if p.exists() { return p; }
    }
    PathBuf::from(name)
}

fn base_command(program: &Path, args: &[String], cwd: Option<&Path>, extra: &[(String, String)]) -> Command {
    let mut c = Command::new(program);
    c.args(args);
    if let Some(d) = cwd { c.current_dir(d); }
    c.env_clear().envs(env::private_env());
    for (k, v) in extra { c.env(k, v); }
    c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    c
}

fn pump<R>(app: AppHandle, category: String, reader: R, tx: Option<mpsc::UnboundedSender<String>>)
where
    R: tokio::io::AsyncRead + Unpin + Send + 'static,
{
    tokio::spawn(async move {
        let mut lines = BufReader::new(reader).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            let clean = security::redact(&line);
            app.state::<AppState>().logs.push(&app, &category, &clean);
            if let Some(t) = &tx { let _ = t.send(clean); }
        }
    });
}

/// Lance un processus de longue durée (Phoenix, pgweb, terminal...).
#[allow(clippy::too_many_arguments)]
pub async fn spawn(
    app: &AppHandle, st: &AppState, id: &str, category: &str, label: &str,
    program: &Path, args: &[String], cwd: Option<&Path>, extra: &[(String, String)], port: Option<u16>,
) -> Result<u32, String> {
    if is_running(st, id).await { return Err(format!("{label} est déjà en cours d'exécution.")); }
    let mut child = base_command(program, args, cwd, extra)
        .spawn()
        .map_err(|e| format!("Impossible de lancer {} : {e}", program.display()))?;
    let pid = child.id().unwrap_or(0);
    if let Some(o) = child.stdout.take() { pump(app.clone(), category.into(), o, None); }
    if let Some(e) = child.stderr.take() { pump(app.clone(), category.into(), e, None); }
    let stdin = child.stdin.take();
    st.procs.map.lock().await.insert(id.into(), Managed {
        pid, child, stdin, category: category.into(), label: label.into(), port,
    });
    st.logs.push(app, category, &format!("{label} démarré (PID {pid})"));
    Ok(pid)
}

pub async fn is_running(st: &AppState, id: &str) -> bool {
    let mut m = st.procs.map.lock().await;
    let alive = m.get_mut(id).map(|p| matches!(p.child.try_wait(), Ok(None)));
    match alive {
        Some(true) => true,
        Some(false) => { m.remove(id); false }
        None => false,
    }
}

pub async fn pid_of(st: &AppState, id: &str) -> Option<u32> {
    if !is_running(st, id).await { return None; }
    st.procs.map.lock().await.get(id).map(|p| p.pid)
}

fn kill_tree(pid: u32) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .creation_flags(0x0800_0000).status();
    }
    #[cfg(not(windows))]
    { let _ = std::process::Command::new("kill").arg(pid.to_string()).status(); }
}

/// Arrête uniquement un processus géré par MEPPO (et ses enfants).
pub async fn stop(app: &AppHandle, st: &AppState, id: &str) -> Result<bool, String> {
    let taken = st.procs.map.lock().await.remove(id);
    let Some(mut p) = taken else { return Ok(false) };
    kill_tree(p.pid);
    let _ = tokio::time::timeout(Duration::from_secs(5), p.child.wait()).await;
    let _ = p.child.start_kill();
    st.logs.push(app, &p.category, &format!("{} arrêté", p.label));
    Ok(true)
}

/// Exécute une commande, diffuse sa sortie en direct et la renvoie.
pub async fn run(
    app: &AppHandle, category: &str, program: &Path, args: &[String],
    cwd: Option<&Path>, extra: &[(String, String)],
) -> Result<(i32, String), String> {
    let mut child = base_command(program, args, cwd, extra)
        .spawn()
        .map_err(|e| format!("Impossible de lancer {} : {e}", program.display()))?;
    drop(child.stdin.take());
    let (tx, mut rx) = mpsc::unbounded_channel::<String>();
    if let Some(o) = child.stdout.take() { pump(app.clone(), category.into(), o, Some(tx.clone())); }
    if let Some(e) = child.stderr.take() { pump(app.clone(), category.into(), e, Some(tx.clone())); }
    drop(tx);
    let status = child.wait().await.map_err(|e| e.to_string())?;
    let mut out = String::new();
    while let Some(l) = rx.recv().await { out.push_str(&l); out.push('\n'); }
    Ok((status.code().unwrap_or(-1), out))
}

/// Exécute une commande sans journaliser sa sortie (requêtes SQL, versions...).
pub async fn capture(
    program: &Path, args: &[String], cwd: Option<&Path>, extra: &[(String, String)],
) -> Result<(i32, String, String), String> {
    let fut = base_command(program, args, cwd, extra).output();
    let out = tokio::time::timeout(Duration::from_secs(30), fut)
        .await
        .map_err(|_| "Délai dépassé.".to_string())?
        .map_err(|e| format!("Impossible de lancer {} : {e}", program.display()))?;
    Ok((
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    ))
}

pub async fn quick(program: &str, args: &[&str]) -> Option<String> {
    let a: Vec<String> = args.iter().map(|x| x.to_string()).collect();
    match capture(&resolve(program), &a, None, &[]).await {
        Ok((0, o, e)) => Some(if o.trim().is_empty() { e } else { o }),
        _ => None,
    }
}

pub async fn write_stdin(st: &AppState, id: &str, text: &str) -> Result<(), String> {
    let mut m = st.procs.map.lock().await;
    let p = m.get_mut(id).ok_or("Session introuvable.")?;
    let stdin = p.stdin.as_mut().ok_or("Entrée standard indisponible.")?;
    stdin.write_all(text.as_bytes()).await.map_err(|e| e.to_string())?;
    stdin.flush().await.map_err(|e| e.to_string())
}

pub async fn running_ids(st: &AppState) -> Vec<(String, u32, Option<u16>, String)> {
    let ids: Vec<String> = st.procs.map.lock().await.keys().cloned().collect();
    let mut out = vec![];
    for id in ids {
        if is_running(st, &id).await {
            if let Some(p) = st.procs.map.lock().await.get(&id) {
                out.push((id.clone(), p.pid, p.port, p.label.clone()));
            }
        }
    }
    out
}
