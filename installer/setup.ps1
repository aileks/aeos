param(
    [Parameter(Mandatory)][ValidateSet('Install','Upgrade','Remove')][string]$Mode,
    [ValidateSet('Win','Alt','CtrlAlt')][string]$Modifier = 'Win',
    # Quotes, backslashes, and control characters would break the scheduled task's command line.
    [ValidatePattern('^[^"\\\x00-\x1f]{1,100}$')][string]$Font = 'Iosevka NF',
    [ValidatePattern('^[a-z-]{1,40}$')][string]$Theme = 'dustveil',
    [ValidatePattern('^[A-Za-z]{1,40}$')][string]$Layout = 'mainStack',
    [switch]$KeepSnap, [switch]$KeepAnimations, [switch]$KeepWallpaper, [switch]$DeleteSettings,
    # user.ps1 checks the names.
    [ValidatePattern('^([a-z-]+(,|$))*$')][string]$Changes = '',
    [switch]$Clean, [switch]$Rollback, [switch]$ImportSettings,
    [ValidatePattern('^([a-z-]+(,|$))*$')][string]$Restore = '',
    [ValidatePattern('^([a-z-]+(,|$))*$')][string]$KeepGroups = ''
)

$ErrorActionPreference = 'Stop'
$env:PSModulePath = "$PSHOME\Modules"
$account = [Security.Principal.WindowsIdentity]::GetCurrent()
$sid = $account.User.Value
$owner = Join-Path $PSScriptRoot 'owner.txt'
$agent = 'Aeos agent'
$setup = 'Aeos user setup'
$log = Join-Path $PSScriptRoot 'setup.log'
$userResult = "$env:LOCALAPPDATA\aeos\setup-result.txt"

function Confirm-Owner($Controller = "$PSScriptRoot\aeosctl.exe") {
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
    foreach ($option in 'KeepSnap','KeepAnimations','KeepWallpaper','DeleteSettings','Clean','Rollback','ImportSettings') {
        if (Get-Variable -Name $option -ValueOnly) { $argsList += " -$option" }
    }
    foreach ($option in 'Changes','Restore','KeepGroups') {
        $value = Get-Variable -Name $option -ValueOnly
        if ($value) { $argsList += " -$option $value" }
    }
    $action = New-ScheduledTaskAction -Execute "$env:SystemRoot\System32\conhost.exe" -Argument $argsList
    $principal = New-ScheduledTaskPrincipal -UserId $sid -LogonType Interactive -RunLevel Limited
    Remove-Item -LiteralPath $userResult -ErrorAction SilentlyContinue
    Register-ScheduledTask -TaskName $setup -Action $action -Principal $principal -Settings $policy | Out-Null
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $started = $finished = $false
    $failure = $cleanupError = $lastQueryError = $null
    try {
        while ($clock.Elapsed -lt $Timeout) {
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
        if ($result -ne 0 -and !($Clean -and $result -eq 2)) {
            throw "User setup failed (exit code $result). See %LOCALAPPDATA%\aeos\setup.log."
        }
    } catch {
        $failure = $_.Exception.Message
    } finally {
        try {
            if ($started -and !$finished) {
                $command = 'Stop-ScheduledTask'
                Stop-ScheduledTask -TaskName $setup
            }
            $command = 'Unregister-ScheduledTask'
            Unregister-ScheduledTask -TaskName $setup -Confirm:$false
            $command = 'Remove-Item'
            Remove-Item -LiteralPath $userResult -ErrorAction SilentlyContinue
        } catch {
            $cleanupError = "${command}: $($_.Exception.Message)"
        }
    }
    if ($failure -and $cleanupError) { throw "$failure`n$cleanupError" }
    if ($failure) { throw $failure }
    if ($cleanupError) { throw $cleanupError }
    return $result
}

try {
    if ($PSScriptRoot -ne "$env:ProgramFiles\aeos") { throw 'Unexpected installation directory' }
    if (Get-ScheduledTask -TaskName $setup -ErrorAction SilentlyContinue) { throw 'Setup task name already in use' }
    $settings = @{ AllowStartIfOnBatteries = $true; DontStopIfGoingOnBatteries = $true; ExecutionTimeLimit = [TimeSpan]::Zero }
    $policy = New-ScheduledTaskSettingsSet @settings
    if ($Mode -eq 'Install') {
        if (Get-ScheduledTask -TaskName $agent -ErrorAction SilentlyContinue) { throw 'Agent task name already in use' }
    } elseif (!(Confirm-Owner)) {
        return
    }
    if ($Mode -ne 'Remove') {
        $agentPolicy = New-ScheduledTaskSettingsSet @settings -RestartCount 3 -RestartInterval (New-TimeSpan -Minutes 1)
        $action = New-ScheduledTaskAction -Execute "$PSScriptRoot\aeos-agent.exe"
        $principal = New-ScheduledTaskPrincipal -UserId $sid -LogonType Interactive -RunLevel Highest
        $trigger = New-ScheduledTaskTrigger -AtLogOn -User $account.Name
        Register-ScheduledTask -TaskName $agent -Action $action -Trigger $trigger -Principal $principal -Settings $agentPolicy -Force:($Mode -eq 'Upgrade') | Out-Null
        if ($Mode -eq 'Install') { Set-Content -LiteralPath $owner -Value @($sid, [guid]::NewGuid().ToString()) }
    }
    if ($Mode -eq 'Install') { Invoke-UserSetup -Step Prepare | Out-Null }
    # Only the elevated installer can record a completed user cleanup. A retry after stopping
    # the agent must not need waku, which user setup may already have uninstalled.
    $removed = Join-Path $PSScriptRoot 'removed.txt'
    $resume = $Mode -eq 'Remove' -and (Test-Path -LiteralPath $removed) -and
        (Get-Content -LiteralPath $removed -First 1) -eq (Get-Content -LiteralPath $owner -Tail 1)
    if (!$resume -or (Get-ScheduledTask -TaskName $agent -ErrorAction SilentlyContinue)) {
        if ((Get-ScheduledTask -TaskName $agent).State -ne 'Running') { Start-ScheduledTask -TaskName $agent }
        for ($attempt = 0; $attempt -lt 20; $attempt++) {
            if ((Get-ScheduledTask -TaskName $agent).State -eq 'Running') { break }
            Start-Sleep -Milliseconds 250
        }
        if ((Get-ScheduledTask -TaskName $agent).State -ne 'Running') { throw 'Agent did not start' }
        # A restart between attempts can hide windows again.
        if ($resume) {
            Invoke-UserSetup -Step Recover | Out-Null
        } else {
            $result = Invoke-UserSetup
            if ($Mode -eq 'Upgrade') { [IO.File]::Delete("$PSScriptRoot\shell-files.txt") }
            if ($result -eq 2) { exit 2 }
        }
        if ($Mode -eq 'Remove' -and !$resume) {
            Set-Content -LiteralPath $removed -Value (Get-Content -LiteralPath $owner -Tail 1)
        }
    }
    if ($Mode -eq 'Remove') {
        $task = Get-ScheduledTask -TaskName $agent -ErrorAction SilentlyContinue
        if ($task) { Stop-ScheduledTask -TaskName $agent }
        # The task stops before the process exits, and the uninstaller can't delete a running agent.
        Wait-Process -Name aeos-agent -Timeout 15 -ErrorAction SilentlyContinue
        if (Get-Process aeos-agent -ErrorAction SilentlyContinue) { throw 'The agent did not stop' }
        if ($task) { Unregister-ScheduledTask -TaskName $agent -Confirm:$false }
        Invoke-UserSetup -Step Finish | Out-Null
        foreach ($file in "changes-$sid.json","changes-$sid.tmp",'changes-machine.json','changes-machine.tmp',"guard-$sid.txt","recovery-$sid.txt","hidden-$sid.json","hidden-$sid.tmp","pins-$sid.json","pins-$sid.tmp","workspaces-$sid.json","workspaces-$sid.tmp","workspaces-$sid.bad.json",'shell-files.txt','setup.log','removed.txt','owner.txt') {
            $path = Join-Path $PSScriptRoot $file
            if (Test-Path -LiteralPath $path) { Remove-Item -LiteralPath $path }
        }
    }
} catch {
    Set-Content -LiteralPath $log -Value $_.Exception.Message
    exit 1
}
