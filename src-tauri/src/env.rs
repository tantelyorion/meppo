//! Environnement privé de MEPPO : le PATH global Windows n'est jamais modifié.
use crate::paths;
use std::collections::HashMap;

pub fn private_env() -> HashMap<String, String> {
    let mut env: HashMap<String, String> = std::env::vars().collect();
    let sep = if cfg!(windows) { ";" } else { ":" };
    let extra = [paths::erlang_bin(), paths::elixir_bin(), paths::pg_bin()]
        .iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect::<Vec<_>>()
        .join(sep);
    let path_key = env.keys().find(|k| k.eq_ignore_ascii_case("PATH")).cloned().unwrap_or("PATH".into());
    let old = env.get(&path_key).cloned().unwrap_or_default();
    env.insert(path_key, format!("{extra}{sep}{old}"));

    let local = paths::local_dir();
    env.insert("MIX_HOME".into(), local.join("mix").to_string_lossy().into());
    env.insert("MIX_ARCHIVES".into(), local.join("mix/archives").to_string_lossy().into());
    env.insert("HEX_HOME".into(), local.join("hex").to_string_lossy().into());
    env.insert("ERL_AFLAGS".into(), "-kernel shell_history enabled".into());
    env.insert("PGCLIENTENCODING".into(), "UTF8".into());
    env
}

/// Extension exécutable pour les scripts Elixir sous Windows.
pub fn script(name: &str) -> String {
    if cfg!(windows) { format!("{name}.bat") } else { name.to_string() }
}

pub fn exe(name: &str) -> String {
    if cfg!(windows) { format!("{name}.exe") } else { name.to_string() }
}

fn copy_dir(src: &std::path::Path, dst: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for e in std::fs::read_dir(src)? {
        let e = e?;
        let to = dst.join(e.file_name());
        if e.file_type()?.is_dir() { copy_dir(&e.path(), &to)?; } else { std::fs::copy(e.path(), &to)?; }
    }
    Ok(())
}

/// Copie le cache Hex embarqué au premier lancement (installation hors ligne).
pub fn seed_hex_cache() {
    let src = paths::install_dir().join("resources/hex-cache");
    let dst = paths::local_dir().join("hex");
    if src.exists() && !dst.join("packages").exists() { let _ = copy_dir(&src, &dst); }
}
