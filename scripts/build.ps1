# Compile MEPPO (frontend + Rust) et produit l'installateur NSIS.
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
if (-not (Test-Path "runtime\erlang\bin\erl.exe")) { & "$PSScriptRoot\fetch-components.ps1" }
& "$PSScriptRoot\verify.ps1"
npm ci
npm run tauri build
& "$PSScriptRoot\package.ps1"
