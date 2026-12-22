# Runs the real upgrade and rollback functions in temporary folders, with stand-ins for Windows tasks,
# waku, the agent, and the registry. Then it stops both at every change they make and recovers.
$ErrorActionPreference = 'Stop'
$source = $PSScriptRoot
foreach ($file in 'receipt.ps1', 'user.ps1', 'setup.ps1', 'upgrade.ps1') {
    $parseErrors = $null
    $script = [System.Management.Automation.Language.Parser]::ParseFile("$source\$file", [ref]$null, [ref]$parseErrors)
    if ($parseErrors) { throw ($parseErrors | Out-String) }
    foreach ($definition in $script.FindAll({ $args[0] -is [System.Management.Automation.Language.FunctionDefinitionAst] }, $false)) {
        . ([scriptblock]::Create($definition.Extent.Text.Replace('$PSScriptRoot', '$source')))
    }
}

$root = Join-Path ([IO.Path]::GetTempPath()) ([IO.Path]::GetRandomFileName())
$app = "$root\app"
$upgradeFolder = "$app\upgrade"
$sid = 'S-1'
$agent = 'Aeos agent'
$setup = 'Aeos user setup'
$recoveryTask = 'Aeos recovery'
$log = "$app\setup.log"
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
$changes = $stopAt = 0
function Use-Change([string]$Name) {
    $script:changes++
    if ($stopAt -and $script:changes -ge $stopAt) { throw "stopped at $Name" }
}
foreach ($name in 'Copy-Item', 'Move-Item', 'Remove-Item', 'New-Item', 'Set-Content', 'Add-Content') {
    $module = 'Microsoft.PowerShell.Management'
    Set-Item "function:$name" ([scriptblock]::Create("
        Use-Change '$name'
        if (`$MyInvocation.ExpectingInput) { `$input | $module\$name @args } else { $module\$name @args }
    "))
}
function Start-Sleep { }
function Get-Process($Name) { if ($Name -contains 'aeos-agent' -and $script:world.agent) { 'running' } }
function Wait-Process { }
function Get-ScheduledTask($TaskName) {
    foreach ($name in $TaskName) {
        if ($script:world.tasks.ContainsKey($name)) {
            $running = switch ($name) { $agent { $script:world.agent } 'waku' { $script:world.shell } }
            [pscustomobject]@{TaskName = $name; State = $(if ($running) { 'Running' } else { 'Ready' }); Actions = [pscustomobject]@{Arguments = $script:world.tasks[$name]}}
        }
    }
}
function Show-Step { }
function Save-ToDisk { }
function Export-ScheduledTask($TaskName) { $script:world.tasks[$TaskName] }
function New-ScheduledTaskAction($Execute, $Argument) { $Argument }
function New-ScheduledTaskPrincipal { }
function New-ScheduledTaskTrigger { }
function New-ScheduledTaskSettingsSet { }
function Register-ScheduledTask($TaskName, $Xml, $Action, $Principal, $Trigger, $Settings, [switch]$Force) {
    Use-Change "register $TaskName"
    $script:world.tasks[$TaskName] = if ($Xml) { $Xml.Trim() } else { $Action }
}
function Unregister-ScheduledTask($TaskName, $Confirm) {
    Use-Change "unregister $TaskName"
    $script:world.tasks.Remove($TaskName)
}
function Start-ScheduledTask($TaskName) {
    Use-Change "start $TaskName"
    if ($TaskName -eq $agent) { $script:world.agent = [IO.File]::ReadAllText("$app\aeos-agent.exe") }
    if ($TaskName -eq 'waku' -and !$script:world.shell -and (Test-Path -LiteralPath "$config\shell.qml")) { $script:world.shell = [IO.File]::ReadAllText("$config\shell.qml") }
}
function Stop-ScheduledTask($TaskName) {
    Use-Change "stop $TaskName"
    if ($TaskName -eq $agent) { $script:world.agent = $null }
}
function Get-AppxPackage { @{Version = $script:world.waku; PackageFullName = "waku_$($script:world.waku)"} }
function Add-AppxPackage($Path, [switch]$ForceUpdateFromAnyVersion, [switch]$ForceApplicationShutdown) {
    Use-Change 'install waku'
    if (!$script:world.hung) { $script:world.shell = $null }
    $script:world.waku = [IO.File]::ReadAllText($Path)
}
function Get-CimInstance { if ($script:world.shell) { @{CommandLine = "waku.exe --config-home $config"; ProcessId = 1} } }
function Stop-Process($Id, $Name, [switch]$Force) { if ($Id) { $script:world.shell = $null } }
function reg.exe($Verb, $Key, $File) {
    $script:LASTEXITCODE = 0
    if ($Verb -eq 'export') { [IO.File]::WriteAllText($File, $script:world.entry) }
    if ($Verb -eq 'import') { Use-Change 'import'; $script:world.entry = [IO.File]::ReadAllText($Key) }
}
$aeosctl = {
    $script:LASTEXITCODE = 0
    if ($args[0] -ne 'status') { return '{"ok":true}' }
    $script:checks++
    $agentStatus = if ($script:world.agent) { @{running = $true; build = $script:world.agent} } else { @{running = $false} }
    @{agent = $agentStatus} | ConvertTo-Json
}
$client = {
    $script:LASTEXITCODE = 0
    if ('startup' -in $args) {
        Use-Change "startup $($args -join ' ')"
        if ('disable' -in $args) { $startupTasks | ForEach-Object { $script:world.tasks.Remove($_) } }
        else { $script:world.tasks['waku'] = "--config-home $config --version $version" }
    } elseif ('quit' -in $args) {
        if (!$script:world.hung) { $script:world.shell = $null }
    } elseif (!$script:world.shell) {
        $script:LASTEXITCODE = 2
    } elseif ($script:world.shell -match 'broken') {
        'running; pid=1; error=shell.qml:1 broken'
    } else {
        'running; pid=1; error=none'
    }
}

# setup.ps1 runs user.ps1 in a task. This runs the same functions here.
function Invoke-UserSetup([string]$Step = 'Upgrade') {
    $script:version = [IO.File]::ReadAllText("$app\WAKU_VERSION") + '.0'
    $script:state = @{id = $installId; package = $null; font = $false; shell = $false; startup = $false}
    $warnings = @(switch ($Step) {
        'Upgrade' { Update-Shell }
        'FinishUpgrade' { Complete-Shell }
        'UndoUpgrade' { Undo-Shell }
    })
    if ($Step -ne 'Upgrade' -and $warnings) { return 2 }
    0
}

function Get-Package([string]$Name, [string]$Waku) {
    @{
        'aeos-agent.exe' = $Name; 'aeosctl.exe' = $Name; 'WAKU_VERSION' = $Waku; 'waku.msix' = "$Waku.0"
        'build.json' = "{`"commit`":`"$Name`"}"; "only-$Name.ps1" = $Name
        'shell\shell.qml' = $Name; 'shell\version.txt' = $Name; "shell\modules\$Name.qml" = $Name
    }
}
function Reset-World {
    $script:stopAt = $script:changes = 0
    if (Test-Path -LiteralPath $root) { [IO.Directory]::Delete($root, $true) }
    $script:world = @{
        tasks = @{$agent = 'old agent task'; 'waku' = "--config-home $config --version old"; 'waku keys' = "--config-home $config"}
        agent = 'old'; shell = 'old'; waku = '1.0.0.0'; entry = 'old entry'; hung = $false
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
function Install-Package([string]$Name) {
    Remove-Item -LiteralPath "$app\shell" -Recurse
    $files = Get-Package $Name '2.0.0'
    foreach ($file in $files.Keys) { Use-Change "install $file"; Write-File "$app\$file" $files[$file] }
    $script:world.entry = 'new entry'
}
function Invoke-Upgrade([string]$Name = 'new') {
    Invoke-Prepare
    Install-Package $Name
    Register-ScheduledTask -TaskName $agent -Action 'new agent task'
    Start-Agent
    # Records the new agent writes. A rollback keeps them, except the workspaces from before the upgrade.
    Write-File "$app\changes-$sid.json" 'new changes'
    Write-File "$app\workspaces-$sid.json" 'gathered'
    Invoke-UserSetup | Out-Null
    [IO.File]::Delete("$app\shell-files.txt")
    [IO.File]::Delete($log)
    Set-UpgradeState complete
    Complete-Upgrade | Out-Null
}

function Get-World {
    $files = foreach ($file in Get-ChildItem -LiteralPath $root -Recurse -File -Force) {
        $name = $file.FullName.Substring($root.Length + 1)
        if ($name -notmatch 'setup\.log$|changes-S-1|hidden-S-1') { "$name=$([IO.File]::ReadAllText($file.FullName).Trim())" }
    }
    $tasks = $world.tasks.Keys | Sort-Object | ForEach-Object { "task $_=$($world.tasks[$_])" }
    (@($files | Sort-Object) + $tasks + @("agent=$($world.agent)", "shell=$($world.shell)", "waku=$($world.waku)", "entry=$($world.entry)")) -join "`n"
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
    $total = $changes
    if ($new -match 'old\.qml|aeos-test|shell-backup|state\.txt|Aeos recovery|keys\.conf|version old' -or $new -notmatch 'mine\.png=mine' -or $new -notmatch 'waku=2\.0\.0\.0') { throw "Unexpected upgrade result:`n$new" }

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
    'Failed upgrade checks passed.'

    # Power loss at every change during an upgrade.
    $undone = $finished = 0
    for ($point = 1; $point -le $total; $point++) {
        Reset-World
        $stopAt = $point
        $stopped = try { Invoke-Upgrade; 'nowhere' } catch { $_.Exception.Message }
        # Signing in again starts the old or new agent and shell, whichever is there.
        $world.agent = $world.shell = $null
        $stopAt = 0
        $isComplete = (Get-UpgradeState) -eq 'complete'
        $needsUndo = [bool](Get-UpgradeState)
        if ($world.tasks.ContainsKey($recoveryTask) -or $needsUndo) { Undo-Upgrade | Out-Null } else {
            Remove-UpgradeBackup
            [IO.File]::Delete("$app\shell-files.txt")
        }
        foreach ($name in $agent, 'waku') { if (!(Get-ScheduledTask $name).State.Equals('Running')) { Start-ScheduledTask $name } }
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
        $changes = 0
        $stopAt = $points
        $stopped = try { Undo-Upgrade | Out-Null; $null } catch { $_.Exception.Message }
        $stopAt = 0
        if ($stopped) {
            $world.agent = $world.shell = $null
            if (Get-UpgradeState) { Undo-Upgrade | Out-Null } else { Remove-UpgradeBackup }
            foreach ($name in $agent, 'waku') { if (!(Get-ScheduledTask $name).State.Equals('Running')) { Start-ScheduledTask $name } }
        }
        Assert-World $old "Expected the previous version after stopping the rollback at change $points, $stopped"
    } while ($stopped)
    if ($points -lt 20) { throw "Expected more rollback steps than $points" }
    "Interrupted rollback checks passed at $points points."
} finally {
    if ([IO.Directory]::Exists($root)) { [IO.Directory]::Delete($root, $true) }
}
