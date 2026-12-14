# Exécuté par l'installateur (administrateur) : compte dédié, répertoires, initialisation et service PostgreSQL.
param([Parameter(Mandatory)][string]$InstallDir)
$ErrorActionPreference = "Stop"
$data = Join-Path $env:ProgramData "MEPPO"
$pgData = Join-Path $data "database\postgresql"
$cfg = Join-Path $data "config"
foreach ($d in "config", "database\postgresql", "logs", "backups", "services") { New-Item -ItemType Directory -Force (Join-Path $data $d) | Out-Null }
$bin = Join-Path $InstallDir "services\postgresql\bin"
$secretsFile = Join-Path $cfg "secrets.json"
if (Test-Path (Join-Path $pgData "PG_VERSION")) { Write-Host "Cluster existant conservé."; exit 0 }

function New-Secret([int]$n = 32) { -join ((48..57) + (65..90) + (97..122) | Get-Random -Count $n | ForEach-Object { [char]$_ }) }
function Grant-ServiceLogon([string]$user) {
  $sid = (New-Object Security.Principal.NTAccount($user)).Translate([Security.Principal.SecurityIdentifier]).Value
  $inf = Join-Path $env:TEMP "meppo-secpol.inf"; $db = Join-Path $env:TEMP "meppo-secpol.sdb"
  secedit /export /cfg $inf /quiet
  $text = Get-Content $inf
  $line = $text | Where-Object { $_ -like "SeServiceLogonRight*" }
  $text = $text -replace [regex]::Escape($line), "$line,*$sid"
  $text | Set-Content $inf
  secedit /configure /db $db /cfg $inf /areas USER_RIGHTS /quiet
  Remove-Item $inf, $db -Force -ErrorAction SilentlyContinue
}

# Compte local dédié, sans droits d'ouverture de session interactive
$svcUser = "meppo_pg"; $svcPass = New-Secret 24
if (-not (Get-LocalUser $svcUser -ErrorAction SilentlyContinue)) {
  New-LocalUser $svcUser -Password (ConvertTo-SecureString $svcPass -AsPlainText -Force) -PasswordNeverExpires -UserMayNotChangePassword -Description "Service PostgreSQL MEPPO" | Out-Null
} else { Set-LocalUser $svcUser -Password (ConvertTo-SecureString $svcPass -AsPlainText -Force) }
Grant-ServiceLogon $svcUser
icacls $data /grant "${svcUser}:(OI)(CI)M" /T /Q | Out-Null

# Secrets propres à cette installation
$pgPass = New-Secret 32
@{ pg_superuser = "meppo"; pg_password = $pgPass; pg_service_account = ".\$svcUser" } | ConvertTo-Json | Set-Content $secretsFile
icacls $secretsFile /inheritance:r /grant:r "*S-1-5-32-544:F" "*S-1-5-18:F" "${env:USERNAME}:F" "${svcUser}:R" | Out-Null
$pwfile = Join-Path $cfg ".pgpass.tmp"; Set-Content $pwfile $pgPass -NoNewline
icacls $pwfile /inheritance:r /grant:r "${svcUser}:R" "*S-1-5-32-544:F" | Out-Null

# initdb doit s'exécuter sans droits administrateur : on le lance sous le compte dédié
$cred = New-Object Management.Automation.PSCredential(".\$svcUser", (ConvertTo-SecureString $svcPass -AsPlainText -Force))
$p = Start-Process "$bin\initdb.exe" -Credential $cred -WorkingDirectory $data -Wait -PassThru -NoNewWindow `
  -ArgumentList "-D", "`"$pgData`"", "-U", "meppo", "--pwfile=`"$pwfile`"", "-A", "scram-sha-256", "-E", "UTF8"
Remove-Item $pwfile -Force
if ($p.ExitCode -ne 0) { throw "initdb a échoué (code $($p.ExitCode))." }
Add-Content (Join-Path $pgData "postgresql.conf") "`n# --- MEPPO ---`nlisten_addresses = '127.0.0.1'`nport = 5432`n"

& "$bin\pg_ctl.exe" register -N "MEPPO-PostgreSQL" -D $pgData -S auto -U ".\$svcUser" -P $svcPass
Start-Service "MEPPO-PostgreSQL"
Write-Host "PostgreSQL installé et démarré."
