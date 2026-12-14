use crate::{env, paths, procs::{self, resolve, s}};
use serde_json::{json, Value};
use tauri::AppHandle;

fn first_match(text: &str, prefix: &str) -> Option<String> {
    text.lines().find_map(|l| l.trim().strip_prefix(prefix).map(|r| r.trim().to_string()))
}

fn find_archive(dir: std::path::PathBuf, prefix: &str) -> Option<std::path::PathBuf> {
    std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path()).find(|p| {
        p.extension().map(|x| x == "ez").unwrap_or(false)
            && p.file_name().map(|n| n.to_string_lossy().starts_with(prefix)).unwrap_or(false)
    })
}

pub async fn versions_inner() -> Value {
    let otp = procs::quick(&env::exe("erl"), &["-noshell", "-eval", "io:format(\"~s\",[erlang:system_info(otp_release)]),halt().", "-s", "init", "stop"]).await;
    let elixir_out = procs::quick(&env::script("elixir"), &["--version"]).await.unwrap_or_default();
    let elixir = first_match(&elixir_out, "Elixir ").map(|v| v.split_whitespace().next().unwrap_or("").to_string());
    let mix_out = procs::quick(&env::script("mix"), &["--version"]).await.unwrap_or_default();
    let mix = first_match(&mix_out, "Mix ").map(|v| v.split_whitespace().next().unwrap_or("").to_string());
    let hex = procs::quick(&env::script("mix"), &["hex.info"]).await.and_then(|o| first_match(&o, "Hex:"));
    let phoenix = find_archive(paths::phoenix_dir(), "phx_new").and_then(|p| {
        p.file_stem().map(|n| n.to_string_lossy().replace("phx_new-", ""))
    });
    let pg = procs::quick(&env::exe("postgres"), &["--version"]).await.map(|v| v.trim().replace("postgres (PostgreSQL) ", ""));
    let pgweb = if paths::pgweb_exe().exists() {
        procs::capture(&paths::pgweb_exe(), &s(&["--version"]), None, &[]).await.ok().map(|(_, o, e)| format!("{o}{e}").trim().replace("Pgweb ", ""))
    } else { None };
    json!({ "otp": otp, "elixir": elixir, "mix": mix, "hex": hex, "phoenix": phoenix, "postgresql": pg, "pgweb": pgweb })
}

#[tauri::command]
pub async fn get_runtime_versions() -> Result<Value, String> { Ok(versions_inner().await) }

/// Installe Hex, Rebar ou Phoenix depuis les archives embarquées (hors ligne).
#[tauri::command]
pub async fn install_runtime(app: AppHandle, component: String) -> Result<String, String> {
    let mix = resolve(&env::script("mix"));
    let (dir, prefix) = match component.as_str() {
        "hex" => (paths::hex_dir(), "hex"),
        "phoenix" => (paths::phoenix_dir(), "phx_new"),
        _ => return Err(format!("Composant inconnu : {component}")),
    };
    let archive = find_archive(dir.clone(), prefix)
        .ok_or_else(|| format!("Archive {prefix}-*.ez introuvable dans {}", dir.display()))?;
    let args = s(&["archive.install", &archive.to_string_lossy(), "--force"]);
    let (code, out) = procs::run(&app, "mix", &mix, &args, None, &[("HEX_OFFLINE".into(), "1".into())]).await?;
    if code == 0 { Ok(out) } else { Err(out) }
}

/// Vérifie qu'une combinaison OTP / Elixir est supportée (resources/compat.json).
#[tauri::command]
pub async fn check_compatibility(otp: String, elixir: String) -> Result<Value, String> {
    let path = paths::install_dir().join("resources/compat.json");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("compat.json illisible : {e}"))?;
    let matrix: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let minor = elixir.split('.').take(2).collect::<Vec<_>>().join(".");
    let otp_major: u64 = otp.split('.').next().and_then(|v| v.parse().ok()).unwrap_or(0);
    let ok = matrix["elixir"][&minor]["otp"].as_array()
        .map(|a| a.iter().any(|v| v.as_u64() == Some(otp_major))).unwrap_or(false);
    Ok(json!({ "compatible": ok, "elixir": minor, "otp": otp_major }))
}

/// Les mises à jour sont contrôlées : aucune installation sans vérification de compatibilité.
#[tauri::command]
pub async fn check_updates() -> Result<Value, String> {
    let current = versions_inner().await;
    Ok(json!({
        "current": current,
        "note": "Aucun serveur de mises à jour n'est encore configuré. Les mises à jour de composants se font via un nouvel installateur MEPPO."
    }))
}
