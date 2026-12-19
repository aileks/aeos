# Runs elevated before setup changes any file. Checks the install can finish. On an upgrade, it then
# shows every window the agent hid and stops the agent. Stop-ScheduledTask ends the agent without
# its own shutdown, so hidden windows would stay hidden until setup starts the new agent.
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

    # Setup installs waku when it's missing. On an upgrade, user.ps1 updates only a waku the
    # receipt shows Aeos installed.
    $package = Get-AppxPackage JanDeDobbeleer.Waku
    if ($package.Version -ne "$WakuVersion.0" -and ($package -or $upgrade)) {
        if (!$upgrade -or !$installed.package) { exit 3 }
    }
    if (!$upgrade) { exit 0 }

    # If the agent stopped, the next agent recovers hidden windows and pins from the journals.
    # Recovery moves every window onto the shown workspace and the agent saves that a second later,
    # so the saved assignments are put back once it stops.
    $layout = "$folder\workspaces-$owner.json"
    $assignments = $null
    if (Get-Process aeos-agent -ErrorAction SilentlyContinue) {
        if (Test-Path -LiteralPath $layout) { $assignments = [IO.File]::ReadAllBytes($layout) }
        $answer = & "$folder\aeosctl.exe" windows restore --json | ConvertFrom-Json
        if ($LASTEXITCODE -or !$answer.ok) { exit 4 }
    }

    Stop-ScheduledTask -TaskName 'Aeos agent'
    Wait-Process -Name aeos-agent -Timeout 15 -ErrorAction SilentlyContinue
    if (Get-Process aeos-agent -ErrorAction SilentlyContinue) { exit 1 }
    if ($assignments) { [IO.File]::WriteAllBytes($layout, $assignments) }
} catch {
    exit 1
}
