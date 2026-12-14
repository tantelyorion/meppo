# Copie l'installateur généré par Tauri sous son nom officiel et calcule son empreinte.
$root = Split-Path -Parent $PSScriptRoot
$src = Get-ChildItem "$root\src-tauri\target\release\bundle\nsis" -Filter "*-setup.exe" | Sort-Object LastWriteTime -Descending | Select-Object -First 1
if (-not $src) { Write-Error "Installateur introuvable : lancez d'abord npm run tauri build."; exit 1 }
$out = Join-Path $root "build"; New-Item -ItemType Directory -Force $out | Out-Null
$dest = Join-Path $out "MEPPO-Setup-1.0.0.exe"
Copy-Item $src.FullName $dest -Force
$hash = (Get-FileHash $dest -Algorithm SHA256).Hash
"$hash  MEPPO-Setup-1.0.0.exe" | Set-Content (Join-Path $out "MEPPO-Setup-1.0.0.exe.sha256")
Write-Host "Installateur : $dest`nSHA-256 : $hash"
