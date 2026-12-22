# Recover windows first. Stop-ScheduledTask skips the agent's shutdown.
# Exit codes for aeos.iss: 2 another account, 3 a waku version Aeos can't use, 4 window recovery
# failed, 5 invalid receipt, 1 anything else.
param([Parameter(Mandatory)][ValidatePattern('^[0-9]+(\.[0-9]+){2}$')][string]$WakuVersion)

$ErrorActionPreference = 'Stop'
$programs = if ($env:ProgramW6432) { $env:ProgramW6432 } else { $env:ProgramFiles }
$folder = "$programs\aeos"
try {
    . "$PSScriptRoot\receipt.ps1"
    $Rollback = $false
    $upgrade = Test-Path -LiteralPath "$folder\owner.txt"
    if ($upgrade) {
        $owner = Get-Content -LiteralPath "$folder\owner.txt" -First 1
        if ($owner -ne [Security.Principal.WindowsIdentity]::GetCurrent().User.Value) { exit 2 }
        $installId = [string](Get-Content -LiteralPath "$folder\owner.txt" -Tail 1)
        $receipt = "$env:LOCALAPPDATA\aeos\installation.json"
        try { $installed = Get-Receipt } catch { exit 5 }
        if (!$installed.shell) { exit 5 }
    }

    # Only upgrade waku if Aeos installed it.
    $package = Get-AppxPackage JanDeDobbeleer.Waku
    if ($package.Version -ne "$WakuVersion.0" -and ($package -or $upgrade)) {
        if (!$upgrade -or !$installed.package) { exit 3 }
    }
    if (!$upgrade) { exit 0 }

    # The agent saves its workspaces before it gathers the windows. Versions through Beta 6 can
    # save the gathered windows afterward, so write the assignments back once the agent stops.
    $layout = "$folder\workspaces-$owner.json"
    $assignments = $null
    if (Get-Process aeos-agent -ErrorAction SilentlyContinue) {
        $answer = & "$folder\aeosctl.exe" windows restore --json | ConvertFrom-Json
        if ($LASTEXITCODE -or !$answer.ok) { exit 4 }
        if (Test-Path -LiteralPath $layout) { $assignments = [IO.File]::ReadAllBytes($layout) }
    }

    Stop-ScheduledTask -TaskName 'Aeos agent'
    Wait-Process -Name aeos-agent -Timeout 15 -ErrorAction SilentlyContinue
    if (Get-Process aeos-agent -ErrorAction SilentlyContinue) { exit 1 }
    if ($assignments) { [IO.File]::WriteAllBytes($layout, $assignments) }
} catch {
    exit 1
}
