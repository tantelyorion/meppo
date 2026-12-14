<#
 Prépare les composants embarqués dans l'installateur (à exécuter sur une machine connectée, une seule fois par release).
 Produit : runtime\erlang, runtime\elixir, services\postgresql, services\pgweb, frameworks\hex, frameworks\phoenix, resources\hex-cache
 Les versions ci-dessous sont des valeurs par défaut : vérifiez-les sur les pages officielles avant chaque release.
 Chaque téléchargement est contrôlé par SHA-256 (scripts\components.lock.json). Au premier téléchargement d'un fichier,
 l'empreinte est enregistrée : relisez-la et comparez-la aux empreintes publiées par l'éditeur avant de la valider.
#>
param(
  [string]$Otp = "27.2", [string]$Elixir = "1.18.1", [string]$Postgres = "17.2-1",
  [string]$Pgweb = "0.16.2", [string]$Phoenix = "1.7.18", [switch]$Force
)
$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
$root = Split-Path -Parent $PSScriptRoot
$dl = Join-Path $root "packages\_downloads"
$lockFile = Join-Path $PSScriptRoot "components.lock.json"
New-Item -ItemType Directory -Force $dl | Out-Null
$lock = if (Test-Path $lockFile) { Get-Content $lockFile -Raw | ConvertFrom-Json -AsHashtable } else { @{} }
$otpMajor = $Otp.Split(".")[0]

function Get-Verified([string]$Url, [string]$Name) {
  $file = Join-Path $dl $Name
  if (-not (Test-Path $file) -or $Force) { Write-Host "Téléchargement $Name"; Invoke-WebRequest $Url -OutFile $file }
  $hash = (Get-FileHash $file -Algorithm SHA256).Hash
  if ($lock.ContainsKey($Name)) {
    if ($lock[$Name] -ne $hash) { throw "Empreinte SHA-256 inattendue pour $Name !" }
  } else {
    $lock[$Name] = $hash
    $lock | ConvertTo-Json | Set-Content $lockFile
    Write-Warning "Empreinte de $Name enregistrée ($hash). Comparez-la à celle de l'éditeur."
  }
  return $file
}
function Reset-Dir([string]$p) { if (Test-Path $p) { Remove-Item $p -Recurse -Force }; New-Item -ItemType Directory -Force $p | Out-Null }

# --- Erlang/OTP : l'installateur officiel est exécuté en silencieux dans le dossier de staging ---
$erl = Get-Verified "https://github.com/erlang/otp/releases/download/OTP-$Otp/otp_win64_$Otp.exe" "otp_win64_$Otp.exe"
$erlDir = Join-Path $root "runtime\erlang"; Reset-Dir $erlDir
Start-Process $erl -ArgumentList "/S", "/D=$erlDir" -Wait

# --- Elixir ---
$ex = Get-Verified "https://github.com/elixir-lang/elixir/releases/download/v$Elixir/elixir-otp-$otpMajor.zip" "elixir-$Elixir-otp-$otpMajor.zip"
$exDir = Join-Path $root "runtime\elixir"; Reset-Dir $exDir
Expand-Archive $ex $exDir -Force

# --- PostgreSQL (binaires officiels EDB) ---
$pg = Get-Verified "https://get.enterprisedb.com/postgresql/postgresql-$Postgres-windows-x64-binaries.zip" "postgresql-$Postgres.zip"
$tmp = Join-Path $dl "pg-extract"; Reset-Dir $tmp; Expand-Archive $pg $tmp -Force
$pgDir = Join-Path $root "services\postgresql"; Reset-Dir $pgDir
foreach ($d in "bin", "lib", "share") { Copy-Item (Join-Path $tmp "pgsql\$d") (Join-Path $pgDir $d) -Recurse }

# --- pgweb ---
$web = Get-Verified "https://github.com/sosedoff/pgweb/releases/download/v$Pgweb/pgweb_windows_amd64.zip" "pgweb-$Pgweb.zip"
$webDir = Join-Path $root "services\pgweb"; Reset-Dir $webDir
Expand-Archive $web $webDir -Force
Get-ChildItem $webDir -Filter "pgweb_windows*.exe" | Select-Object -First 1 | Rename-Item -NewName "pgweb.exe"

# --- Hex + Phoenix (archives .ez) + cache Hex hors ligne ---
$env:PATH = "$erlDir\bin;$exDir\bin;$env:PATH"
$hexDir = Join-Path $root "frameworks\hex"; $phxDir = Join-Path $root "frameworks\phoenix"
Reset-Dir $hexDir; Reset-Dir $phxDir
$cache = Join-Path $root "resources\hex-cache"; Reset-Dir $cache
$env:MIX_HOME = Join-Path $dl "mix-home"; $env:MIX_ARCHIVES = $hexDir; $env:HEX_HOME = $cache
& "$exDir\bin\mix.bat" local.hex --force
& "$exDir\bin\mix.bat" archive.install hex phx_new $Phoenix --force
Get-ChildItem $hexDir -Filter "phx_new-*.ez" | Move-Item -Destination $phxDir -Force

# Réchauffe le cache Hex avec les dépendances d'un projet Phoenix complet (LiveView + Ecto)
$arch = Join-Path $dl "archives"; Reset-Dir $arch
Copy-Item "$hexDir\*.ez" $arch; Copy-Item "$phxDir\*.ez" $arch
$env:MIX_ARCHIVES = $arch
$warm = Join-Path $dl "warmup"; Reset-Dir $warm
Push-Location $warm
try {
  & "$exDir\bin\mix.bat" phx.new warmup --no-install
  Push-Location warmup; & "$exDir\bin\mix.bat" deps.get; Pop-Location
} finally { Pop-Location }
Write-Host "Composants prêts. Lancez scripts\verify.ps1 puis scripts\build.ps1."
