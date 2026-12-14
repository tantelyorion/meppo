use std::path::PathBuf;

/// Dossier d'installation (là où se trouve meppo.exe).
pub fn install_dir() -> PathBuf {
    if let Ok(v) = std::env::var("MEPPO_HOME") {
        return PathBuf::from(v);
    }
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// C:\ProgramData\MEPPO (données modifiables partagées).
pub fn data_dir() -> PathBuf {
    if let Ok(v) = std::env::var("MEPPO_DATA") {
        return PathBuf::from(v);
    }
    #[cfg(windows)]
    {
        PathBuf::from(std::env::var("PROGRAMDATA").unwrap_or_else(|_| "C:\\ProgramData".into())).join("MEPPO")
    }
    #[cfg(not(windows))]
    {
        dirs::data_dir().unwrap_or_else(|| PathBuf::from(".")).join("MEPPO")
    }
}

/// %LOCALAPPDATA%\MEPPO (cache et préférences utilisateur).
pub fn local_dir() -> PathBuf {
    dirs::data_local_dir().unwrap_or_else(|| PathBuf::from(".")).join("MEPPO")
}

pub fn default_projects_dir() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")).join("MEPPO").join("Projects")
}

pub fn config_dir() -> PathBuf { data_dir().join("config") }
pub fn logs_dir() -> PathBuf { data_dir().join("logs") }
pub fn backups_dir() -> PathBuf { data_dir().join("backups") }
pub fn pg_data_dir() -> PathBuf { data_dir().join("database").join("postgresql") }

pub fn erlang_bin() -> PathBuf { install_dir().join("runtime/erlang/bin") }
pub fn elixir_bin() -> PathBuf { install_dir().join("runtime/elixir/bin") }
pub fn pg_bin() -> PathBuf { install_dir().join("services/postgresql/bin") }
pub fn pgweb_exe() -> PathBuf { install_dir().join("services/pgweb/pgweb.exe") }
pub fn phoenix_dir() -> PathBuf { install_dir().join("frameworks/phoenix") }
pub fn hex_dir() -> PathBuf { install_dir().join("frameworks/hex") }

pub fn ensure_dirs() -> std::io::Result<()> {
    for d in [config_dir(), logs_dir(), backups_dir(), pg_data_dir(), local_dir(), default_projects_dir()] {
        std::fs::create_dir_all(d)?;
    }
    Ok(())
}
