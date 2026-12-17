param(
    [Parameter(Mandatory)][ValidateSet('Install','Upgrade','Remove')][string]$Mode,
    [ValidateSet('Win','Alt','CtrlAlt')][string]$Modifier = 'Win',
    # Quotes, backslashes and control characters would break the scheduled task's command line.
    [ValidatePattern('^[^"\\\x00-\x1f]{1,100}$')][string]$Font = 'Iosevka NF',
    [switch]$KeepSnap, [switch]$KeepAnimations, [switch]$KeepWallpaper, [switch]$DeleteSettings,
    # Comma-separated optional changes and groups, as the agent names them. user.ps1 checks the
    # change names against the agent's list.
    [ValidatePattern('^([a-z-]+(,|$))*$')][string]$Changes = '',
    [switch]$Clean, [switch]$Rollback,
    [ValidatePattern('^([a-z-]+(,|$))*$')][string]$Restore = '',
    [ValidatePattern('^((remaps|pointer|window-behavior|panels|ai|ads|web-and-cloud|privacy|theme-sync|sign-in)(,|$))*$')][string]$KeepGroups = ''
)

$ErrorActionPreference = 'Stop'
$env:PSModulePath = "$PSHOME\Modules"
$account = [Security.Principal.WindowsIdentity]::GetCurrent()
$sid = $account.User.Value
$owner = Join-Path $PSScriptRoot 'owner.txt'
$agent = 'Aeos agent'
$setup = 'Aeos user setup'
$log = Join-Path $PSScriptRoot 'setup.log'

function Invoke-UserSetup([TimeSpan]$Timeout = [TimeSpan]::FromMinutes(4)) {
    $argsList = "-NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File ""$PSScriptRoot\user.ps1"" -Mode $Mode -Modifier $Modifier -Font ""$Font"""
    foreach ($option in 'KeepSnap','KeepAnimations','KeepWallpaper','DeleteSettings','Clean','Rollback') {
        if (Get-Variable -Name $option -ValueOnly) { $argsList += " -$option" }
    }
    foreach ($option in 'Changes','Restore','KeepGroups') {
        $value = Get-Variable -Name $option -ValueOnly
        if ($value) { $argsList += " -$option $value" }
    }
    $action = New-ScheduledTaskAction -Execute "$PSHOME\powershell.exe" -Argument $argsList
    $principal = New-ScheduledTaskPrincipal -UserId $sid -LogonType Interactive -RunLevel Limited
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
                        # The first result may have been read while the task was still running.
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
        if ($info.LastTaskResult -ne 0 -and !($Clean -and $info.LastTaskResult -eq 2)) {
            throw "User setup failed (exit code $($info.LastTaskResult)). See %LOCALAPPDATA%\aeos\setup.log."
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
        } catch {
            $cleanupError = "${command}: $($_.Exception.Message)"
        }
    }
    if ($failure -and $cleanupError) { throw "$failure`n$cleanupError" }
    if ($failure) { throw $failure }
    if ($cleanupError) { throw $cleanupError }
    return $info.LastTaskResult
}

try {
    if ($PSScriptRoot -ne "$env:ProgramFiles\aeos") { throw 'Unexpected installation directory' }
    if (Get-ScheduledTask -TaskName $setup -ErrorAction SilentlyContinue) { throw 'Setup task name already in use' }
    $settings = @{ AllowStartIfOnBatteries = $true; DontStopIfGoingOnBatteries = $true; ExecutionTimeLimit = [TimeSpan]::Zero }
    $policy = New-ScheduledTaskSettingsSet @settings
    if ($Mode -eq 'Install') {
        if (Get-ScheduledTask -TaskName $agent -ErrorAction SilentlyContinue) { throw 'Agent task name already in use' }
    } elseif (!(Test-Path -LiteralPath $owner)) {
        if ($Mode -eq 'Upgrade') { throw 'No Aeos installation to upgrade' }
        return
    } elseif ((Get-Content -LiteralPath $owner -First 1) -ne $sid) {
        throw 'Upgrade or uninstall from the account that installed Aeos'
    }
    if ($Mode -ne 'Remove') {
        $agentPolicy = New-ScheduledTaskSettingsSet @settings -RestartCount 3 -RestartInterval (New-TimeSpan -Minutes 1)
        $action = New-ScheduledTaskAction -Execute "$PSScriptRoot\aeos-agent.exe"
        $principal = New-ScheduledTaskPrincipal -UserId $sid -LogonType Interactive -RunLevel Highest
        $trigger = New-ScheduledTaskTrigger -AtLogOn -User $account.Name
        Register-ScheduledTask -TaskName $agent -Action $action -Trigger $trigger -Principal $principal -Settings $agentPolicy -Force:($Mode -eq 'Upgrade') | Out-Null
        if ($Mode -eq 'Install') { Set-Content -LiteralPath $owner -Value @($sid, [guid]::NewGuid().ToString()) }
    }
    if ((Get-ScheduledTask -TaskName $agent).State -ne 'Running') { Start-ScheduledTask -TaskName $agent }
    for ($attempt = 0; $attempt -lt 20; $attempt++) {
        if ((Get-ScheduledTask -TaskName $agent).State -eq 'Running') { break }
        Start-Sleep -Milliseconds 250
    }
    if ((Get-ScheduledTask -TaskName $agent).State -ne 'Running') { throw 'Agent did not start' }
    if ((Invoke-UserSetup) -eq 2) { exit 2 }
    if ($Mode -eq 'Remove') {
        Stop-ScheduledTask -TaskName $agent
        Unregister-ScheduledTask -TaskName $agent -Confirm:$false
        foreach ($file in "changes-$sid.json","changes-$sid.tmp",'changes-machine.json','changes-machine.tmp',"guard-$sid.txt","recovery-$sid.txt","hidden-$sid.json","hidden-$sid.tmp","workspaces-$sid.json","workspaces-$sid.tmp",'owner.txt','setup.log') {
            $path = Join-Path $PSScriptRoot $file
            if (Test-Path -LiteralPath $path) { Remove-Item -LiteralPath $path }
        }
    }
} catch {
    Set-Content -LiteralPath $log -Value $_.Exception.Message
    exit 1
}
