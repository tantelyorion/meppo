# Vérifie que tous les composants embarqués sont présents avant la compilation.
$root = Split-Path -Parent $PSScriptRoot
$required = @(
  "runtime\erlang\bin\erl.exe", "runtime\elixir\bin\mix.bat", "runtime\elixir\bin\elixir.bat",
  "services\postgresql\bin\postgres.exe", "services\postgresql\bin\initdb.exe", "services\postgresql\bin\pg_ctl.exe",
  "services\postgresql\bin\psql.exe", "services\postgresql\bin\pg_dump.exe", "services\postgresql\bin\pg_restore.exe",
  "services\pgweb\pgweb.exe", "resources\compat.json", "src-tauri\icons\icon.ico"
)
$missing = $required | Where-Object { -not (Test-Path (Join-Path $root $_)) }
if (-not (Get-ChildItem (Join-Path $root "frameworks\hex") -Filter "hex-*.ez" -ErrorAction SilentlyContinue)) { $missing += "frameworks\hex\hex-*.ez" }
if (-not (Get-ChildItem (Join-Path $root "frameworks\phoenix") -Filter "phx_new-*.ez" -ErrorAction SilentlyContinue)) { $missing += "frameworks\phoenix\phx_new-*.ez" }
if ($missing) { Write-Error ("Composants manquants :`n - " + ($missing -join "`n - ")); exit 1 }
$env:PATH = "$root\runtime\erlang\bin;$root\runtime\elixir\bin;$env:PATH"
& "$root\runtime\elixir\bin\elixir.bat" --version
& "$root\services\postgresql\bin\postgres.exe" --version
Write-Host "Vérification terminée : OK"
