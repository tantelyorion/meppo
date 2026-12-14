//! Secrets propres à l'installation + masquage dans les journaux.
use crate::paths;
use rand::{distributions::Alphanumeric, Rng};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Secrets {
    pub pg_superuser: String,
    pub pg_password: String,
    pub pg_service_account: Option<String>,
}

static KNOWN: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn file() -> std::path::PathBuf { paths::config_dir().join("secrets.json") }

pub fn random_secret(len: usize) -> String {
    rand::thread_rng().sample_iter(&Alphanumeric).take(len).map(char::from).collect()
}

pub fn load() -> Secrets {
    let s: Secrets = std::fs::read_to_string(file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    if !s.pg_password.is_empty() { register(&s.pg_password); }
    s
}

/// Génère les secrets à la première utilisation. Ne remplace jamais des secrets existants.
pub fn ensure() -> Result<Secrets, String> {
    let existing = load();
    if !existing.pg_password.is_empty() { return Ok(existing); }
    let s = Secrets { pg_superuser: "meppo".into(), pg_password: random_secret(32), pg_service_account: None };
    save(&s)?;
    register(&s.pg_password);
    Ok(s)
}

pub fn save(s: &Secrets) -> Result<(), String> {
    let path = file();
    std::fs::write(&path, serde_json::to_string_pretty(s).unwrap()).map_err(|e| e.to_string())?;
    restrict_file(&path);
    Ok(())
}

/// Réduit l'accès au fichier à l'utilisateur courant et aux administrateurs (Windows).
fn restrict_file(path: &std::path::Path) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let user = std::env::var("USERNAME").unwrap_or_default();
        let _ = std::process::Command::new("icacls")
            .arg(path).args(["/inheritance:r", "/grant:r"])
            .arg(format!("{user}:F")).arg("/grant:r").arg("*S-1-5-32-544:F")
            .creation_flags(0x0800_0000).status();
    }
    #[cfg(not(windows))]
    { let _ = path; }
}

pub fn register(secret: &str) {
    if secret.len() >= 6 { KNOWN.lock().unwrap().push(secret.to_string()); }
}

/// Aucun secret ne doit apparaître dans les journaux.
pub fn redact(line: &str) -> String {
    let mut out = line.to_string();
    for s in KNOWN.lock().unwrap().iter() { out = out.replace(s.as_str(), "••••••••"); }
    out
}

/// Identifiant SQL strict (bases, rôles).
pub fn valid_ident(s: &str) -> bool {
    let mut c = s.chars();
    matches!(c.next(), Some(f) if f.is_ascii_lowercase() || f == '_')
        && s.len() <= 63
        && c.all(|x| x.is_ascii_lowercase() || x.is_ascii_digit() || x == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers() {
        assert!(valid_ident("ma_base_1"));
        assert!(!valid_ident("Ma-Base"));
        assert!(!valid_ident("a\"; DROP DATABASE x;--"));
        assert!(!valid_ident(""));
    }

    #[test]
    fn redaction_hides_secrets() {
        register("S3cr3tValue!");
        assert_eq!(redact("password=S3cr3tValue!"), "password=••••••••");
    }
}
