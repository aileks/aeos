# Backs up the installed package before an upgrade and puts it back if the upgrade fails. prepare.ps1
# and setup.ps1 load this. $app is the installation folder. $upgradeFolder is a folder inside it, so only
# administrators can change the backup.

$recoveryTask = 'Aeos recovery'
# The supervisor, and Explorer for when the supervisor can't start.
$shellTasks = 'Aeos shell', 'Aeos desktop'
$uninstallKey = 'HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Aeos_is1'

# Files the agent or setup writes. An upgrade and its rollback both keep the current ones.
function Test-InstallationRecord([string]$Name) {
    $Name -match '^(changes|guard|recovery|hidden|pins|workspaces)-' -or $Name -in 'owner.txt', 'removed.txt', 'setup.log', 'upgrade'
}

function Get-PackageItems {
    Get-ChildItem -LiteralPath $app -Force | Where-Object { !(Test-InstallationRecord $_.Name) }
}

# The updater runs from $app too, and setup can't replace or delete a running program. Stopping it only
# loses an unfinished download.
function Stop-Updater {
    Stop-Process -Name aeos-update -Force -ErrorAction SilentlyContinue
    Wait-Process -Name aeos-update -Timeout 5 -ErrorAction SilentlyContinue
}

# Explorer and other programs the supervisor started keep running.
function Stop-Supervisor {
    Stop-Process -Name aeos-shell -Force -ErrorAction SilentlyContinue
    Wait-Process -Name aeos-shell -Timeout 5 -ErrorAction SilentlyContinue
}

function Start-Supervisor {
    Start-ScheduledTask -TaskName $shellTasks[0]
    for ($attempt = 0; $attempt -lt 20; $attempt++) {
        if ((Get-ScheduledTask -TaskName $shellTasks[0]).State -eq 'Running') {
            # One that can't run ends right away.
            Start-Sleep -Milliseconds 1000
            if ((Get-ScheduledTask -TaskName $shellTasks[0]).State -eq 'Running') { return }
        }
        Start-Sleep -Milliseconds 250
    }
    throw 'The supervisor did not start'
}

<#
.SYNOPSIS
Adds the tasks that run without the agent's administrator rights. The supervisor starts at sign-in, and
Explorer only if the supervisor can't start it.
#>
function Register-ShellTasks {
    $principal = New-ScheduledTaskPrincipal -UserId $sid -LogonType Interactive -RunLevel Limited
    # Explorer would pass the usual priority for tasks, which is below normal, on to every app.
    $policy = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit ([TimeSpan]::Zero) -Priority 4
    $programs = "$app\aeos-shell.exe", "$env:SystemRoot\explorer.exe"
    foreach ($index in 0, 1) {
        $action = New-ScheduledTaskAction -Execute $programs[$index]
        $task = @{ TaskName = $shellTasks[$index]; Action = $action; Principal = $principal; Settings = $policy }
        if ($index -eq 0) { $task.Trigger = New-ScheduledTaskTrigger -AtLogOn -User $account.Name }
        Register-ScheduledTask @task -Force | Out-Null
    }
}

<#
.SYNOPSIS
Finds the tasks with the names Aeos keeps, and whether each one runs an Aeos program. Another program can use
the same name.
#>
function Get-NamedTasks {
    $commands = @{
        'Aeos agent' = "$app\aeos-agent.exe*"
        $shellTasks[0] = "$app\aeos-shell.exe*"
        $shellTasks[1] = "$env:SystemRoot\explorer.exe"
        $recoveryTask = "*$upgradeFolder\scripts\setup.ps1*"
    }
    # Get-ScheduledTask can fail because of any damaged task on the PC, and a missing task is an error too.
    $service = New-Object -ComObject Schedule.Service
    $service.Connect()
    $root = $service.GetFolder('\')
    foreach ($name in $commands.Keys) {
        try { $action = $root.GetTask($name).Definition.Actions.Item(1) } catch [IO.FileNotFoundException] { continue }
        $command = "$($action.Path) $($action.Arguments)".Replace('"', '').Trim()
        [pscustomobject]@{ Name = $name; IsOwn = $command -like $commands[$name] }
    }
}

# Explorer keeps running even if its task started it.
function Remove-OwnTasks([string[]]$Names) {
    $own = @(Get-NamedTasks | Where-Object IsOwn | ForEach-Object Name)
    foreach ($name in $Names) {
        if ($name -in $own) { Unregister-ScheduledTask -TaskName $name -TaskPath '\' -Confirm:$false }
    }
}

function Test-FreeSpace {
    foreach ($drive in @($app, $env:LOCALAPPDATA | ForEach-Object { [IO.Path]::GetPathRoot($_) } | Select-Object -Unique)) {
        if ([IO.DriveInfo]::new($drive).AvailableFreeSpace -lt 500MB) { return $false }
    }
    $true
}

function Copy-Registry([ValidateSet('export', 'import')][string]$Verb) {
    $file = "$upgradeFolder\uninstall.reg"
    if ($Verb -eq 'export') { & reg.exe export $uninstallKey $file /y | Out-Null } else { & reg.exe import $file | Out-Null }
    if ($LASTEXITCODE) { throw "Could not $Verb the uninstall entry" }
}

<#
.SYNOPSIS
Copies the installed package. Nothing uses the copy until Start-Upgrade.
#>
function New-UpgradeBackup {
    if (Test-Path -LiteralPath $upgradeFolder) { Remove-Item -LiteralPath $upgradeFolder -Recurse -Force }
    New-Item -ItemType Directory -Path "$upgradeFolder\files", "$upgradeFolder\scripts" | Out-Null
    foreach ($item in Get-PackageItems) { Copy-Item -LiteralPath $item.FullName -Destination "$upgradeFolder\files" -Recurse -Force }
    # The new version's scripts, because earlier versions can't undo an upgrade.
    foreach ($script in 'setup.ps1', 'user.ps1', 'receipt.ps1', 'upgrade.ps1') {
        Copy-Item -LiteralPath "$PSScriptRoot\$script" -Destination "$upgradeFolder\scripts"
    }
    Copy-Registry export
    Export-ScheduledTask -TaskName 'Aeos agent' | Set-Content -LiteralPath "$upgradeFolder\agent.xml" -Encoding Unicode
    foreach ($name in $shellTasks) {
        if (Get-ScheduledTask -TaskName $name -ErrorAction SilentlyContinue) {
            Export-ScheduledTask -TaskName $name | Set-Content -LiteralPath "$upgradeFolder\$name.xml" -Encoding Unicode
        }
    }
}

function Get-UpgradeState {
    if (Test-Path -LiteralPath "$upgradeFolder\state.txt") { (Get-Content -LiteralPath "$upgradeFolder\state.txt" -Raw).Trim() }
}

<#
.SYNOPSIS
Writes files and scheduled tasks to the disk now. Windows can otherwise lose the last minute or so of
changes if the PC loses power, including the backup or the recovery task.
#>
function Save-ToDisk {
    try {
        # Scheduled tasks are in the same registry file as this key. .NET only writes that file out after
        # a change made through the same object, so set a value to what it already is.
        $key = [Microsoft.Win32.Registry]::LocalMachine.OpenSubKey($uninstallKey.Substring(5), $true)
        try {
            $key.SetValue('DisplayName', $key.GetValue('DisplayName'))
            $key.Flush()
        } finally { $key.Dispose() }
    } catch { }
    try { Write-VolumeCache -DriveLetter $app[0] } catch { }
}

<#
.SYNOPSIS
Replaces a file recovery depends on. If that fails, the earlier file stays. Move-Item -Force deletes it first.
#>
function Write-UpgradeFile([string]$Path, [string]$Text) {
    [IO.File]::WriteAllText("$Path.tmp", $Text)
    Save-ToDisk
    if ([IO.File]::Exists($Path)) {
        [IO.File]::Replace("$Path.tmp", $Path, [NullString]::Value)
    } else {
        [IO.File]::Move("$Path.tmp", $Path)
    }
    Save-ToDisk
}

function Set-UpgradeState([ValidateSet('started', 'complete')][string]$State) {
    Write-UpgradeFile "$upgradeFolder\state.txt" $State
}

<#
.SYNOPSIS
Marks the point after which an unfinished upgrade gets undone, at the next sign-in if setup can't do it.
#>
function Start-Upgrade {
    $arguments = "--headless ""$PSHOME\powershell.exe"" -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File ""$upgradeFolder\scripts\setup.ps1"" -Mode UndoUpgrade"
    $account = [Security.Principal.WindowsIdentity]::GetCurrent()
    $task = @{
        TaskName = $recoveryTask
        Action = New-ScheduledTaskAction -Execute "$env:SystemRoot\System32\conhost.exe" -Argument $arguments
        Principal = New-ScheduledTaskPrincipal -UserId $account.User.Value -LogonType Interactive -RunLevel Highest
        Trigger = New-ScheduledTaskTrigger -AtLogOn -User $account.Name
        Settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit ([TimeSpan]::Zero)
    }
    Register-ScheduledTask @task -Force | Out-Null
    Set-Content -LiteralPath "$app\setup.log" -Value 'The upgrade was interrupted.'
    Set-UpgradeState started
    # Beta 8's shell starts the updater again as soon as it stops, so setup could never replace it. Windows
    # can move a running program, and the shell stops trying once it's gone.
    if (Test-Path -LiteralPath "$app\aeos-update.exe") {
        Move-Item -LiteralPath "$app\aeos-update.exe" -Destination "$upgradeFolder\aeos-update.exe"
        # One that's still running would keep setup from deleting the backup later.
        Stop-Updater
    }
}

<#
.SYNOPSIS
Puts the earlier package back. It can run again after an interruption.
#>
function Restore-Package {
    $kept = @(Get-ChildItem -LiteralPath "$upgradeFolder\files" -Force)
    if ('aeos-agent.exe' -notin $kept.Name) { throw 'The backup of the previous version is incomplete' }
    foreach ($item in Get-PackageItems) {
        if ($item.PSIsContainer -or $item.Name -notin $kept.Name) { Remove-Item -LiteralPath $item.FullName -Recurse -Force }
    }
    foreach ($item in $kept) { Copy-Item -LiteralPath $item.FullName -Destination $app -Recurse -Force }
    if (Test-Path -LiteralPath "$upgradeFolder\workspaces.json") {
        Copy-Item -LiteralPath "$upgradeFolder\workspaces.json" -Destination "$app\workspaces-$sid.json" -Force
    }
    Copy-Registry import
    Register-ScheduledTask -TaskName 'Aeos agent' -Xml (Get-Content -LiteralPath "$upgradeFolder\agent.xml" -Raw) -Force | Out-Null
    foreach ($name in $shellTasks) {
        if (Test-Path -LiteralPath "$upgradeFolder\$name.xml") {
            Register-ScheduledTask -TaskName $name -Xml (Get-Content -LiteralPath "$upgradeFolder\$name.xml" -Raw) -Force | Out-Null
        } else { Remove-OwnTasks $name }
    }
}

function Remove-UpgradeBackup {
    if (Test-Path -LiteralPath $upgradeFolder) { Save-ToDisk }
    # The recovery task can be running this, so it goes only once nothing is left to undo.
    if (Test-Path -LiteralPath "$upgradeFolder\state.txt") { Remove-Item -LiteralPath "$upgradeFolder\state.txt" }
    Remove-OwnTasks $recoveryTask
    if (Test-Path -LiteralPath $upgradeFolder) { Remove-Item -LiteralPath $upgradeFolder -Recurse -Force }
}
