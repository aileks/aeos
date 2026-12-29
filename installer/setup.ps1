param(
    [Parameter(Mandatory)][ValidateSet('Install','Upgrade','UndoUpgrade','Remove')][string]$Mode,
    [ValidateSet('Win','Alt','CtrlAlt')][string]$Modifier = 'Win',
    # Quotes, backslashes, and control characters would break the scheduled task's command line.
    [ValidatePattern('^[^"\\\x00-\x1f]{1,100}$')][string]$Font = 'Iosevka NF',
    [ValidatePattern('^[a-z-]{1,40}$')][string]$Theme = 'dustveil',
    [ValidatePattern('^[A-Za-z]{1,40}$')][string]$Layout = 'mainStack',
    [switch]$KeepWallpaper, [switch]$DeleteSettings,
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
$userLog = "$env:LOCALAPPDATA\aeos\setup.log"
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
    foreach ($option in 'KeepWallpaper','DeleteSettings','Clean','Rollback','ImportSettings','EnableSystemProtection') {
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
        if ($result -ne 0 -and !($result -eq 2 -and $Step -in 'Install', 'Choice', 'FinishUpgrade', 'UndoUpgrade')) {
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
    Stop-Supervisor
    Stop-Updater
    Wait-Process -Name aeosctl -Timeout 5 -ErrorAction SilentlyContinue
}

<#
.SYNOPSIS
Starts the supervisor, the last thing that can fail a new installation. Until then, a rollback needs the
settings and Windows choices from before it.
#>
function Complete-Install {
    Start-Supervisor
    $folder = "$env:LOCALAPPDATA\aeos"
    $backup = "$folder\settings-$(Get-Content -LiteralPath $owner -Tail 1).bak"
    Remove-Item -LiteralPath "$folder\kept-changes.json", $backup, "$backup.absent" -ErrorAction SilentlyContinue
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
Reads the Windows settings. The agent can still be starting, so this keeps trying for about 10 seconds.
#>
function Get-AgentSettings($Controller = "$app\aeosctl.exe") {
    for ($attempt = 0; $attempt -lt 20; $attempt++) {
        try {
            $listed = & $Controller config --json | ConvertFrom-Json
            if (!$LASTEXITCODE -and $listed.ok) { return $listed }
        } catch { }
        Start-Sleep -Milliseconds 500
    }
    throw 'The agent did not answer'
}

<#
.SYNOPSIS
Approves the changes for all accounts picked in the wizard, because setup already runs as administrator.
If this fails, Windows asks for each change.
#>
function Approve-Changes($Controller = "$app\aeosctl.exe") {
    $picked = @($Changes -split ',' | Where-Object { $_ })
    if (!$picked -and !$EnableSystemProtection) { return }
    try {
        $listed = Get-AgentSettings $Controller
        $names = @($listed.changes | Where-Object { $_.allAccounts -and $_.change -in $picked } | ForEach-Object { $_.change })
        if ($EnableSystemProtection) { $names += 'system-protection' }
        if ($names) { & $Controller approve @names --json | Out-Null }
    } catch { }
}

function Read-Record([string]$Name) {
    $path = "$app\$Name.json"
    if (!(Test-Path -LiteralPath $path)) { return }
    $record = $null
    try { $record = [IO.File]::ReadAllText($path) | ConvertFrom-Json } catch { }
    if ($record -isnot [pscustomobject]) { throw "Could not read $Name.json." }
    $record.PSObject.Properties | ForEach-Object { $_.Name }
}

<#
.SYNOPSIS
Checks the agent's records before uninstall deletes them. Any program the user runs can write the result
user.ps1 reports, but changing these records takes an administrator.
#>
function Confirm-Restored([switch]$OnlyRequired) {
    if ((Read-Record "hidden-$sid") -or (Read-Record "pins-$sid")) { throw 'Aeos has not restored every window.' }
    $changes = @(Read-Record "changes-$sid") + @(Read-Record 'changes-machine')
    $left = @($changes | Where-Object { $_ -in 'notification-popups','automatic-sign-in' })
    if (!$OnlyRequired) {
        # Windows may no longer have these apps to register again.
        $kept = @('copilot-app','widgets-app')
        if ($KeepWallpaper) { $kept += 'wallpaper','all-desktops-wallpaper','lock-screen' }
        $groups = $KeepGroups -split ','
        if ('all' -in $groups -or 'sign-in' -in $groups) { $kept += 'sign-in-background' }
        $changes = @($changes | Where-Object { $_ -notin $kept -and $_ -notin $left })
        if ($KeepGroups -and $changes) {
            $kept = @((Get-AgentSettings).changes | Where-Object { $_.group -and ('all' -in $groups -or $_.group -in $groups) } | ForEach-Object { $_.change })
            $changes = @($changes | Where-Object { $_ -notin $kept })
        }
        $left += $changes
    }
    if ($left) { throw "Aeos has not undone these changes: $($left -join ', ')." }
}

function Save-UpgradeChoices($Choices) {
    Write-UpgradeFile "$upgradeFolder\choices.json" ($Choices | ConvertTo-Json)
}

# Only elevated setup writes the choices. Save them before changing the rollback decision.
function Confirm-Upgrade {
    if ($Clean) {
        $picked = @($Changes -split ',' | Where-Object { $_ } | Select-Object -Unique)
        $removals = (Get-RemovalNames).Keys
        $pending = @(
            'cleanup'
            foreach ($name in ($Restore -split ',')) { if ($name) { "restore $name" } }
            if ($EnableSystemProtection) { 'protect' }
            # The shell sets both pictures when wallpaper sync turns on, so that goes second.
            if ('lock-screen-sync' -in $picked) { 'apply lock-screen-sync' }
            foreach ($name in $picked) {
                if ($name -eq 'lock-screen-sync') { continue }
                if ($name -eq 'onedrive-startup' -and 'onedrive-uninstall' -in $picked) { continue }
                if ($name -notin $removals) { "apply $name" }
            }
            foreach ($name in $picked) { if ($name -in $removals) { "remove $name" } }
        )
        Save-UpgradeChoices @{ pending = $pending; warnings = @() }
    }
    Set-UpgradeState complete
}

function Get-RemovalNames {
    @{ 'copilot-app' = 'Copilot'; 'widgets-app' = 'Widgets'; recall = 'Recall (all accounts)'; 'onedrive-uninstall' = 'OneDrive' }
}

# A restart can come between a successful removal and the next save.
function Get-PendingRemovals([string[]]$Pending) {
    $status = Get-AgentSettings
    foreach ($action in $Pending) {
        $name = $action.Substring(7)
        if ($name -notin (Get-RemovalNames).Keys) { throw 'Unknown pending removal.' }
        if ($name -eq 'onedrive-uninstall') {
            if (Test-Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\OneDriveSetup.exe') { $action }
        } else {
            $entry = $status.changes | Where-Object { $_.change -eq $name }
            if (!$entry) { throw "Could not check $name." }
            # The agent can also fail to check whether Recall is there.
            if (!$entry.applied -and $entry.unavailable -ne 'Not installed') { $action }
        }
    }
}

# The bar and other windows can cover a prompt that no window owns.
function Show-Prompt([string]$Text, [string]$Buttons, [string]$Icon, [string]$Default) {
    Add-Type -AssemblyName System.Windows.Forms
    $top = [Windows.Forms.Form]@{ TopMost = $true }
    try { [Windows.Forms.MessageBox]::Show($top, $Text, 'Finish Aeos setup', $Buttons, $Icon, $Default) } finally { $top.Dispose() }
}

function Confirm-Removals([string[]]$Pending) {
    $labels = Get-RemovalNames
    $names = foreach ($action in $Pending) { $labels[$action.Substring(7)] }
    $message = "An interrupted Aeos upgrade left these removals unfinished:`n`n$($names -join "`n")`n`n" +
        "Removal deletes app settings and selected Recall snapshots. Removing OneDrive can interrupt sync and access to online files.`n`n" +
        'Continue with these removals? Choose No to skip them permanently.'
    (Show-Prompt $message YesNo Warning Button2) -eq 'Yes'
}

function Invoke-UpgradeChoice([string]$Action) {
    $Changes = $Restore = ''
    $EnableSystemProtection = $Action -eq 'protect'
    if ($Action -eq 'cleanup') { return Invoke-UserSetup -Step FinishUpgrade }
    if ($Action -cmatch '^restore ([a-z-]+)$') { $Restore = $Matches[1] }
    elseif ($Action -cmatch '^(apply|remove) ([a-z-]+)$') {
        $Changes = $Matches[2]
        if (($Matches[1] -eq 'remove') -ne ($Changes -in (Get-RemovalNames).Keys)) { throw 'Invalid removal choice.' }
    } elseif (!$EnableSystemProtection) { throw 'Invalid upgrade choice.' }
    Approve-Changes
    Invoke-UserSetup -Step Choice
}

<#
.SYNOPSIS
Keeps the new version and runs the choices that are left. Returns 2 if something is left for the user to check.
#>
function Complete-Upgrade([switch]$FromWizard) {
    $path = "$upgradeFolder\choices.json"
    if (!(Test-Path -LiteralPath $path)) {
        $result = Invoke-UserSetup -Step FinishUpgrade
        Remove-UpgradeBackup
        return $result
    }
    $choices = [IO.File]::ReadAllText($path) | ConvertFrom-Json
    if ($choices.pending -isnot [array] -or $choices.warnings -isnot [array]) { throw 'Invalid upgrade choices.' }
    if (!$FromWizard) {
        # A choice the agent can't answer would count as failed, so stop here and keep it for the next recovery.
        Start-Agent
        Get-AgentSettings | Out-Null
    }
    $confirmed = $FromWizard
    while ($choices.pending.Count) {
        if (!$confirmed -and $choices.pending[0] -like 'remove *') {
            $choices.pending = @(Get-PendingRemovals $choices.pending)
            if ($choices.pending.Count -and !(Confirm-Removals $choices.pending)) { $choices.pending = @() }
            Save-UpgradeChoices $choices
            $confirmed = $true
            continue
        }
        $action = $choices.pending[0]
        if ((Invoke-UpgradeChoice $action) -eq 2) {
            $reason = "$(Get-Content -LiteralPath $userLog -Raw -ErrorAction SilentlyContinue)".Trim()
            $choices.warnings += if ($reason) { $reason } else { "Could not finish: $action" }
        }
        $choices.pending = @($choices.pending | Select-Object -Skip 1)
        Save-UpgradeChoices $choices
    }
    if ($choices.warnings.Count) {
        Set-Content -LiteralPath $log -Value $choices.warnings
        if (!$FromWizard) {
            Show-Prompt "Aeos was installed, but setup could not finish some changes:`n`n$($choices.warnings -join "`n")" OK Information Button1 | Out-Null
        }
    }
    Remove-UpgradeBackup
    if ($choices.warnings.Count) { return 2 }
    return 0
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
    if (Get-ScheduledTask -TaskName $shellTasks[0] -ErrorAction SilentlyContinue) { Start-ScheduledTask -TaskName $shellTasks[0] }
    $restored = [IO.File]::ReadAllText("$app\shell\version.txt").Trim()
    $outcome = if ($result) { "Setup restored Aeos $restored, but it did not start. Sign out and back in." } else { "Setup restored Aeos $restored." }
    Add-Content -LiteralPath $log -Value $outcome
    Remove-UpgradeBackup
    $result
}


$recoveryLock = $null
try {
    if ($PSScriptRoot -ne $(if ($Mode -eq 'UndoUpgrade') { "$upgradeFolder\scripts" } else { $app })) { throw 'Unexpected installation directory' }
    $settings = @{ AllowStartIfOnBatteries = $true; DontStopIfGoingOnBatteries = $true; ExecutionTimeLimit = [TimeSpan]::Zero }
    $policy = New-ScheduledTaskSettingsSet @settings
    if ($Mode -eq 'Install') {
        Remove-Item -LiteralPath $log -ErrorAction SilentlyContinue
        if (Get-NamedTasks | Where-Object { !$_.IsOwn }) { throw 'Another program has a scheduled task with a name Aeos needs' }
    } elseif (!(Confirm-Owner)) {
        # The installation stopped while it added its tasks, and hasn't changed anything else.
        Remove-OwnTasks ($shellTasks + $agent)
        return
    }
    $state = Get-UpgradeState
    if ($Mode -eq 'Remove' -and $state -eq 'started') {
        # This replaces the scripts in $app, so the uninstaller has to start again with them.
        & "$PSHOME\powershell.exe" -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "$upgradeFolder\scripts\setup.ps1" -Mode UndoUpgrade | Out-Null
        if ($LASTEXITCODE -notin 0, 2) { throw 'Setup could not undo an unfinished upgrade. Sign out and back in, then uninstall again.' }
        throw 'Setup undid an unfinished upgrade. Uninstall again.'
    }
    if ($Mode -ne 'Install') {
        # Recovery at sign-in, an installer, and an uninstall can all start while another one is working.
        $isOnly = $false
        $recoveryLock = [Threading.Mutex]::new($true, "Global\AeosRecovery-$sid", [ref]$isOnly)
        if (!$isOnly) {
            if ($Mode -eq 'UndoUpgrade') { exit 7 }
            throw 'Aeos is finishing an earlier installation. Answer its prompt if it shows one, then try again.'
        }
    }
    if ($Mode -eq 'UndoUpgrade') { exit (Undo-Upgrade) }
    if ($Mode -eq 'Remove') {
        # An interrupted attempt can leave its task behind.
        Clear-SetupTask
        if ($state -eq 'complete') {
            [IO.File]::Delete("$upgradeFolder\choices.json")
            Save-ToDisk
        }
    } elseif (Get-ScheduledTask -TaskName $setup -ErrorAction SilentlyContinue) { throw 'Setup task name already in use' }
    if ($Mode -ne 'Remove') {
        Show-Step 'Adding the agent to startup'
        $action = New-ScheduledTaskAction -Execute "$app\aeos-agent.exe"
        $principal = New-ScheduledTaskPrincipal -UserId $sid -LogonType Interactive -RunLevel Highest
        $trigger = New-ScheduledTaskTrigger -AtLogOn -User $account.Name
        Register-ScheduledTask -TaskName $agent -Action $action -Trigger $trigger -Principal $principal -Settings $policy -Force | Out-Null
        Register-ShellTasks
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
            Confirm-Restored -OnlyRequired
        } else {
            if ($Mode -eq 'Install') { Approve-Changes }
            $result = Invoke-UserSetup
            if ($Mode -eq 'Install') {
                Complete-Install
                exit $result
            }
            if ($Mode -eq 'Upgrade') {
                Start-Supervisor
                [IO.File]::Delete("$app\shell-files.txt")
                [IO.File]::Delete($log)
                # From here on, an interruption keeps the new version.
                Confirm-Upgrade
                try { $result = Complete-Upgrade -FromWizard } catch {
                    Set-Content -LiteralPath $log -Value $_.Exception.Message
                    exit 2
                }
                exit $result
            }
        }
        if ($Mode -eq 'Remove' -and !$resume) {
            Confirm-Restored
            Set-Content -LiteralPath $removed -Value (Get-Content -LiteralPath $owner -Tail 1)
        }
    }
    if ($Mode -eq 'Remove') {
        Show-Step 'Removing the agent'
        Stop-Agent
        # The supervisor can't work without the agent, so an interruption must not leave only its task.
        Remove-OwnTasks ($shellTasks + $agent)
        Invoke-UserSetup -Step Finish | Out-Null
        Remove-UpgradeBackup
        foreach ($file in "changes-$sid.json","changes-$sid.tmp",'changes-machine.json','changes-machine.tmp',"guard-$sid.txt","recovery-$sid.txt","hidden-$sid.json","hidden-$sid.tmp","pins-$sid.json","pins-$sid.tmp","workspaces-$sid.json","workspaces-$sid.tmp","workspaces-$sid.bad.json",'shell-files.txt','setup.log','removed.txt','owner.txt') {
            $path = Join-Path $app $file
            if (Test-Path -LiteralPath $path) { Remove-Item -LiteralPath $path }
        }
    }
} catch {
    if ($Mode -eq 'UndoUpgrade' -and $state -ne 'complete') {
        # Show hidden windows and leave the backup for the next attempt.
        Add-Content -LiteralPath $log -Value "Setup could not restore the previous version: $($_.Exception.Message)"
        try { Start-Agent; & "$app\aeosctl.exe" windows restore --json | Out-Null } catch { }
    } else {
        Set-Content -LiteralPath $log -Value $_.Exception.Message
    }
    exit 1
} finally {
    if ($recoveryLock) { $recoveryLock.Dispose() }
}
