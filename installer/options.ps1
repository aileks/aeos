$ErrorActionPreference = 'Stop'
$programs = if ($env:ProgramW6432) { $env:ProgramW6432 } else { $env:ProgramFiles }
$folder = "$programs\aeos"
$owner = Get-Content -LiteralPath "$folder\owner.txt" -First 1
if ($owner -ne [Security.Principal.WindowsIdentity]::GetCurrent().User.Value) { exit 1 }
# Versions through Beta 6 have no config command and list the Windows settings in status.
$config = & "$folder\aeosctl.exe" status --json | ConvertFrom-Json
if (!$config.changes) { $config = & "$folder\aeosctl.exe" config --json | ConvertFrom-Json }
if ($LASTEXITCODE -or !$config.ok -or !$config.changes) { exit 1 }
$settings = "$env:LOCALAPPDATA\aeos\settings.json"
if (Test-Path -LiteralPath $settings) {
    $saved = Get-Content -Raw -Encoding UTF8 -LiteralPath $settings | ConvertFrom-Json
    if ($saved -isnot [pscustomobject]) { exit 1 }
    if ($saved.keys.modifier -in 'win','alt','ctrl + alt') { "modifier=$($saved.keys.modifier)" }
    if ($saved.look.font -is [string] -and $saved.look.font -match '^[^"\\\x00-\x1f]{1,100}$') {
        "font=$($saved.look.font)"
    }
    if ($saved.look.theme -is [string] -and $saved.look.theme -match '^[a-z-]{1,40}$') { "theme=$($saved.look.theme)" }
    if ($saved.tiling.layout -is [string] -and $saved.tiling.layout -match '^[A-Za-z]{1,40}$') { "layout=$($saved.tiling.layout)" }
    if ($saved.look.wallpaperSync -is [bool] -and $saved.look.wallpaperSync) { 'wallpaper-sync' }
    if ($saved.look.lockScreenSync -is [bool] -and $saved.look.lockScreenSync) { 'lock-screen-sync' }
}
if ($config.wallpaperRecorded) { 'wallpaper' }
if ($config.allDesktopsWallpaperRecorded) { 'all-desktops-wallpaper' }
if ($config.lockScreenRecorded) { 'lock-screen' }
foreach ($entry in $config.changes) {
    if ($entry.recorded -and $entry.applied) { $entry.change }
}
