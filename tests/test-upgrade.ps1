# Runs the real upgrade and rollback functions in temporary folders, with stand-ins for Windows tasks,
# waku, the agent, and the registry. Then it stops both at every change they make and recovers. The stand-ins
# change $world without a scope, because $script: means setup.ps1 while that runs.
$ErrorActionPreference = 'Stop'
$source = "$(Split-Path $PSScriptRoot)\installer"
foreach ($file in 'receipt.ps1', 'user.ps1', 'setup.ps1', 'upgrade.ps1') {
    $parseErrors = $null
    $script = [System.Management.Automation.Language.Parser]::ParseFile("$source\$file", [ref]$null, [ref]$parseErrors)
    if ($parseErrors) { throw ($parseErrors | Out-String) }
    foreach ($definition in $script.FindAll({ $args[0] -is [System.Management.Automation.Language.FunctionDefinitionAst] }, $false)) {
        . ([scriptblock]::Create($definition.Extent.Text.Replace('$PSScriptRoot', '$source')))
    }
}

$root = Join-Path ([IO.Path]::GetTempPath()) ([IO.Path]::GetRandomFileName())
$app = "$root\aeos"
$upgradeFolder = "$app\upgrade"
$sid = 'S-1'
$agent = 'Aeos agent'
$setup = 'Aeos user setup'
$recoveryTask = 'Aeos recovery'
$shellTasks = 'Aeos shell', 'Aeos desktop'
$log = "$app\setup.log"
$userLog = "$root\local\aeos\setup.log"
$installId = 'test'
$folder = "$root\local\aeos"
$config = "$root\local\Programs\aeos"
$staged = "$config-$installId.new"
$previous = "$config-$installId.old"
$userBackup = "$folder\upgrade-$installId"
$settings = "$folder\settings.json"
$receipt = "$folder\installation.json"
$startupTasks = 'waku', 'waku keys'
$aliases = "$root\aliases"
$utf8 = [Text.UTF8Encoding]::new($false)
$Mode = 'Upgrade'
$Clean = $Rollback = $ImportSettings = $false
$Changes = $Restore = $UpdateChannel = $UpdateFrequency = ''
# Changes the settings, so a rollback has something to restore.
$UpdateMode = 'download'

function Write-File([string]$Path, [string]$Text) {
    [IO.Directory]::CreateDirectory((Split-Path $Path)) | Out-Null
    [IO.File]::WriteAllText($Path, $Text)
}

# Every change goes through one of these. Once $stopAt is reached, all of them fail, as if the PC lost power.
$changeCount = $stopAt = 0
function Use-Change([string]$Name) {
    $script:changeCount++
    if ($stopAt -and $script:changeCount -ge $stopAt) { throw "stopped at $Name" }
}
foreach ($name in 'Copy-Item', 'Move-Item', 'Remove-Item', 'New-Item', 'Set-Content', 'Add-Content') {
    $module = 'Microsoft.PowerShell.Management'
    Set-Item "function:$name" ([scriptblock]::Create("
        Use-Change '$name'
        if (`$MyInvocation.ExpectingInput) { `$input | $module\$name @args } else { $module\$name @args }
    "))
}
$realWrite = ${function:Write-ToDisk}
$written = [Collections.Generic.List[string]]::new()
function Write-ToDisk([string]$Path, [byte[]]$Bytes) {
    Use-Change "write $(Split-Path $Path -Leaf)"
    & $realWrite $Path $Bytes
    $written.Add($Path)
}
$writeUpgradeFile = ${function:Write-UpgradeFile}
function Write-UpgradeFile([string]$Path, [string]$Text) {
    Use-Change "save $(Split-Path $Path -Leaf)"
    & $writeUpgradeFile $Path $Text
    Use-Change "saved $(Split-Path $Path -Leaf)"
}
$saveSettings = ${function:Save-Settings}
function Save-Settings([string]$Text) {
    Use-Change 'save settings.json'
    & $saveSettings $Text
}
function Start-Sleep { }
function Get-Process($Name) { if ($Name -contains 'aeos-agent' -and $world.agent) { 'running' } }
function Wait-Process { }
# Stands in for Task Scheduler's COM interface. Its real errors for missing tasks have this type.
class TaskFolder {
    [hashtable]$Commands
    TaskFolder([hashtable]$Commands) { $this.Commands = $Commands }
    [void] Connect() { }
    [object] GetFolder([string]$Path) { return $this }
    [object] GetTask([string]$Name) {
        if (!$this.Commands.ContainsKey($Name)) { throw [IO.FileNotFoundException]::new($Name) }
        return @{Definition = @{Actions = [Collections.ArrayList]@($null, @{Path = $this.Commands[$Name]})}}
    }
}
function New-Object($ComObject) { [TaskFolder]::new($world.tasks) }
function Get-ScheduledTask($TaskName) {
    foreach ($name in $TaskName) {
        if ($world.tasks.ContainsKey($name)) {
            $running = switch ($name) { $agent { $world.agent } 'waku' { $world.shell } 'Aeos shell' { $world.supervisor } }
            [pscustomobject]@{TaskName = $name; State = $(if ($running) { 'Running' } else { 'Ready' }); Actions = [pscustomobject]@{Arguments = $world.tasks[$name]}; Triggers = @(); Settings = [pscustomobject]@{RestartCount = 0; RestartInterval = ''}}
        }
    }
}
function Show-Step { }
function Save-ToDisk { }
function Export-ScheduledTask($TaskName) { $world.tasks[$TaskName] }
function New-ScheduledTaskAction($Execute, $Argument) { if ($Argument) { $Argument } else { $Execute } }
function New-ScheduledTaskPrincipal { }
function New-ScheduledTaskTrigger { [pscustomobject]@{Delay = ''} }
function New-ScheduledTaskSettingsSet { }
function Register-ScheduledTask($TaskName, $Xml, $Action, $Principal, $Trigger, $Settings, [switch]$Force) {
    if ($world.tasks.ContainsKey($TaskName) -and !$Force) { throw "$TaskName already exists" }
    Use-Change "register $TaskName"
    $world.tasks[$TaskName] = if ($Xml) { $Xml.Trim() } else { $Action }
}
function Set-ScheduledTask($InputObject) {
    Use-Change "set $($InputObject.TaskName)"
    $world.tasks[$InputObject.TaskName] += ' without triggers'
}
function Unregister-ScheduledTask($TaskName, $TaskPath, $Confirm) {
    Use-Change "unregister $TaskName"
    $world.tasks.Remove($TaskName)
}
function Start-ScheduledTask($TaskName) {
    Use-Change "start $TaskName"
    if ($TaskName -eq $agent) { $world.agent = [IO.File]::ReadAllText("$app\aeos-agent.exe") }
    if ($TaskName -eq 'Aeos shell') { $world.supervisor = [IO.File]::ReadAllText("$app\aeos-shell.exe") }
    if ($TaskName -eq 'waku' -and !$world.shell -and (Test-Path -LiteralPath "$config\shell.qml")) { $world.shell = [IO.File]::ReadAllText("$config\shell.qml") }
}
function Stop-ScheduledTask($TaskName) {
    Use-Change "stop $TaskName"
    if ($TaskName -eq $agent) { $world.agent = $null }
}
function Get-AppxPackage { @{Version = $world.waku; PackageFullName = "waku_$($world.waku)"} }
function Add-AppxPackage($Path, [switch]$ForceUpdateFromAnyVersion, [switch]$ForceApplicationShutdown) {
    Use-Change 'install waku'
    if (!$world.hung) { $world.shell = $null }
    $world.waku = [IO.File]::ReadAllText($Path)
}
function Get-CimInstance { if ($world.shell) { @{CommandLine = "waku.exe --config-home $config"; ProcessId = 1} } }
function Stop-Process($Id, $Name, [switch]$Force) {
    if ($Id) { $world.shell = $null }
    if ($Name -eq 'aeos-shell') { $world.supervisor = $null }
    if ($Name -eq 'aeos-update') { $world.updaterStoppedAfterMove = !(Test-Path -LiteralPath "$app\aeos-update.exe") }
}
function reg.exe($Verb, $Key, $File) {
    $global:LASTEXITCODE = 0
    if ($Verb -eq 'export') { [IO.File]::WriteAllText($File, $world.entry) }
    if ($Verb -eq 'import') { Use-Change 'import'; $world.entry = [IO.File]::ReadAllText($Key) }
}
# The supervisor starts the agent and the shell.
function Invoke-Supervisor([string]$Command) {
    $world.commands.Add($Command)
    if ($world.isBlocked) { throw 'blocked' }
    foreach ($name in 'Aeos shell', $agent, 'waku') { Start-ScheduledTask $name }
    $world.shell -notmatch 'broken'
}
$aeosctl = {
    $global:LASTEXITCODE = 0
    if ($args[0] -ne 'status') { return '{"ok":true}' }
    $script:checks++
    $agentStatus = if ($world.agent) { @{running = $true; build = $world.agent} } else { @{running = $false} }
    @{agent = $agentStatus} | ConvertTo-Json
}
$client = {
    $global:LASTEXITCODE = 0
    if ('startup' -in $args) {
        Use-Change "startup $($args -join ' ')"
        if ('disable' -in $args) { $startupTasks | ForEach-Object { $world.tasks.Remove($_) } }
        else { $world.tasks['waku'] = "--config-home $config --version $version" }
    } elseif ('quit' -in $args) {
        if (!$world.hung) { $world.shell = $null }
    } elseif (!$world.shell) {
        $global:LASTEXITCODE = 2
    } elseif ($world.shell -match 'broken') {
        'running; pid=1; error=shell.qml:1 broken'
    } else {
        'running; pid=1; error=none'
    }
}

# setup.ps1 runs user.ps1 in a task. This runs the same functions here.
function Invoke-UserSetup([string]$Step = 'Upgrade') {
    $Mode = $Step
    $script:version = [IO.File]::ReadAllText("$app\WAKU_VERSION") + '.0'
    $script:state = @{id = $installId; package = $null; font = $false; shell = $false; startup = $false}
    $warnings = @(switch ($Step) {
        'Upgrade' { Update-Shell }
        'FinishUpgrade' { Complete-Shell }
        'Choice' { Invoke-Choice }
        'UndoUpgrade' { Undo-Shell }
    })
    if ($Step -ne 'Upgrade' -and $warnings) {
        Set-Content -LiteralPath $userLog -Value $warnings
        return 2
    }
    0
}

function Start-SignInTasks {
    foreach ($name in $agent, 'Aeos shell', 'waku') {
        $task = Get-ScheduledTask $name
        if ($task -and $task.State -ne 'Running') { Start-ScheduledTask $name }
    }
}

function Get-Package([string]$Name, [string]$Waku) {
    $files = @{
        'aeos-agent.exe' = $Name; 'aeosctl.exe' = $Name; 'aeos-update.exe' = $Name; 'WAKU_VERSION' = $Waku; 'waku.msix' = "$Waku.0"
        'build.json' = "{`"commit`":`"$Name`"}"; "only-$Name.ps1" = $Name
        'shell\shell.qml' = $Name; 'shell\version.txt' = $Name; "shell\modules\$Name.qml" = $Name
    }
    # Versions through 1.0.0 have no supervisor.
    if ($Name -ne 'old') { $files['aeos-shell.exe'] = $Name }
    $files
}
function Reset-World {
    $script:stopAt = $script:changeCount = 0
    if (Test-Path -LiteralPath $root) { [IO.Directory]::Delete($root, $true) }
    $script:world = @{
        tasks = @{$agent = "$app\aeos-agent.exe old"; 'waku' = "--config-home $config --version old"; 'waku keys' = "--config-home $config"}
        agent = 'old'; shell = 'old'; supervisor = $null; waku = '1.0.0.0'; entry = 'old entry'; hung = $false
        commands = [Collections.Generic.List[string]]::new(); isBlocked = $false
    }
    $files = Get-Package old '1.0.0'
    foreach ($file in $files.Keys) {
        Write-File "$app\$file" $files[$file]
        if ($file -like 'shell\*') { Write-File "$config\$($file.Substring(6))" $files[$file] }
    }
    Write-File "$app\owner.txt" "$sid`r`n$installId"
    foreach ($name in 'changes', 'hidden', 'workspaces') { Write-File "$app\$name-$sid.json" "old $name" }
    Write-File "$config\mine.png" 'mine'
    Write-File "$config\keys.conf" '# Generated by Aeos'
    # The upgrade removes the obsolete setting, so a rollback has to bring it back.
    Write-File $settings '{"keys":{"modifier":"alt","unavailable":["launcher"]}}'
    foreach ($name in 'tasks', 'notes') { Write-File "$folder\$name.json" "{`"$name`":`"mine`"}" }
    Write-File $receipt '{"id":"test","shell":true,"startup":true,"font":false,"package":"waku_1.0.0.0"}'
}

# The steps of prepare.ps1, the installer, and setup.ps1, in order.
function Invoke-Prepare {
    New-UpgradeBackup
    $shipped = Get-ChildItem -LiteralPath "$app\shell" -Recurse -File | ForEach-Object { "$((Get-FileHash $_.FullName).Hash) $($_.FullName.Substring("$app\shell\".Length))" }
    [IO.File]::AppendAllLines("$app\shell-files.txt", [string[]]$shipped)
    Stop-Agent
    Copy-Item -LiteralPath "$app\workspaces-$sid.json" -Destination "$upgradeFolder\workspaces.json"
    Start-Upgrade
}
$newWaku = '2.0.0'
function Install-Package([string]$Name) {
    Remove-Item -LiteralPath "$app\shell" -Recurse
    $files = Get-Package $Name $newWaku
    foreach ($file in $files.Keys) { Use-Change "install $file"; Write-File "$app\$file" $files[$file] }
    $world.entry = 'new entry'
}
function Invoke-Upgrade([string]$Name = 'new', [switch]$StopAfterStartup) {
    Invoke-Prepare
    Install-Package $Name
    Register-ScheduledTask -TaskName $agent -Action "$app\aeos-agent.exe" -Force
    Register-ShellTasks
    Start-Agent
    # Records the new agent writes. A rollback keeps them, except the workspaces from before the upgrade.
    Write-File "$app\changes-$sid.json" 'new changes'
    Write-File "$app\workspaces-$sid.json" 'gathered'
    Invoke-UserSetup | Out-Null
    Start-Supervisor
    [IO.File]::Delete("$app\shell-files.txt")
    [IO.File]::Delete($log)
    Confirm-Upgrade
    if ($StopAfterStartup) { return }
    Complete-Upgrade -FromWizard | Out-Null
}

function Get-World {
    $files = foreach ($file in Get-ChildItem -LiteralPath $root -Recurse -File -Force) {
        $name = $file.FullName.Substring($root.Length + 1)
        if ($name -notmatch 'setup\.log$|changes-S-1|hidden-S-1') { "$name=$([IO.File]::ReadAllText($file.FullName).Trim())" }
    }
    $tasks = $world.tasks.Keys | Sort-Object | ForEach-Object { "task $_=$($world.tasks[$_])" }
    (@($files | Sort-Object) + $tasks + @("agent=$($world.agent)", "shell=$($world.shell)", "supervisor=$($world.supervisor)", "waku=$($world.waku)", "entry=$($world.entry)")) -join "`n"
}
function Assert-World([string]$Expected, [string]$Message) {
    $actual = Get-World
    if ($actual -ceq $Expected) { return }
    $difference = Compare-Object ($Expected -split "`n") ($actual -split "`n") | ForEach-Object { "$($_.SideIndicator) $($_.InputObject)" }
    throw "$Message`n$($difference -join "`n")"
}

try {
    Reset-World
    $old = Get-World
    Invoke-Upgrade
    $new = Get-World
    $total = $changeCount
    if ($new -notmatch 'task Aeos shell=.*\\aeos-shell\.exe' -or $new -notmatch 'task Aeos desktop=.*\\explorer\.exe') { throw "Expected the upgrade to add the supervisor's tasks:`n$new" }
    if ($new -match 'old\.qml|aeos-test|shell-backup|state\.txt|Aeos recovery|keys\.conf|version old' -or $new -notmatch 'mine\.png=mine' -or $new -notmatch 'waku=2\.0\.0\.0') { throw "Unexpected upgrade result:`n$new" }

    # Replacing waku stops the old shell too. Without that, setup has to stop it.
    Reset-World
    $newWaku = '1.0.0'
    Invoke-Upgrade
    $newWaku = '2.0.0'
    if ($world.shell -ne 'new' -or $world.waku -ne '1.0.0.0') { throw "Expected the new shell with the same waku. Got $($world.shell)." }

    # The ready file says the other copies are on the disk.
    Reset-World
    $written.Clear()
    Save-UserState
    $copies = @(Get-ChildItem -LiteralPath $userBackup | ForEach-Object { $_.FullName })
    if ($copies.Count -ne 5 -or ($copies | Where-Object { $_ -notin $written }) -or $written[-1] -ne "$userBackup\ready") {
        throw "Expected the whole backup on the disk, then its ready file. Got $($written -join ', ')."
    }

    # Beta 8's shell starts the updater again whenever setup stops it, so setup has to replace it while it runs.
    Reset-World
    Copy-Item "$env:SystemRoot\System32\PING.EXE" "$app\aeos-update.exe"
    $running = Start-Process "$app\aeos-update.exe" '-n 60 127.0.0.1' -WindowStyle Hidden -PassThru
    try {
        Invoke-Prepare
        try { Write-File "$app\aeos-update.exe" 'new' } catch { throw "Expected setup to replace a running updater. Got $($_.Exception.Message)" }
        if ($running.HasExited) { throw 'Expected the updater to still run' }
        if (!$world.updaterStoppedAfterMove) { throw 'Expected setup to stop the updater after moving it' }
    } finally {
        $running.Kill()
        $running.WaitForExit()
    }

    # A shell that shows an error or stops answering, and an agent that setup couldn't replace.
    foreach ($failure in 'broken shell', 'hung', 'old agent') {
        Reset-World
        $name = if ($failure -eq 'broken shell') { 'broken' } else { 'new' }
        $realStart = ${function:Start-ScheduledTask}
        function Start-ScheduledTask($TaskName) {
            & $realStart $TaskName
            if ($failure -eq 'hung' -and $TaskName -eq 'waku' -and $world.shell -eq 'new') { $world.shell = 'broken'; $world.hung = $true }
            if ($failure -eq 'old agent' -and $world.agent) { $world.agent = 'old' }
        }
        $checks = 0
        $problem = try { Invoke-Upgrade $name; 'none' } catch { $_.Exception.Message }
        if ($failure -eq 'broken shell' -and $checks -gt 3) { throw "Expected a repeated shell error to end the wait. Checked $checks times." }
        if ($problem -notmatch 'shell reported an error|previous agent') { throw "Expected the upgrade to fail with a $failure. Got $problem." }
        $result = Undo-Upgrade
        ${function:Start-ScheduledTask} = $realStart
        if ($result -ne 0) { throw "Expected the previous version to start after a $failure" }
        Assert-World $old "Expected the previous version after a $failure"
        if ([IO.File]::ReadAllText($log) -notmatch 'restored Aeos old') { throw 'Expected the log to name the restored version' }
        if ([IO.File]::ReadAllText("$app\changes-$sid.json") -ne 'new changes') { throw 'Expected the record of Windows changes to stay current' }
    }

    # Going back to a version with a supervisor restores that version's tasks and starts it through the supervisor.
    Reset-World
    Invoke-Upgrade earlier
    foreach ($name in $shellTasks) { $world.tasks[$name] += ' earlier' }
    $earlier = Get-World
    $world.commands.Clear()
    $problem = try { Invoke-Upgrade broken; 'none' } catch { $_.Exception.Message }
    if ($problem -notmatch 'shell reported an error') { throw "Expected the upgrade to fail. Got $problem." }
    if ((Undo-Upgrade) -ne 0) { throw 'Expected the earlier version to start' }
    Assert-World $earlier 'Expected the earlier version and its tasks'
    if ($world.commands -join ',' -ne 'start,start') { throw "Expected the supervisor to start each version. Got $($world.commands)." }

    # Windows can refuse to run the restored supervisor. The rollback still finishes and says so.
    try { Invoke-Upgrade broken } catch { }
    $world.isBlocked = $true
    if ((Undo-Upgrade) -ne 2) { throw 'Expected the rollback to say that Aeos did not start' }
    if ((Test-Path $upgradeFolder) -or $world.tasks.ContainsKey($recoveryTask)) { throw 'Expected a finished rollback' }

    # Another program can hold the new state file open, so Windows can't rename it.
    Reset-World
    $held = $null
    $saveToDisk = ${function:Save-ToDisk}
    function Save-ToDisk {
        if ($held) { return }
        $file = Get-ChildItem -Path "$upgradeFolder\state*.tmp" -ErrorAction SilentlyContinue
        if ($file -and [IO.File]::ReadAllText($file.FullName) -eq 'complete') { $script:held = [IO.File]::Open($file.FullName, 'Open', 'Read', 'ReadWrite') }
    }
    try { $problem = try { Invoke-Upgrade; 'none' } catch { $_.Exception.Message } } finally {
        ${function:Save-ToDisk} = $saveToDisk
        if ($held) { $held.Dispose() }
    }
    if (!$held -or $problem -eq 'none') { throw 'Expected the upgrade to stop when it cannot save its state' }
    if ((Undo-Upgrade) -ne 0) { throw 'Expected the previous version to start after a locked state file' }
    Assert-World $old 'Expected the previous version after a locked state file'
    Write-File $settings '{"keys":{"modifier":"ctrl + alt"}}'
    Invoke-Upgrade
    if ([IO.File]::ReadAllText($settings) -notmatch 'ctrl \+ alt') { throw 'Expected the next upgrade to keep the current settings' }

    # The previous shell can still save a preference while setup copies the new one.
    Reset-World
    $newShell = ${function:New-Shell}
    function New-Shell {
        & $newShell
        if ($world.shell) { Write-File $settings '{"keys":{"modifier":"ctrl + alt"}}' }
    }
    $problem = try { Invoke-Upgrade broken; 'none' } catch { $_.Exception.Message } finally { ${function:New-Shell} = $newShell }
    if ($problem -notmatch 'shell reported an error') { throw "Expected the upgrade to fail. Got $problem." }
    if ((Undo-Upgrade) -ne 0) { throw 'Expected the previous version to start' }
    if ([IO.File]::ReadAllText($settings) -ne '{"keys":{"modifier":"ctrl + alt"}}') { throw 'Expected a rollback to keep a preference saved during the upgrade' }

    # Setup can't stop a shell that was already hung, so the rollback has to restart it.
    Reset-World
    $world.shell = 'broken'
    $world.hung = $true
    $problem = try { Invoke-Upgrade; 'none' } catch { $_.Exception.Message }
    if ($problem -ne 'The shell did not quit') { throw "Expected a hung shell to stop the upgrade. Got $problem." }
    if ((Undo-Upgrade) -ne 0) { throw 'Expected the previous version to start after a hung shell' }
    Assert-World $old 'Expected the previous version after a hung shell'
    'Failed upgrade checks passed.'

    # Power loss at every change during an upgrade.
    $undone = $finished = 0
    for ($point = 1; $point -le $total; $point++) {
        Reset-World
        $stopAt = $point
        $stopped = try { Invoke-Upgrade; 'nowhere' } catch { $_.Exception.Message }
        # Signing in again starts the old or new agent and shell, whichever is there.
        $world.agent = $world.shell = $world.supervisor = $null
        $stopAt = 0
        $isComplete = (Get-UpgradeState) -eq 'complete'
        $needsUndo = [bool](Get-UpgradeState)
        if ($world.tasks.ContainsKey($recoveryTask) -or $needsUndo) { Undo-Upgrade | Out-Null } else {
            Remove-UpgradeBackup
            [IO.File]::Delete("$app\shell-files.txt")
        }
        Start-SignInTasks
        if ($isComplete -or $point -ge $total - 1 -and (Get-World) -ceq $new) { $finished++; Assert-World $new "Expected the new version after change $point, $stopped" }
        else {
            [IO.File]::Delete("$app\shell-files.txt")
            $undone++
            Assert-World $old "Expected the previous version after change $point, $stopped"
        }
    }
    if ($undone -lt 30 -or !$finished) { throw "Expected both outcomes. Undone $undone, finished $finished." }
    "Interrupted upgrade checks passed at $total points."

    # Power loss at every change during a rollback, after the longest possible upgrade.
    function Wait-Healthy { if (!$script:undoing) { throw 'unhealthy' } }
    $points = 0
    do {
        $points++
        Reset-World
        $undoing = $false
        try { Invoke-Upgrade } catch { }
        $undoing = $true
        $changeCount = 0
        $stopAt = $points
        $stopped = try { Undo-Upgrade | Out-Null; $null } catch { $_.Exception.Message }
        $stopAt = 0
        if ($stopped) {
            $world.agent = $world.shell = $world.supervisor = $null
            if (Get-UpgradeState) { Undo-Upgrade | Out-Null } else { Remove-UpgradeBackup }
            Start-SignInTasks
        }
        Assert-World $old "Expected the previous version after stopping the rollback at change $points, $stopped"
    } while ($stopped)
    if ($points -lt 20) { throw "Expected more rollback steps than $points" }
    "Interrupted rollback checks passed at $points points."

    # The recovery task gets only -Mode UndoUpgrade. The wizard's variables go out of scope.
    function Start-CleanUpgrade([int]$StopAt, [switch]$Finish) {
        Reset-World
        $Modifier = 'Win'
        $Font = 'Iosevka NF'
        $Layout = 'mainStack'
        $Theme = 'dustveil'
        $Clean = $EnableSystemProtection = $true
        $Changes = 'recall,wallpaper-sync,lock-screen-sync,overview-key,copilot-app'
        $Restore = 'paint-ai'
        $script:actions = [Collections.Generic.List[string]]::new()
        $script:prompts = [Collections.Generic.List[string]]::new()
        $script:accept = $true
        $script:stopBefore = $script:stopAfter = ''
        Invoke-Upgrade -StopAfterStartup:(!$Finish)
        if (!$Finish) { $actions.Clear() }
    }
    $aeosctl = {
        $global:LASTEXITCODE = 0
        $entries = foreach ($name in 'recall','copilot-app','overview-key') {
            @{change=$name; confirm=$name -ne 'overview-key'; applied="apply $name --confirm-removal" -in $actions}
        }
        @{ok=$true; changes=$entries} | ConvertTo-Json
    }
    & {
        function Get-AgentSettings { @{changes = @(@{change = 'recall'; unavailable = $reason}, @{change = 'copilot-app'; applied = $true})} }
        foreach ($reason in 'Not installed', 'Could not check. Try again.') {
            $left = @(Get-PendingRemovals 'remove recall', 'remove copilot-app') -join ','
            if ($left -ne "$(if ($reason -ne 'Not installed') { 'remove recall' })") { throw "Expected only a finished removal to go when Recall is '$reason'. Got $left." }
        }
    }
    function Get-AgentSettings { & $aeosctl config --json | ConvertFrom-Json }
    function Confirm-Removals($Pending) { $prompts.Add($Pending -join ','); $accept }
    function Approve-Changes { }
    function Invoke-Agent {
        $action = $args -join ' '
        if ($action -eq $failAction) { throw 'choice failed' }
        Use-Change $action
        $actions.Add($action)
    }
    $runChoice = (Get-Command Invoke-UpgradeChoice).ScriptBlock
    function Invoke-UpgradeChoice($Action) {
        if ($Action -eq $stopBefore) { throw 'interrupted' }
        $result = & $runChoice $Action
        if ($Action -eq $stopAfter) { throw 'interrupted' }
        $result
    }
    $expected = 'revert shortcuts,revert paint-ai,enable-system-protection,apply overview-key'
    $removed = 'apply recall --confirm-removal,apply copilot-app --confirm-removal'
    foreach ($step in 'cleanup','restore paint-ai','protect','apply lock-screen-sync','apply wallpaper-sync','apply overview-key','remove recall','remove copilot-app') {
        Start-CleanUpgrade
        if ([IO.File]::ReadAllText($settings) -match 'Sync') { throw 'Expected sync to wait until the upgrade is complete' }
        $stopBefore = $step
        $stopped = try { Complete-Upgrade -FromWizard } catch { $_.Exception.Message }
        if ($stopped -ne 'interrupted') { throw "Expected to stop before $step. Got $stopped" }
        $stopBefore = ''
        if ((Undo-Upgrade) -ne 0 -or (Get-UpgradeState)) { throw "Did not finish after $step" }
        $wanted = if ($step -eq 'remove copilot-app') { 'remove copilot-app' } else { 'remove recall,remove copilot-app' }
        if (($prompts -join ';') -ne $wanted -or ($actions -join ',') -ne "$expected,$removed") {
            throw "Incorrect recovery at $step. Prompts $prompts. Actions $actions"
        }
        $look = ([IO.File]::ReadAllText($settings) | ConvertFrom-Json).look
        if (!$look.wallpaperSync -or !$look.lockScreenSync) { throw "Lost a sync option at $step" }
    }
    Start-CleanUpgrade
    $stopAfter = 'remove recall'
    $stopped = try { Undo-Upgrade } catch { $_.Exception.Message }
    if ($stopped -ne 'interrupted') { throw "Expected a second interruption. Got $stopped" }
    $stopAfter = ''
    $accept = $false
    if ((Undo-Upgrade) -ne 0 -or ($actions -join ',') -ne "$expected,apply recall --confirm-removal" -or
        ($prompts -join ';') -ne 'remove recall,remove copilot-app;remove copilot-app' -or (Get-UpgradeState)) {
        throw "Replayed or forgot a removal. Prompts $prompts. Actions $actions"
    }
    Start-CleanUpgrade
    $failAction = 'apply overview-key'
    if ((Complete-Upgrade -FromWizard) -ne 2 -or (Get-UpgradeState) -or $prompts.Count -or
        (Get-Content $log -Raw) -notmatch 'choice failed' -or ($actions -join ',') -notlike "*$removed") {
        throw 'A failed optional change must report the error and allow the other choices to finish'
    }
    $failAction = ''

    # Power loss at every change since the startup check. Before it, a clean upgrade makes the changes tested above.
    Start-CleanUpgrade -Finish
    $new = Get-World
    $total = $changeCount
    $undone = $finished = 0
    for ($point = $total; ; $point--) {
        $stopped = try { Start-CleanUpgrade $point -Finish; 'nowhere' } catch { $_.Exception.Message }
        $phase = Get-UpgradeState
        if ($phase -eq 'started' -and [IO.File]::ReadAllText($settings) -match 'Sync') { throw "Enabled sync before change $point" }
        if ($phase -eq 'started' -and !(Test-Path "$upgradeFolder\choices.json")) { break }
        $world.agent = $world.shell = $world.supervisor = $null
        if ($phase -or $world.tasks.ContainsKey($recoveryTask)) { Undo-Upgrade | Out-Null } else { Remove-UpgradeBackup }
        Start-SignInTasks
        $made = @($actions | Where-Object { $_ -ne 'reload' })
        if ($phase -eq 'started') {
            $undone++
            [IO.File]::Delete("$app\shell-files.txt")
            Assert-World $old "Expected the previous version after change $point, $stopped"
            if ($made) { throw "Expected no choices before the upgrade is complete. Got $made" }
            continue
        }
        $finished++
        Assert-World $new "Expected the new version after change $point, $stopped"
        if (($made | Select-Object -Unique) -join ',' -ne "$expected,$removed") { throw "Lost a choice at change $point, $stopped. Got $($made -join ',')" }
        if (@($made -like '*--confirm-removal').Count -ne 2) { throw "Repeated a removal at change $point, $stopped. Got $($made -join ',')" }
    }
    if (!$undone -or $finished -lt 20) { throw "Expected both outcomes. Undone $undone, finished $finished." }
    "Clean upgrade recovery checks passed at $($undone + $finished) points."

    # The rest runs setup.ps1 itself, to cover its checks and their order.
    $savedEnvironment = $env:ProgramFiles, $env:LOCALAPPDATA, $env:PSModulePath
    $sid = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
    $userRuns = [Collections.Generic.List[string]]::new()
    function Get-ScheduledTaskInfo { @{LastRunTime = $userRuns.Count; LastTaskResult = 0} }
    function Write-VolumeCache { }
    $startTask = ${function:Start-ScheduledTask}
    function Start-ScheduledTask($TaskName) {
        if ($TaskName -ne $setup) { & $startTask $TaskName; return }
        if ($world.tasks[$setup] -notmatch ' -Mode (\S+) .* -ResultId (\S+)') { throw 'Unexpected user setup arguments' }
        $userRuns.Add($Matches[1])
        [IO.File]::WriteAllText("$folder\setup-result.txt", "$($Matches[2]) 0")
    }
    function Invoke-Setup([string]$Mode, [string]$From = $app, [switch]$Rollback) {
        # Without the steps it would print here.
        [IO.File]::WriteAllText("$From\setup.ps1", [IO.File]::ReadAllText("$source\setup.ps1").Replace('[Console]::Out.WriteLine($Text)', '').Replace('[Console]::OutputEncoding =', '$null ='))
        [IO.File]::Copy("$source\upgrade.ps1", "$From\upgrade.ps1", $true)
        $userRuns.Clear()
        $global:LASTEXITCODE = 0
        & "$From\setup.ps1" -Mode $Mode -Rollback:$Rollback
        $LASTEXITCODE
    }
    # What the installer has copied by the time it runs setup.ps1 for a new installation.
    function Reset-NewInstallation {
        Reset-World
        foreach ($path in $app, $folder, $config) { [IO.Directory]::Delete($path, $true) }
        $files = Get-Package new '1.0.0'
        foreach ($file in $files.Keys) { Write-File "$app\$file" $files[$file] }
        [IO.Directory]::CreateDirectory($folder) | Out-Null
        $world.tasks.Clear()
        $world.agent = $world.shell = $null
    }
    try {
        $env:ProgramFiles = $root
        $env:LOCALAPPDATA = "$root\local"

        # An interrupted uninstall leaves its task behind. During recovery, uninstall also drops the choices.
        foreach ($isRecovering in $false, $true) {
            if ($isRecovering) { Start-CleanUpgrade } else { Reset-World }
            foreach ($name in 'changes', 'hidden') { Write-File "$app\$name-$sid.json" '{}' }
            $world.tasks[$setup] = "-File `"$app\user.ps1`" -Mode Remove"
            Register-ShellTasks
            if ((Invoke-Setup Remove) -ne 0) { throw "Expected uninstall to finish. Got $([IO.File]::ReadAllText($log))" }
            if ($userRuns -join ',' -ne 'Remove,Finish') { throw "Expected uninstall to run no choices. Got $userRuns" }
            $tasksLeft = @($agent, $setup, $recoveryTask) + $shellTasks | Where-Object { $world.tasks.ContainsKey($_) }
            if ($tasksLeft -or (Test-Path "$app\owner.txt") -or (Test-Path $upgradeFolder)) { throw "Expected uninstall to clean up. Left $tasksLeft" }
        }

        Reset-World
        $world.tasks[$setup] = 'another program'
        if ((Invoke-Setup Remove) -ne 1 -or $userRuns.Count -or $world.tasks[$setup] -ne 'another program' -or
            [IO.File]::ReadAllText($log) -notmatch 'already in use') { throw 'Expected another program''s task to stop uninstall' }

        # Setup, rollback, and uninstall leave another program's tasks alone, whatever their names.
        $unrelated = 'C:\Tools\backup.exe --nightly'
        foreach ($name in @($agent) + $shellTasks + $recoveryTask) {
            Reset-NewInstallation
            $world.tasks[$name] = $unrelated
            if ((Invoke-Setup Install) -ne 1 -or [IO.File]::ReadAllText($log) -notmatch 'Another program has') { throw "Expected another program's $name to stop setup" }
            if ((Invoke-Setup Remove -Rollback) -ne 0) { throw "Expected the rollback to finish. Got $([IO.File]::ReadAllText($log))" }
            if (($world.tasks.Keys -join ',') -ne $name -or $world.tasks[$name] -ne $unrelated) { throw "Expected only another program's $name. Got $($world.tasks.Keys)." }
            if ($name -eq $agent) { continue }

            Reset-World
            foreach ($record in 'changes', 'hidden') { Write-File "$app\$record-$sid.json" '{}' }
            Register-ShellTasks
            $world.tasks[$name] = $unrelated
            if ((Invoke-Setup Remove) -ne 0) { throw "Expected uninstall to finish. Got $([IO.File]::ReadAllText($log))" }
            $left = $world.tasks.Keys | Where-Object { $_ -notin $startupTasks }
            if ("$left" -ne $name -or $world.tasks[$name] -ne $unrelated) { throw "Expected uninstall to leave only another program's $name. Got $left." }
        }

        # Registration can stop at any task, or before setup records who owns the installation.
        $registerTask = ${function:Register-ScheduledTask}
        $setContent = ${function:Set-Content}
        foreach ($failure in @($agent) + $shellTasks + 'owner.txt') {
            Reset-NewInstallation
            if ($failure -eq 'owner.txt') {
                function Set-Content($LiteralPath, $Value) { if ($LiteralPath -like '*owner.txt') { throw 'denied' }; & $setContent -LiteralPath $LiteralPath -Value $Value }
            } else {
                function Register-ScheduledTask($TaskName, $Action, $Principal, $Trigger, $Settings, [switch]$Force) {
                    if ($TaskName -eq $failure) { throw 'denied' }
                    & $registerTask -TaskName $TaskName -Action $Action -Force:$Force
                }
            }
            $code = Invoke-Setup Install
            ${function:Register-ScheduledTask} = $registerTask
            ${function:Set-Content} = $setContent
            if ($code -ne 1 -or $userRuns.Count) { throw "Expected setup to stop at $failure. Got $code, $userRuns." }
            if ((Invoke-Setup Remove -Rollback) -ne 0 -or $world.tasks.Count) { throw "Expected no tasks after failing at $failure. Left $($world.tasks.Keys)." }
        }

        # A power loss leaves no time for a rollback, so the next installation replaces what's left. Its rollback
        # needs the earlier preferences until the supervisor runs.
        $startAny = ${function:Start-ScheduledTask}
        foreach ($hasPreferences in $true, $false) {
            Reset-NewInstallation
            Register-ScheduledTask -TaskName $agent -Action "$app\aeos-agent.exe" -Force
            function Start-ScheduledTask($TaskName) {
                & $startAny $TaskName
                # user.ps1 writes these.
                if ($TaskName -ne $setup -or $userRuns[-1] -ne 'Prepare') { return }
                $id = [IO.File]::ReadAllLines("$app\owner.txt")[1]
                Write-File "$folder\settings-$id.bak$(if (!$hasPreferences) { '.absent' })" 'earlier settings'
                Write-File "$folder\kept-changes.json" '["animations"]'
            }
            $startSupervisor = ${function:Start-ScheduledTask}
            function Start-ScheduledTask($TaskName) { if ($TaskName -eq 'Aeos shell') { throw 'denied' }; & $startSupervisor $TaskName }
            if ((Invoke-Setup Install) -ne 1 -or $userRuns -join ',' -ne 'Prepare,Install') { throw "Expected setup to stop at the supervisor. Got $userRuns." }
            $saved = @(Get-ChildItem -LiteralPath $folder -File | Where-Object Name -Match '\.bak(\.absent)?$|^kept-changes')
            if ($saved.Count -ne 2) { throw "Expected the rollback to find the earlier preferences. Got $($saved.Name)." }

            [IO.File]::Delete("$app\owner.txt")
            $saved | ForEach-Object { [IO.File]::Delete($_.FullName) }
            ${function:Start-ScheduledTask} = $startSupervisor
            $code = Invoke-Setup Install
            ${function:Start-ScheduledTask} = $startAny
            if ($code -ne 0 -or !$world.supervisor) { throw "Expected the installation to finish. Got $code, $([IO.File]::ReadAllText($log))" }
            $saved = @(Get-ChildItem -LiteralPath $folder -File | Where-Object Name -Match '\.bak(\.absent)?$|^kept-changes')
            if ($saved) { throw "Expected no copies after the installation. Got $($saved.Name)." }
        }

        # A successful result doesn't let uninstall delete records of changes that are still in effect.
        foreach ($isResuming in $false, $true) {
            Reset-World
            Write-File "$app\hidden-$sid.json" '{}'
            Write-File "$app\changes-$sid.json" '{"automatic-sign-in":{}}'
            if ($isResuming) { Write-File "$app\removed.txt" $installId }
            if ((Invoke-Setup Remove) -ne 1 -or [IO.File]::ReadAllText($log) -notmatch 'automatic-sign-in') { throw 'Expected uninstall to stop while a change is recorded' }
            if (!(Test-Path "$app\changes-$sid.json") -or !(Test-Path "$app\owner.txt") -or !$world.tasks.ContainsKey($agent)) { throw 'Expected Aeos to stay installed' }
            if ($isResuming -ne (Test-Path "$app\removed.txt")) { throw 'Expected the user cleanup to stay unfinished' }
        }

        # Two recoveries, or a recovery and an uninstall, never run together.
        Start-CleanUpgrade
        $choices = [IO.File]::ReadAllText("$upgradeFolder\choices.json")
        $scripts = "$upgradeFolder\scripts"
        $running = [Threading.Mutex]::new($true, "Global\AeosRecovery-$sid")
        try {
            if ((Invoke-Setup UndoUpgrade $scripts) -ne 7) { throw 'Expected a second recovery to wait' }
            if ((Invoke-Setup Remove) -ne 1 -or [IO.File]::ReadAllText($log) -notmatch 'finishing an earlier installation') { throw 'Expected uninstall to wait for recovery' }
        } finally { $running.Dispose() }

        # aeosctl.exe is a stand-in that can't run, like an agent that isn't ready.
        if ((Invoke-Setup UndoUpgrade $scripts) -ne 1 -or [IO.File]::ReadAllText($log) -notmatch 'did not answer') { throw 'Expected recovery to wait for the agent' }
        if ($userRuns.Count -or (Get-UpgradeState) -ne 'complete' -or [IO.File]::ReadAllText("$upgradeFolder\choices.json") -ne $choices) {
            throw 'Expected every choice to stay for the next recovery'
        }
    } finally {
        $env:ProgramFiles, $env:LOCALAPPDATA, $env:PSModulePath = $savedEnvironment
    }
    'Setup recovery order checks passed.'
} finally {
    if ([IO.Directory]::Exists($root)) { [IO.Directory]::Delete($root, $true) }
}
