param(
    [Parameter(Mandatory)][ValidateSet('Install','Upgrade','UndoUpgrade','Remove')][string]$Mode,
    [ValidateSet('Win','Alt','CtrlAlt')][string]$Modifier = 'Win',
    # Quotes, backslashes, and control characters would break the scheduled task's command line.
    [ValidatePattern('^[^"\\\x00-\x1f]{1,100}$')][string]$Font = 'Iosevka NF',
    [ValidatePattern('^[a-z-]{1,40}$')][string]$Theme = 'dustveil',
    [ValidatePattern('^[A-Za-z]{1,40}$')][string]$Layout = 'mainStack',
    [switch]$KeepSnap, [switch]$KeepAnimations, [switch]$KeepWallpaper, [switch]$DeleteSettings,
    # Update preferences to save, even when an upgrade keeps the other settings.
    [ValidateSet('','disabled','download','install')][string]$UpdateMode = '',
    [ValidateSet('','stable','beta','nightly')][string]$UpdateChannel = '',
    [ValidateSet('','daily','weekly','monthly')][string]$UpdateFrequency = '',
    # user.ps1 checks the names.
    [ValidatePattern('^([a-z-]+(,|$))*$')][string]$Changes = '',
    [switch]$Clean, [switch]$Rollback, [switch]$ImportSettings, [switch]$EnableSystemProtection,
    [ValidatePattern('^([a-z-]+(,|$))*$')][string]$Restore = '',
    [ValidatePattern('^([a-z-]+(,|$))*$')][string]$KeepGroups = ''
)

$ErrorActionPreference = 'Stop'
$env:PSModulePath = "$PSHOME\Modules"
. "$PSScriptRoot\upgrade.ps1"
$app = "$env:ProgramFiles\aeos"
$upgradeFolder = "$app\upgrade"
$account = [Security.Principal.WindowsIdentity]::GetCurrent()
$sid = $account.User.Value
$owner = Join-Path $app 'owner.txt'
$agent = 'Aeos agent'
$setup = 'Aeos user setup'
$log = Join-Path $app 'setup.log'
$userResult = "$env:LOCALAPPDATA\aeos\setup-result.txt"
$userSteps = "$env:LOCALAPPDATA\aeos\setup-steps.txt"
# The installer reads the steps as UTF-8. Without a console there is no encoding to set.
try { [Console]::OutputEncoding = [Text.UTF8Encoding]::new($false) } catch { }

# Bypasses the output of the function that calls it, because callers use that as a result.
function Show-Step([string]$Text) { [Console]::Out.WriteLine($Text) }

<#
.SYNOPSIS
Shows the steps user.ps1 reported since the last call.
#>
function Show-UserSteps {
    try {
        $file = [IO.File]::Open($userSteps, 'Open', 'Read', 'ReadWrite, Delete')
        try { $text = [IO.StreamReader]::new($file).ReadToEnd() } finally { $file.Dispose() }
    } catch { return }
    # The last piece is empty, or a line user.ps1 is still writing.
    $lines = $text.Split("`n")
    for (; $script:shownSteps -lt $lines.Count - 1; $script:shownSteps++) {
        Show-Step ($lines[$script:shownSteps] -replace '[\x00-\x1f]', '')
    }
}

function Confirm-Owner($Controller = "$app\aeosctl.exe") {
    if (!(Test-Path -LiteralPath $owner)) {
        if ($Mode -eq 'Remove' -and $Rollback) { return $false }
        if ($Mode -eq 'Remove') {
            # Only the current account's running agent can answer these requests.
            foreach ($command in 'windows restore','revert notification-popups','revert automatic-sign-in') {
                try {
                    $parts = $command.Split(' ')
                    & $Controller @parts --json | Out-Null
                } catch { continue }
            }
        }
        throw 'Missing owner.txt. Restore it from a backup of this installation and retry.'
    }
    if ((Get-Content -LiteralPath $owner -First 1) -ne $sid) {
        throw 'Upgrade or uninstall from the account that installed Aeos'
    }
    return $true
}

# The id tells this step's result from one an earlier step left behind.
function Read-UserResult([string]$Id) {
    $text = Get-Content -LiteralPath $userResult -Raw -ErrorAction SilentlyContinue
    if ($text -match "^$Id (\d+)\s*$") { return [int]$Matches[1] }
    return $null
}

# One step makes many agent requests, and the agent can take ANSWER_WAIT in pipe.rs to answer each.
function Invoke-UserSetup([TimeSpan]$Timeout = [TimeSpan]::FromMinutes(30), [string]$Step = $Mode) {
    $resultId = [guid]::NewGuid().ToString('N')
    # The undocumented conhost --headless flag prevents Windows Terminal opening on build 26300.
    $argsList = "--headless ""$PSHOME\powershell.exe"" -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File ""$PSScriptRoot\user.ps1"" -Mode $Step -Modifier $Modifier -Font ""$Font"" -Theme $Theme -Layout $Layout -ResultId $resultId"
    foreach ($option in 'KeepSnap','KeepAnimations','KeepWallpaper','DeleteSettings','Clean','Rollback','ImportSettings','EnableSystemProtection') {
        if (Get-Variable -Name $option -ValueOnly) { $argsList += " -$option" }
    }
    foreach ($option in 'Changes','Restore','KeepGroups','UpdateMode','UpdateChannel','UpdateFrequency') {
        $value = Get-Variable -Name $option -ValueOnly
        if ($value) { $argsList += " -$option $value" }
    }
    $action = New-ScheduledTaskAction -Execute "$env:SystemRoot\System32\conhost.exe" -Argument $argsList
    $principal = New-ScheduledTaskPrincipal -UserId $sid -LogonType Interactive -RunLevel Limited
    Remove-Item -LiteralPath $userResult, $userSteps -ErrorAction SilentlyContinue
    $script:shownSteps = 0
    Register-ScheduledTask -TaskName $setup -Action $action -Principal $principal -Settings $policy | Out-Null
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $started = $finished = $false
    $failure = $cleanupError = $lastQueryError = $null
    try {
        while ($clock.Elapsed -lt $Timeout) {
            Show-UserSteps
            $command = 'Get-ScheduledTaskInfo'
            $info = $null
            try {
                $info = Get-ScheduledTaskInfo -TaskName $setup
                if ($started -and $info -and $info.LastRunTime -ne $before) {
                    $command = 'Get-ScheduledTask'
                    if ((Get-ScheduledTask -TaskName $setup).State -eq 'Ready') {
                        # First result may have been read while the task was still running.
                        $command = 'Get-ScheduledTaskInfo'
                        $info = Get-ScheduledTaskInfo -TaskName $setup
                        if ($info -and $info.LastRunTime -ne $before) {
                            $finished = $true
                            break
                        }
                    }
                }
            } catch {
                $lastQueryError = "${command}: $($_.Exception.Message)"
                $info = $null
            }
            if (!$started -and $info) {
                $before = $info.LastRunTime
                $started = $true
                try {
                    Start-ScheduledTask -TaskName $setup
                } catch {
                    throw "Start-ScheduledTask: $($_.Exception.Message)"
                }
            }
            Start-Sleep -Milliseconds 500
        }
        if (!$finished) {
            if ($lastQueryError) { throw "User setup timed out. $lastQueryError" }
            throw 'User setup timed out'
        }
        if ($info.LastTaskResult -ne 0) { throw "User setup could not run (task result $($info.LastTaskResult))" }
        $result = Read-UserResult $resultId
        if ($null -eq $result) { throw 'User setup ended without a result. See %LOCALAPPDATA%\aeos\setup.log.' }
        if ($result -ne 0 -and !($result -eq 2 -and $Step -in 'Install', 'FinishUpgrade', 'UndoUpgrade')) {
            throw "User setup failed (exit code $result). See %LOCALAPPDATA%\aeos\setup.log."
        }
    } catch {
        $failure = $_.Exception.Message
    } finally {
        Show-UserSteps
        try {
            if ($started -and !$finished) {
                $command = 'Stop-ScheduledTask'
                Stop-ScheduledTask -TaskName $setup
            }
            $command = 'Unregister-ScheduledTask'
            Unregister-ScheduledTask -TaskName $setup -Confirm:$false
            $command = 'Remove-Item'
            Remove-Item -LiteralPath $userResult, $userSteps -ErrorAction SilentlyContinue
        } catch {
            $cleanupError = "${command}: $($_.Exception.Message)"
        }
    }
    if ($failure -and $cleanupError) { throw "$failure`n$cleanupError" }
    if ($failure) { throw $failure }
    if ($cleanupError) { throw $cleanupError }
    return $result
}

function Start-Agent {
    Show-Step 'Starting the agent'
    if ((Get-ScheduledTask -TaskName $agent).State -ne 'Running') { Start-ScheduledTask -TaskName $agent }
    for ($attempt = 0; $attempt -lt 20; $attempt++) {
        if ((Get-ScheduledTask -TaskName $agent).State -eq 'Running') { return }
        Start-Sleep -Milliseconds 250
    }
    throw 'Agent did not start'
}

function Stop-Agent {
    if (Get-ScheduledTask -TaskName $agent -ErrorAction SilentlyContinue) { Stop-ScheduledTask -TaskName $agent }
    # The task stops before the process exits, and nothing can replace or delete a running agent.
    Wait-Process -Name aeos-agent -Timeout 15 -ErrorAction SilentlyContinue
    if (Get-Process aeos-agent -ErrorAction SilentlyContinue) { throw 'The agent did not stop' }
    Stop-Updater
}

<#
.SYNOPSIS
Removes the user setup task an interrupted upgrade left behind.
#>
function Clear-SetupTask {
    $task = Get-ScheduledTask -TaskName $setup -ErrorAction SilentlyContinue
    if (!$task) { return }
    if ($task.Actions.Arguments -notmatch [regex]::Escape($app) + '\\(upgrade\\scripts\\)?user\.ps1"') { throw 'Setup task name already in use' }
    Stop-ScheduledTask -TaskName $setup
    Unregister-ScheduledTask -TaskName $setup -Confirm:$false
}

<#
.SYNOPSIS
Approves the changes for all accounts picked in the wizard, because setup already runs as administrator.
If this fails, Windows asks for each change.
#>
function Approve-Changes($Controller = "$app\aeosctl.exe") {
    $picked = @($Changes -split ',' | Where-Object { $_ })
    if (!$picked -and !$EnableSystemProtection) { return }
    # The agent can still be starting.
    for ($attempt = 0; $attempt -lt 20; $attempt++) {
        try {
            $listed = & $Controller config --json | ConvertFrom-Json
            if (!$LASTEXITCODE -and $listed.ok) {
                $names = @($listed.changes | Where-Object { $_.allAccounts -and $_.change -in $picked } | ForEach-Object { $_.change })
                if ($EnableSystemProtection) { $names += 'system-protection' }
                if ($names) { & $Controller approve @names --json | Out-Null }
                return
            }
        } catch { }
        Start-Sleep -Milliseconds 500
    }
}

<#
.SYNOPSIS
Keeps the new version. Returns 2 if something is left for the user to check.
#>
function Complete-Upgrade {
    Approve-Changes
    $result = Invoke-UserSetup -Step FinishUpgrade
    Remove-UpgradeBackup
    $result
}

<#
.SYNOPSIS
Puts back the version from before an unfinished upgrade. Every step can run again after an interruption.
Returns 2 if that version is back but doesn't start.
#>
function Undo-Upgrade {
    Clear-SetupTask
    $state = Get-UpgradeState
    if ($state -eq 'complete') { return Complete-Upgrade }
    if (!$state) {
        Remove-UpgradeBackup
        return 0
    }
    # The agent also shows hidden windows when it starts, so a failure here doesn't stop the rollback.
    try { & "$app\aeosctl.exe" windows restore --json | Out-Null } catch { }
    for ($attempt = 1; ; $attempt++) {
        try {
            Stop-Agent
            Restore-Package
            break
        } catch {
            # At sign-in, the agent can start after this stopped it.
            if ($attempt -eq 3) { throw }
            Start-Sleep -Milliseconds 2000
        }
    }
    Start-Agent
    $result = Invoke-UserSetup -Step UndoUpgrade
    $restored = [IO.File]::ReadAllText("$app\shell\version.txt").Trim()
    $outcome = if ($result) { "Setup restored Aeos $restored, but it did not start. Sign out and back in." } else { "Setup restored Aeos $restored." }
    Add-Content -LiteralPath $log -Value $outcome
    Remove-UpgradeBackup
    $result
}

try {
    if ($PSScriptRoot -ne $(if ($Mode -eq 'UndoUpgrade') { "$upgradeFolder\scripts" } else { $app })) { throw 'Unexpected installation directory' }
    if ($Mode -in 'Install', 'Upgrade' -and (Get-ScheduledTask -TaskName $setup -ErrorAction SilentlyContinue)) { throw 'Setup task name already in use' }
    $settings = @{ AllowStartIfOnBatteries = $true; DontStopIfGoingOnBatteries = $true; ExecutionTimeLimit = [TimeSpan]::Zero }
    $policy = New-ScheduledTaskSettingsSet @settings
    if ($Mode -eq 'Install') {
        Remove-Item -LiteralPath $log -ErrorAction SilentlyContinue
        if (Get-ScheduledTask -TaskName $agent -ErrorAction SilentlyContinue) { throw 'Agent task name already in use' }
    } elseif (!(Confirm-Owner)) {
        return
    }
    if ($Mode -eq 'UndoUpgrade') { exit (Undo-Upgrade) }
    if ($Mode -eq 'Remove') {
        # An interrupted attempt can leave its task behind.
        Clear-SetupTask
        $state = Get-UpgradeState
        if ($state -eq 'complete') { Complete-Upgrade | Out-Null }
        if ($state -eq 'started') {
            # This replaces the scripts in $app, so the uninstaller has to start again with them.
            & "$PSHOME\powershell.exe" -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "$upgradeFolder\scripts\setup.ps1" -Mode UndoUpgrade | Out-Null
            if ($LASTEXITCODE -notin 0, 2) { throw 'Setup could not undo an unfinished upgrade. Sign out and back in, then uninstall again.' }
            throw 'Setup undid an unfinished upgrade. Uninstall again.'
        }
    }
    if ($Mode -ne 'Remove') {
        Show-Step 'Adding the agent to startup'
        $agentPolicy = New-ScheduledTaskSettingsSet @settings -RestartCount 3 -RestartInterval (New-TimeSpan -Minutes 1)
        $action = New-ScheduledTaskAction -Execute "$app\aeos-agent.exe"
        $principal = New-ScheduledTaskPrincipal -UserId $sid -LogonType Interactive -RunLevel Highest
        $trigger = New-ScheduledTaskTrigger -AtLogOn -User $account.Name
        Register-ScheduledTask -TaskName $agent -Action $action -Trigger $trigger -Principal $principal -Settings $agentPolicy -Force:($Mode -eq 'Upgrade') | Out-Null
        if ($Mode -eq 'Install') { Set-Content -LiteralPath $owner -Value @($sid, [guid]::NewGuid().ToString()) }
    }
    if ($Mode -eq 'Install') { Invoke-UserSetup -Step Prepare | Out-Null }
    # Only the elevated installer can record a completed user cleanup. A retry after stopping
    # the agent must not need waku, which user setup may already have uninstalled.
    $removed = Join-Path $app 'removed.txt'
    $resume = $Mode -eq 'Remove' -and (Test-Path -LiteralPath $removed) -and
        (Get-Content -LiteralPath $removed -First 1) -eq (Get-Content -LiteralPath $owner -Tail 1)
    if (!$resume -or (Get-ScheduledTask -TaskName $agent -ErrorAction SilentlyContinue)) {
        Start-Agent
        # A restart between attempts can hide windows again.
        if ($resume) {
            Invoke-UserSetup -Step Recover | Out-Null
        } else {
            if ($Mode -eq 'Install') { Approve-Changes }
            $result = Invoke-UserSetup
            if ($Mode -eq 'Install') { exit $result }
            if ($Mode -eq 'Upgrade') {
                [IO.File]::Delete("$app\shell-files.txt")
                [IO.File]::Delete($log)
                # From here on, an interruption keeps the new version.
                Set-UpgradeState complete
                try { $result = Complete-Upgrade } catch {
                    Set-Content -LiteralPath $log -Value $_.Exception.Message
                    exit 2
                }
                exit $result
            }
        }
        if ($Mode -eq 'Remove' -and !$resume) {
            Set-Content -LiteralPath $removed -Value (Get-Content -LiteralPath $owner -Tail 1)
        }
    }
    if ($Mode -eq 'Remove') {
        Stop-Agent
        if (Get-ScheduledTask -TaskName $agent -ErrorAction SilentlyContinue) { Unregister-ScheduledTask -TaskName $agent -Confirm:$false }
        Invoke-UserSetup -Step Finish | Out-Null
        Remove-UpgradeBackup
        foreach ($file in "changes-$sid.json","changes-$sid.tmp",'changes-machine.json','changes-machine.tmp',"guard-$sid.txt","recovery-$sid.txt","hidden-$sid.json","hidden-$sid.tmp","pins-$sid.json","pins-$sid.tmp","workspaces-$sid.json","workspaces-$sid.tmp","workspaces-$sid.bad.json",'shell-files.txt','setup.log','removed.txt','owner.txt') {
            $path = Join-Path $app $file
            if (Test-Path -LiteralPath $path) { Remove-Item -LiteralPath $path }
        }
    }
} catch {
    if ($Mode -eq 'UndoUpgrade') {
        # Show hidden windows and leave the backup for the next attempt.
        Add-Content -LiteralPath $log -Value "Setup could not restore the previous version: $($_.Exception.Message)"
        try { Start-Agent; & "$app\aeosctl.exe" windows restore --json | Out-Null } catch { }
    } else {
        Set-Content -LiteralPath $log -Value $_.Exception.Message
    }
    exit 1
}
