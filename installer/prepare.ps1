# Recover windows first. Stop-ScheduledTask skips the agent's shutdown.
# Exit codes for aeos.iss: 2 another account, 3 a waku version Aeos can't use, 4 window recovery
# failed, 5 invalid receipt, 6 not enough disk space, 7 recovery is running or a silent update has to wait
# for it, 8 an earlier upgrade couldn't be undone or finished, 9 an update installer needs files this
# installation doesn't have, 10 another program has a task with a name Aeos needs, 1 anything else.
param(
    [Parameter(Mandatory)][ValidatePattern('^[0-9]+(\.[0-9]+){2}$')][string]$WakuVersion,
    # Set by an update installer, which leaves out waku, the font, and the wallpapers.
    [switch]$Update,
    # Finishes or undoes an earlier upgrade without starting this one.
    [switch]$RecoverOnly,
    # Nobody can confirm removals.
    [switch]$Silent
)

$ErrorActionPreference = 'Stop'
$programs = if ($env:ProgramW6432) { $env:ProgramW6432 } else { $env:ProgramFiles }
$app = "$programs\aeos"
$upgradeFolder = "$app\upgrade"
try {
    . "$PSScriptRoot\receipt.ps1"
    . "$PSScriptRoot\upgrade.ps1"
    $Rollback = $false
    $upgrade = Test-Path -LiteralPath "$app\owner.txt"
    if ($RecoverOnly -and !$upgrade) { exit 8 }
    if ($upgrade) {
        $owner = Get-Content -LiteralPath "$app\owner.txt" -First 1
        if ($owner -ne [Security.Principal.WindowsIdentity]::GetCurrent().User.Value) { exit 2 }
        # An earlier upgrade can leave a mix of two versions or unfinished choices, so recover first.
        if (Get-UpgradeState) {
            if ($Silent) { exit 7 }
            if ((Get-ScheduledTask -TaskName $recoveryTask -ErrorAction SilentlyContinue).State -eq 'Running') { exit 7 }
            & "$PSHOME\powershell.exe" -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "$upgradeFolder\scripts\setup.ps1" -Mode UndoUpgrade | Out-Null
            if ($LASTEXITCODE -eq 7) { exit 7 }
            if ($LASTEXITCODE -notin 0, 2) { exit 8 }
        }
        if ($RecoverOnly) { exit 0 }
        $installId = [string](Get-Content -LiteralPath "$app\owner.txt" -Tail 1)
        $receipt = "$env:LOCALAPPDATA\aeos\installation.json"
        try { $installed = Get-Receipt } catch { exit 5 }
        if (!$installed.shell) { exit 5 }
    }

    # Only upgrade waku if Aeos installed it.
    $package = Get-AppxPackage JanDeDobbeleer.Waku
    if ($package.Version -ne "$WakuVersion.0" -and ($package -or $upgrade)) {
        if (!$upgrade -or !$installed.package) { exit 3 }
    }
    # Setup would replace these tasks, and uninstall would remove them.
    if (Get-NamedTasks | Where-Object { !$_.IsOwn }) { exit 10 }
    if (!$upgrade) { exit 0 }
    if ($Update) {
        . "$PSScriptRoot\assets.ps1"
        $build = [IO.File]::ReadAllText("$PSScriptRoot\build.json") | ConvertFrom-Json
        if ($package.Version -ne "$WakuVersion.0" -or !(Test-InstalledAssets $app $build)) { exit 9 }
    }

    if (!(Test-FreeSpace)) { exit 6 }
    New-UpgradeBackup

    # Setup replaces the package next, and user.ps1 needs this to tell the user's files from shipped
    # ones. A failed upgrade can leave either package installed, so a retry adds to the list.
    if (Test-Path -LiteralPath "$app\shell") {
        $shipped = @(Get-ChildItem -LiteralPath "$app\shell" -Recurse -File | ForEach-Object {
            "$((Get-FileHash -LiteralPath $_.FullName).Hash) $($_.FullName.Substring("$app\shell\".Length))"
        })
        [IO.File]::AppendAllLines("$app\shell-files.txt", [string[]]$shipped)
    }

    # The agent saves its workspaces before it gathers the windows. Versions through Beta 6 can
    # save the gathered windows afterward, so write the assignments back once the agent stops.
    $layout = "$app\workspaces-$owner.json"
    $assignments = $null
    if (Get-Process aeos-agent -ErrorAction SilentlyContinue) {
        $answer = & "$app\aeosctl.exe" windows restore --json | ConvertFrom-Json
        # An app that hid its own window and stopped responding can't block the upgrade. The next agent
        # keeps watching that window.
        if (!$answer.ok -and !$answer.hiddenByApps) { Remove-UpgradeBackup; exit 4 }
        if (Test-Path -LiteralPath $layout) { $assignments = [IO.File]::ReadAllBytes($layout) }
    }

    try {
        Stop-ScheduledTask -TaskName 'Aeos agent'
        Wait-Process -Name aeos-agent -Timeout 15 -ErrorAction SilentlyContinue
        if (Get-Process aeos-agent -ErrorAction SilentlyContinue) { throw 'The agent did not stop' }
        Stop-Supervisor
        Stop-Updater
        # The shell's watch exits when the agent closes the pipe. Let Windows release aeosctl.exe.
        Wait-Process -Name aeosctl -Timeout 5 -ErrorAction SilentlyContinue
        if ($assignments) { [IO.File]::WriteAllBytes($layout, $assignments) }
        if (Test-Path -LiteralPath $layout) { Copy-Item -LiteralPath $layout -Destination "$upgradeFolder\workspaces.json" }
        Start-Upgrade
    } catch {
        # Nothing has changed yet, so the installed version can carry on.
        try {
            Start-ScheduledTask -TaskName 'Aeos agent'
            if (Get-ScheduledTask -TaskName $shellTasks[0] -ErrorAction SilentlyContinue) { Start-ScheduledTask -TaskName $shellTasks[0] }
        } finally { Remove-UpgradeBackup }
        throw
    }
} catch {
    exit 1
}
