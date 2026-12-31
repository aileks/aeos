$ErrorActionPreference = 'Stop'
# Without the type, a missing error is an empty list, and -notmatch on that is false.
[string]$errorMessage = ''

# Loads functions without running setup.
$app = $installer = $scripts = "$(Split-Path $PSScriptRoot)\installer"
$loadFunctions = {
    param([string[]]$Files)
    foreach ($file in $Files) {
        $parseErrors = $null
        $script = [System.Management.Automation.Language.Parser]::ParseFile(
            (Join-Path $scripts $file), [ref]$null, [ref]$parseErrors
        )
        if ($parseErrors) { throw ($parseErrors | Out-String) }
        foreach ($definition in $script.FindAll({
            param($node)
            $node -is [System.Management.Automation.Language.FunctionDefinitionAst]
        }, $false)) {
            . ([scriptblock]::Create($definition.Extent.Text.Replace('$PSScriptRoot', '$installer')))
        }
    }
}
. $loadFunctions 'setup.ps1','user.ps1','receipt.ps1','..\tools\build.ps1'

$Mode = 'Upgrade'
$Modifier = 'Win'
$UpdateMode = $UpdateChannel = $UpdateFrequency = ''
$Font = 'Iosevka NF'
$KeepWallpaper = $DeleteSettings = $Clean = $Rollback = $ImportSettings = $EnableSystemProtection = $false
$Changes = $Restore = $KeepGroups = ''
$sid = 'test'
$policy = 'test'
$setup = 'test'
$before = [datetime]'2026-01-01'
$run = $before.AddMinutes(1)
$userResult = Join-Path ([IO.Path]::GetTempPath()) ([IO.Path]::GetRandomFileName())
$steps = $userSteps = "$userResult.steps"
$keptChanges = "$userResult.kept"
$utf8 = [Text.UTF8Encoding]::new($false)
$shownText = [Collections.Generic.List[string]]::new()
function Show-Step([string]$Text) { $shownText.Add($Text) }

function New-ScheduledTaskAction($Execute, $Argument) {
    $script:setupArguments = $Argument
    'test'
}
function New-ScheduledTaskPrincipal($UserId, $LogonType, $RunLevel) { 'test' }
function Register-ScheduledTask($TaskName, $Action, $Principal, $Settings) { }
function Start-ScheduledTask($TaskName) {
    $script:operations.Add('start')
    $id = [regex]::Match($script:setupArguments, ' -ResultId (\S+)').Groups[1].Value
    if ($script:staleId) { $id = $script:staleId }
    if ($null -ne $script:exitCode) { Set-Content -LiteralPath $userResult -Value "$id $($script:exitCode)" }
}
function Stop-ScheduledTask($TaskName) { $script:operations.Add('stop') }
function Unregister-ScheduledTask($TaskName, [switch]$Confirm) {
    $script:operations.Add('unregister')
    if ($script:failCleanup) { throw 'could not unregister' }
}
function Get-ScheduledTaskInfo($TaskName) {
    if (!$script:samples.Count) { throw 'task info missing' }
    $sample = $script:samples.Dequeue()
    if ($sample -is [string]) { throw $sample }
    return @{LastRunTime = $sample[0]; LastTaskResult = $sample[1]}
}
function Get-ScheduledTask($TaskName) {
    $state = $script:states.Dequeue()
    if ($state -eq 'missing') { throw 'task state missing' }
    return @{State = $state}
}
function Start-Sleep($Milliseconds) {
    if ($script:timeOut -and !$script:samples.Count) {
        if ($script:waited) { Microsoft.PowerShell.Utility\Start-Sleep -Milliseconds 1100 }
        $script:waited = $true
    }
}

function Reset-Fixture($Samples, $States, $ExitCode = 0) {
    Remove-Item -LiteralPath $userResult -ErrorAction SilentlyContinue
    $script:exitCode = $ExitCode
    $script:samples = [Collections.Queue]::new($Samples)
    $script:states = [Collections.Queue]::new($States)
    $script:operations = [Collections.Generic.List[string]]::new()
    $script:failCleanup = $script:timeOut = $script:waited = $script:staleId = $false
}

function Assert-Operations([string]$Expected) {
    $actual = $script:operations -join ','
    if ($actual -ne $Expected) { throw "Expected $Expected. Got $actual." }
}

Reset-Fixture @('baseline missing', @($before, 1), @($run, 1), @($run, 1), @($run, 1), 'result missing', @($run, 1), @($run, 0)) @('missing', 'Running', 'Ready', 'Ready')
if ((Invoke-UserSetup) -ne 0) { throw 'Expected success after transient query failures' }
Assert-Operations 'start,unregister'

$Mode = 'Install'
[switch]$ImportSettings = $true
$UpdateMode = 'download'
Reset-Fixture @(@($before, 0), @($run, 0), @($run, 0)) @('Ready')
if ((Invoke-UserSetup) -ne 0 -or $setupArguments -notmatch ' -ImportSettings\b') { throw 'ImportSettings flag missing' }
if ($setupArguments -notmatch ' -UpdateMode download\b' -or $setupArguments -match '-UpdateChannel') { throw 'Expected only the chosen update preferences' }
$UpdateMode = ''
$ImportSettings = $false
Reset-Fixture @(@($before, 0), @($run, 0), @($run, 0)) @('Ready') 2
if ((Invoke-UserSetup) -ne 2) { throw 'Expected a new installation to finish without some changes' }
Reset-Fixture @(@($before, 0), @($run, 0), @($run, 0)) @('Ready') 2
$errorMessage = try { Invoke-UserSetup -Step Prepare } catch { $_.Exception.Message }
if ($errorMessage -notmatch 'User setup failed') { throw 'Expected a warning to fail the preparation' }
$Mode = 'Upgrade'

Reset-Fixture @(@($before, 0), @($run, 0), @($run, 0)) @('Ready') 2
if ((Invoke-UserSetup -Step FinishUpgrade) -ne 2) { throw 'Expected the warning from a finished upgrade' }
Assert-Operations 'start,unregister'
& {
    function Approve-Changes { }
    $Changes = 'recall,paint-ai'
    $Restore = 'wallpaper-sync'
    $EnableSystemProtection = $true
    foreach ($choice in 'restore wallpaper-sync','apply paint-ai','remove recall','protect') {
        Reset-Fixture @(@($before, 0), @($run, 0), @($run, 0)) @('Ready') 2
        if ((Invoke-UpgradeChoice $choice) -ne 2) { throw "Missing warning for $choice" }
        $expected = switch ($choice) {
            'restore wallpaper-sync' { ' -Restore wallpaper-sync' }
            'apply paint-ai' { ' -Changes paint-ai' }
            'remove recall' { ' -Changes recall' }
            'protect' { ' -EnableSystemProtection' }
        }
        $actual = $setupArguments -replace '^.* -ResultId [a-f0-9]+',''
        if ($actual -ne $expected) { throw "Expected only $expected. Got $actual." }
    }
    $errorMessage = try { Invoke-UpgradeChoice 'apply recall' } catch { $_.Exception.Message }
    if ($errorMessage -ne 'Invalid removal choice.') { throw 'Treated a removal as a reversible change' }
}
Reset-Fixture @(@($before, 0), @($run, 0), @($run, 0)) @('Ready') 2
$errorMessage = try { Invoke-UserSetup } catch { $_.Exception.Message }
if ($errorMessage -notmatch 'User setup failed') { throw 'Expected a warning to fail any other step' }

Reset-Fixture @(@($before, 0), @($run, 0), @($run, 0)) @('Ready') 1
$script:failCleanup = $true
$errorMessage = try { Invoke-UserSetup } catch { $_.Exception.Message }
if ($errorMessage -notmatch 'User setup failed \(exit code 1\)' -or
    $errorMessage -notmatch 'Unregister-ScheduledTask: could not unregister') {
    throw "Expected both the user setup and cleanup errors. Got $errorMessage."
}
Assert-Operations 'start,unregister'

Reset-Fixture @(@($before, 0), @($run, 0), @($run, 0)) @('Ready') $null
$errorMessage = try { Invoke-UserSetup } catch { $_.Exception.Message }
if ($errorMessage -notmatch 'ended without a result') { throw "Expected a missing result to fail. Got $errorMessage." }

# A success left by an earlier step says nothing about this one.
Reset-Fixture @(@($before, 0), @($run, 0), @($run, 0)) @('Ready')
$script:staleId = [guid]::NewGuid().ToString('N')
$errorMessage = try { Invoke-UserSetup } catch { $_.Exception.Message }
if ($errorMessage -notmatch 'ended without a result') { throw "Expected another step's result to fail. Got $errorMessage." }

Reset-Fixture @(@($before, 0), @($run, 0), @($run, 1)) @('Ready')
$errorMessage = try { Invoke-UserSetup } catch { $_.Exception.Message }
if ($errorMessage -notmatch 'could not run \(task result 1\)') { throw "Expected the task result to fail. Got $errorMessage." }
if (Test-Path -LiteralPath $userResult) { throw 'Expected the result file to be removed' }

Reset-Fixture @(,@($before, 0)) @()
$script:timeOut = $true
$errorMessage = try { Invoke-UserSetup ([TimeSpan]::FromSeconds(1)) } catch { $_.Exception.Message }
if ($errorMessage -notmatch 'User setup timed out. Get-ScheduledTaskInfo: task info missing') {
    throw "Expected the timeout and query error. Got $errorMessage."
}
Assert-Operations 'start,stop,unregister'

$script:shownSteps = 0
Show-UserSteps
Write-Step "one`r`n two"
Show-UserSteps
Write-Step 'three'
[IO.File]::AppendAllText($steps, 'unfinished')
Show-UserSteps
Show-UserSteps
if ($shownText -join '|' -ne 'one two|three') { throw "Expected each finished step once. Got $($shownText -join '|')." }
[IO.File]::Delete($steps)
$steps = $null

'Installer task polling checks passed.'

$Mode = 'Remove'
$Rollback = $true
Reset-Fixture @(@($before, 0), @($run, 0), @($run, 0)) @('Ready')
if ((Invoke-UserSetup) -ne 0 -or $setupArguments -notmatch ' -Rollback\b') { throw 'Rollback flag missing' }
$Rollback = $false
Reset-Fixture @(@($before, 0), @($run, 0), @($run, 0)) @('Ready') 1
$errorMessage = try { Invoke-UserSetup } catch { $_.Exception.Message }
if ($errorMessage -notmatch 'User setup failed' -or $setupArguments -match ' -Rollback\b') {
    throw 'Expected uninstall to stop before agent and journal removal'
}

$optionalGroups = 'ai','sign-in'
$KeepGroups = 'sign-in'
$KeepWallpaper = $true
$installId = 'test'
$receipt = 'installation.json'
$logs = 'logs'
$config = 'shell'
$validReceipt = '{"id":"test","shell":true,"startup":true,"font":false,"package":null}'
$receiptText = $validReceipt
$mandatory = 'windows restore,revert notification-popups,revert automatic-sign-in'
$failedCommands = @{}
$aeosctl = {
    $command = ($args -ne '--json') -join ' '
    $operations.Add($command)
    if ($failedCommands.ContainsKey($command)) {
        $script:LASTEXITCODE = 1
        return $failedCommands[$command]
    }
    $script:LASTEXITCODE = 0
    if ($command -eq 'config' -and $configReply) { return $configReply }
    if ($command -eq 'status') { return '{"agent":{"running":true}}' }
    '{"ok":true}'
}
$client = {
    $operations.Add($args -join ' ')
    $script:LASTEXITCODE = 0
}
function Test-Path($LiteralPath) { $LiteralPath -eq $receipt -and $null -ne $receiptText }
function Get-Content($LiteralPath, [switch]$Raw) { $receiptText }
function Remove-Item($LiteralPath) { $operations.Add("remove $LiteralPath") }
function Get-ScheduledTask { @{TaskName='waku'; Actions=@{Arguments="--config-home $config"}} }
function Stop-Process { }
function Wait-Process { }
function Get-AppxPackage { if ($hasPackage) { @{PackageFullName='owned'} } }
function Remove-AppxPackage { $operations.Add('uninstall waku'); $script:hasPackage = $false }

$owner = 'owner.txt'
$operations.Clear()
$errorMessage = try { Confirm-Owner $aeosctl } catch { $_.Exception.Message }
if ($errorMessage -notmatch 'Missing owner.txt') { throw 'Expected missing owner to prevent uninstall' }
Assert-Operations $mandatory
$Rollback = $true
if (Confirm-Owner $aeosctl) { throw 'Rollback without an owner should stop before task setup' }
$Rollback = $false
Assert-Operations $mandatory

$configReply = '{"ok":true,"changes":[{"change":"recall","allAccounts":true},{"change":"paint-ai","allAccounts":true},{"change":"overview-key","allAccounts":false}]}'
foreach ($case in
    @{changes = 'overview-key,wallpaper-sync,recall'; expected = 'config,approve recall'},
    @{changes = 'recall'; protection = $true; expected = 'config,approve recall system-protection'},
    @{changes = 'overview-key'; expected = 'config'},
    @{changes = ''; expected = ''}) {
    $Changes = $case.changes
    $EnableSystemProtection = [bool]$case.protection
    $operations.Clear()
    Approve-Changes $aeosctl
    Assert-Operations $case.expected
}
# Right after sign-in, the agent answers only once it has started.
& {
    $starting = [Collections.Queue]::new(@('', '{"ok":false}'))
    $controller = { if ($starting.Count) { $starting.Dequeue() } else { $configReply } }
    if ((Get-AgentSettings $controller).changes.Count -ne 3) { throw 'Expected the settings once the agent answers' }
    $errorMessage = try { Get-AgentSettings { '{"ok":false}' } } catch { $_.Exception.Message }
    if ($errorMessage -ne 'The agent did not answer') { throw "Expected an agent that never answers to fail. Got $errorMessage." }
}
$Changes = $configReply = ''
$EnableSystemProtection = $false

# Uninstall checks the agent's records itself, because the user's programs can write a successful result.
& {
    $app = Join-Path ([IO.Path]::GetTempPath()) ([IO.Path]::GetRandomFileName())
    New-Item -ItemType Directory -Path $app | Out-Null
    function Test-Path($LiteralPath) { [IO.File]::Exists($LiteralPath) }
    function Get-AgentSettings {
        '{"changes":[{"change":"recall","group":"ai"},{"change":"overview-key","group":"panels"},{"change":"snap-bar","group":"window-behavior"}]}' | ConvertFrom-Json
    }
    $everything = @{KeepWallpaper = $true; KeepGroups = 'all'}
    try {
        foreach ($case in
            @{},
            @{changes = '{}'; machine = '{}'; hidden = '{}'; pins = '{}'},
            @{changes = '{"copilot-app":{}}'},
            @{hidden = '{"12":{}}'; left = 'every window'},
            @{pins = '{"12":{}}'; left = 'every window'},
            @{pins = '{"12":{}}'; required = $true; left = 'every window'},
            @{changes = '{"snap-bar":{},"animations":{}}'; left = ': snap-bar, animations.'},
            @{changes = '{"snap-bar":{}}'; keep = @{KeepGroups = 'panels'}; left = ': snap-bar.'},
            @{changes = '{"snap-bar":{},"lock-screen":{},"sign-in-background":{},"overview-key":{}}'; machine = '{"recall":{}}'; keep = $everything},
            @{changes = '{"shortcuts":{}}'; keep = $everything; left = ': shortcuts.'},
            @{changes = '{"notification-popups":{}}'; machine = '{"automatic-sign-in":{}}'; keep = $everything; left = ': notification-popups, automatic-sign-in.'},
            @{changes = '{"overview-key":{}}'; machine = '{"recall":{}}'; keep = @{KeepGroups = 'panels'}; left = ': recall.'},
            @{changes = '{"overview-key":{}}'; required = $true},
            @{changes = '{"automatic-sign-in":{}}'; required = $true; left = ': automatic-sign-in.'},
            @{changes = '{"snap-bar"'; left = 'read changes-test'},
            @{machine = ''; left = 'read changes-machine'},
            @{hidden = 'null'; left = 'read hidden-test'}) {
            $records = @{'changes-test' = $case.changes; 'changes-machine' = $case.machine; 'hidden-test' = $case.hidden; 'pins-test' = $case.pins}
            foreach ($name in $records.Keys) {
                [IO.File]::Delete("$app\$name.json")
                if ($null -ne $records[$name]) { [IO.File]::WriteAllText("$app\$name.json", $records[$name]) }
            }
            $KeepWallpaper = $false
            $KeepGroups = ''
            if ($case.keep) { foreach ($name in $case.keep.Keys) { Set-Variable $name $case.keep[$name] } }
            [string]$errorMessage = try { Confirm-Restored -OnlyRequired:([bool]$case.required) } catch { $_.Exception.Message }
            if (($errorMessage -and !$case.left) -or $errorMessage -notlike "*$($case.left)*") {
                throw "Expected '$($case.left)' for $($case | ConvertTo-Json -Compress). Got '$errorMessage'."
            }
        }
    } finally { [IO.Directory]::Delete($app, $true) }
}

$failure = '{"ok":false,"error":"failed to revert"}'
foreach ($reply in $failure, '{"ok":false,"failed":[]}', '{"ok":false,"failed":{"change":"copilot-app"}}',
    '{"ok":false,"failed":[null,{"change":"widgets-app"}]}', '{"ok":false,"failed":[{}]}',
    '{"ok":false,"failed":[{"change":"copilot-app"},{"change":"recall"}]}') {
    $failedCommands['revert --group ai'] = $reply
    $errorMessage = try { Invoke-Agent revert --group ai } catch { $_.Exception.Message }
    if ($errorMessage -notmatch 'Could not revert --group ai') { throw "Ignored group failure: $reply" }
}
$failedCommands.Clear()
$KeepWallpaper = $false
$failedCommands['revert lock-screen'] = $failure
$operations.Clear()
$errorMessage = try { Remove-Shell } catch { $_.Exception.Message }
if ($errorMessage -notmatch 'lock-screen') { throw 'Expected lock screen failure to block cleanup' }
Assert-Operations "$mandatory,revert wallpaper,revert all-desktops-wallpaper,revert lock-screen,revert shortcuts,revert --group ai"
$KeepWallpaper = $true
$failedCommands.Clear()
$failedCommands['revert automatic-sign-in'] = $failure
$operations.Clear()
$errorMessage = try { Remove-Shell } catch { $_.Exception.Message }
if ($errorMessage -notmatch 'automatic-sign-in') { throw 'Ignored failed automatic sign-in reversal' }
Assert-Operations "$mandatory,revert shortcuts,revert --group ai"
$KeepGroups = ''
$operations.Clear()
try { Remove-Shell } catch { }
Assert-Operations "$mandatory,revert shortcuts,revert sign-in-background,revert --group ai,revert --group sign-in"
$KeepGroups = 'sign-in'

$failedCommands['windows restore'] = $failure
$failedCommands['revert notification-popups'] = $failure
$failedCommands['revert shortcuts'] = $failure
$operations.Clear()
$errorMessage = try { Remove-Shell } catch { $_.Exception.Message }
foreach ($command in $mandatory.Split(',') + 'revert shortcuts') {
    if ($errorMessage -notmatch $command) { throw "Missing recovery error for $command" }
}
Assert-Operations "$mandatory,revert shortcuts,revert --group ai"

$failedCommands.Clear()
$failedCommands['revert --group web-and-cloud'] = '{"ok":false,"done":["edge-arrange"],"failed":[{"change":"widgets-app"}]}'
$steps = $userSteps
Invoke-Agent revert --group web-and-cloud
Invoke-Agent revert animations
& {
    $aeosctl = { $script:LASTEXITCODE = 0; '{"ok":true,"unchanged":true}' }
    Invoke-Agent revert shortcuts
}
$restored = [IO.File]::ReadAllLines($steps) -join '|'
[IO.File]::Delete($steps)
$steps = $null
if ($restored -ne 'edge-arrange: Restored|animations: Restored') { throw "Expected only the restored settings in the step list. Got $restored." }
$Restore = 'copilot-app,wallpaper-sync,animations'
$failedCommands['revert copilot-app'] = '{"ok":false,"failed":[{"change":"copilot-app"}]}'
$failedCommands['revert wallpaper'] = $failure
$operations.Clear()
$warnings = @(Restore-Choices)
if ($warnings.Count -ne 2 -or $warnings[0] -notmatch 'copilot-app' -or $warnings[1] -notmatch 'wallpaper') {
    throw 'Expected both clean installation warnings'
}
Assert-Operations 'revert copilot-app,revert wallpaper,revert all-desktops-wallpaper,revert animations'

$failedCommands.Clear()
foreach ($receiptText in 'invalid json', '{"id":"test"}', $validReceipt.Replace('test','other'), $null) {
    $operations.Clear()
    $errorMessage = try { Remove-Shell } catch { $_.Exception.Message }
    if ($errorMessage -notmatch 'installation.json.*retry') { throw 'Expected instructions to restore the receipt' }
    Assert-Operations $mandatory
}
$Rollback = $true
$receiptText = $null
$operations.Clear()
Remove-Shell
Assert-Operations $mandatory

$Rollback = $false
$Mode = 'Recover'
$receiptText = $validReceipt
$operations.Clear()
Remove-Shell
Assert-Operations $mandatory
$failedCommands['windows restore'] = $failure
$operations.Clear()
$errorMessage = try { Remove-Shell } catch { $_.Exception.Message }
if ($errorMessage -notmatch 'windows restore') { throw 'Ignored failed recovery on uninstall retry' }
Assert-Operations $mandatory
$failedCommands.Clear()
$Mode = 'Remove'
$failedCommands['revert --group ai'] = '{"ok":false,"failed":[{"change":"copilot-app"}]}'
foreach ($receiptText in $validReceipt, $validReceipt.Replace('"test"','{"value":"test"}')) {
    $operations.Clear()
    Remove-Shell
    Assert-Operations "$mandatory,revert shortcuts,revert --group ai,--config-home shell startup disable,config"
    Finish-Removal
    Assert-Operations "$mandatory,revert shortcuts,revert --group ai,--config-home shell startup disable,config,remove installation.json"
}
foreach ($other in 'shell-other', '"shell other"', 'C:\shell', '') {
    function Get-ScheduledTask { @{TaskName='waku keys'; Actions=@{Arguments="--config-home $other --no-keys --log-file shell\waku.log"}} }
    $errorMessage = try { Remove-Shell } catch { $_.Exception.Message }
    if ($errorMessage -notmatch 'Another waku configuration owns startup') { throw "Expected the startup task for '$other' to stay" }
}
function Get-ScheduledTask { @{TaskName='waku'; Actions=@{Arguments="--config-home `"$config`" --no-keys"}} }
Remove-Shell
$receiptText = $validReceipt.Replace('null','"owned"')
$hasPackage = $true
$failedCommands['config'] = $failure
$errorMessage = try { Remove-Shell } catch { $_.Exception.Message }
if (!$hasPackage -or $errorMessage -notmatch 'changes to keep') { throw 'Removed waku before saving kept changes' }
function Get-ScheduledTask($TaskName) { if ($TaskName -eq 'Aeos recovery') { @{State='Ready'} } }
$failedCommands.Remove('config')
$operations.Clear()
Remove-Shell
Assert-Operations "$mandatory,revert shortcuts,revert --group ai,config,uninstall waku"
# Interrupted after removing waku but before setup.ps1 could write removed.txt.
$operations.Clear()
Remove-Shell
Assert-Operations "$mandatory,revert shortcuts,revert --group ai,config"
$receiptText = $validReceipt
'Installer recovery checks passed.'

$version = '0.13.4.0'
$installedWaku = '0.13.3.0'
function Get-AppxPackage($Name) { @{Version=$installedWaku; PackageFullName="waku_$installedWaku"} }
function Add-AppxPackage($Path, [switch]$ForceUpdateFromAnyVersion, [switch]$ForceApplicationShutdown) {
    $operations.Add('add waku')
    $script:installedWaku = $version
}
function Save-Receipt { $operations.Add("save $($state.package)") }
$state = @{package=$null}
$operations.Clear()
$errorMessage = try { Update-Waku } catch { $_.Exception.Message }
if ($errorMessage -notmatch 'Aeos needs waku') { throw 'Expected a waku the user installed to be kept' }
Assert-Operations ''
$state.package = 'waku_0.13.3.0'
Update-Waku
Assert-Operations 'add waku,save waku_0.13.4.0'
$operations.Clear()
Update-Waku
Assert-Operations ''
'Installer waku checks passed.'

Microsoft.PowerShell.Management\Remove-Item -Path function:Test-Path, function:Get-Content
# Stands in for Task Scheduler's COM interface.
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
$otherTasks = @{}
function New-Object($ComObject) { [TaskFolder]::new($otherTasks) }
$programs = Join-Path ([IO.Path]::GetTempPath()) ([IO.Path]::GetRandomFileName())
New-Item -ItemType Directory -Path "$programs\aeos" | Out-Null
Set-Content -LiteralPath "$programs\aeos\owner.txt" -Value 'S-1-0-0'
$realPrograms = $env:ProgramW6432
try {
    $env:ProgramW6432 = $programs
    & "$PSHOME\powershell.exe" -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$scripts\prepare.ps1" -WakuVersion 0.13.4
    if ($LASTEXITCODE -ne 2) { throw "Expected prepare.ps1 to refuse another account. Got $LASTEXITCODE." }

    $savedLocal = $env:LOCALAPPDATA
    try {
        $env:LOCALAPPDATA = $programs
        Set-Content -LiteralPath "$programs\aeos\owner.txt" -Value @([Security.Principal.WindowsIdentity]::GetCurrent().User.Value,'different')
        Set-Content -LiteralPath "$programs\aeos\installation.json" -Value $validReceipt
        & "$scripts\prepare.ps1" -WakuVersion 0.13.4
        if ($LASTEXITCODE -ne 5) { throw 'Expected mismatched receipt to block upgrade before recovery' }
    } finally {
        $env:LOCALAPPDATA = $savedLocal
    }
    $savedLocal = $env:LOCALAPPDATA
    try {
        $env:LOCALAPPDATA = $programs
        $account = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
        $workspaces = "$programs\aeos\workspaces-$account.json"
        Set-Content -LiteralPath "$programs\aeos\owner.txt" -Value @($account,'test')
        Set-Content -LiteralPath $workspaces -Value 'before the last move' -NoNewline
        Set-Content -LiteralPath "$programs\aeos\aeosctl.cmd" -Value @(
            "@<nul set /p =`"after the last move`"> `"$workspaces`"", '@echo {"ok":true}'
        )
        $agentChecks = 0
        function Get-Process($Name) { if (++$script:agentChecks -eq 1) { 'aeos-agent' } }
        function Wait-Process($Name, $Timeout) { }
        $recordRemoval = ${function:Remove-Item}
        Microsoft.PowerShell.Management\Remove-Item -Path function:Remove-Item
        function Export-ScheduledTask($TaskName) { 'agent task' }
        function New-ScheduledTaskTrigger { 'test' }
        function New-ScheduledTaskSettingsSet { 'test' }
        function Register-ScheduledTask($TaskName, $Action, $Principal, $Trigger, $Settings, [switch]$Force) { }
        function reg.exe { $script:LASTEXITCODE = 0 }
        # Agents through Beta 6 can save the gathered windows after recovery.
        function Stop-ScheduledTask($TaskName) { Set-Content -LiteralPath $workspaces -Value 'gathered' -NoNewline }
        New-Item -ItemType Directory -Path "$programs\aeos\shell\modules" | Out-Null
        Set-Content -LiteralPath "$programs\aeos\shell\modules\a b.qml" -Value 'old' -NoNewline
        Set-Content -LiteralPath "$programs\aeos\shell-files.txt" -Value 'EARLIER shell.qml'
        $installedWaku = '0.13.4.0'
        foreach ($name in 'receipt.ps1', 'upgrade.ps1', 'assets.ps1', 'setup.ps1', 'user.ps1') { Copy-Item -LiteralPath "$scripts\$name" -Destination $programs }
        Set-Content -LiteralPath "$programs\prepare.ps1" -Value ([IO.File]::ReadAllText("$scripts\prepare.ps1").Replace('aeosctl.exe', 'aeosctl.cmd'))
        # An update installer leaves out the large files, so it refuses an installation without them.
        Set-Content -LiteralPath "$programs\build.json" -Value '{"wakuPackage":"","font":"","wallpapers":""}'
        & "$programs\prepare.ps1" -WakuVersion 0.13.4 -Update
        if ($LASTEXITCODE -ne 9 -or $agentChecks -or (Test-Path -LiteralPath "$programs\aeos\upgrade")) { throw "Expected the update to need the full installer. Got $LASTEXITCODE." }
        $otherTasks = @{'Aeos shell' = 'C:\Tools\backup.exe'}
        & "$programs\prepare.ps1" -WakuVersion 0.13.4
        if ($LASTEXITCODE -ne 10 -or $agentChecks -or (Test-Path -LiteralPath "$programs\aeos\upgrade")) { throw "Expected another program's task to stop the upgrade. Got $LASTEXITCODE." }
        Rename-Item -LiteralPath "$programs\aeos\owner.txt" owner.old
        & "$programs\prepare.ps1" -WakuVersion 0.13.4
        if ($LASTEXITCODE -ne 10) { throw "Expected another program's task to stop a new installation. Got $LASTEXITCODE." }
        Rename-Item -LiteralPath "$programs\aeos\owner.old" owner.txt
        $otherTasks = @{'Aeos agent' = "$programs\aeos\aeos-agent.exe"; 'Aeos desktop' = "$env:SystemRoot\explorer.exe"}
        # The installer shows every line of output as a step, so nothing else may end up there.
        $console = [Console]::Out
        $stepText = [IO.StringWriter]::new()
        [Console]::SetOut($stepText)
        try { $output = & "$programs\prepare.ps1" -WakuVersion 0.13.4 } finally { [Console]::SetOut($console) }
        if ($LASTEXITCODE) { throw "Expected the upgrade to continue. Got $LASTEXITCODE." }
        $reported = $stepText.ToString().Trim() -split '\r?\n'
        $expected = 'Checking the installed version', 'Backing up the installed version', 'Showing the windows on hidden workspaces', 'Stopping Aeos', 'Setting up recovery in case the upgrade gets interrupted'
        if (($reported -join '|') -ne ($expected -join '|') -or $output) { throw "Unexpected steps before an upgrade: $($reported -join ', '). Other output: $output" }
        $kept = [IO.File]::ReadAllText($workspaces)
        $shippedFile = Get-FileHash -LiteralPath "$programs\aeos\shell\modules\a b.qml"
        $shippedFiles = [IO.File]::ReadAllLines("$programs\aeos\shell-files.txt") -join ','
        if ($shippedFiles -ne "EARLIER shell.qml,$($shippedFile.Hash) modules\a b.qml") { throw "Expected the replaced package's files. Got $shippedFiles." }
        if ($kept -ne 'after the last move') { throw "Expected the agent's last workspace save to survive an upgrade. Got $kept." }
        $backup = "$programs\aeos\upgrade"
        if ([IO.File]::ReadAllText("$backup\state.txt") -ne 'started' -or [IO.File]::ReadAllText("$backup\workspaces.json") -ne $kept -or
            [IO.File]::ReadAllText("$backup\files\shell\modules\a b.qml") -ne 'old' -or !(Test-Path -LiteralPath "$backup\scripts\user.ps1")) {
            throw 'Expected a backup of the installed package before the upgrade'
        }

        # The next installer undoes that upgrade first, and stops if it can't.
        Set-Content -LiteralPath "$backup\scripts\setup.ps1" -Value 'exit 1'
        & "$programs\prepare.ps1" -WakuVersion 0.13.4
        if ($LASTEXITCODE -ne 8) { throw "Expected a failed rollback to stop the installer. Got $LASTEXITCODE." }
        Set-Content -LiteralPath "$backup\scripts\setup.ps1" -Value "Remove-Item '$backup\state.txt'; Set-Content '$programs\aeos\undone.txt' `$args[1]"
        Set-Content -LiteralPath "$backup\state.txt" -Value 'complete'
        & "$programs\prepare.ps1" -WakuVersion 0.13.4 -Update -Silent
        if ($LASTEXITCODE -ne 7 -or !(Test-Path "$backup\state.txt")) { throw 'Silent setup ran pending choices' }
        & "$programs\prepare.ps1" -WakuVersion 0.13.4 -RecoverOnly
        if ($LASTEXITCODE -or (Test-Path "$backup\state.txt") -or (Get-Content "$programs\aeos\undone.txt") -ne 'UndoUpgrade') {
            throw 'Expected recovery before opening the wizard without starting another upgrade'
        }
        $agentChecks = 0
        . "$scripts\assets.ps1"
        $pictures = "$programs\aeos\shell\wallpapers"
        New-Item -ItemType Directory -Path "$pictures\b\c" | Out-Null
        foreach ($file in @('b\c\one.png', 'one'), @('b\two.png', 'two'), @('a.png', '')) { [IO.File]::WriteAllText("$pictures\$($file[0])", $file[1]) }
        foreach ($name in 'waku.msix', 'IosevkaNerdFont-Regular.ttf') { [IO.File]::WriteAllText("$programs\aeos\$name", $name) }
        # The hash in agent/crates/aeos-update/src/assets.rs has to match this one.
        $expected = @{
            wakuPackage = (Get-FileHash -LiteralPath "$programs\aeos\waku.msix").Hash
            font = (Get-FileHash -LiteralPath "$programs\aeos\IosevkaNerdFont-Regular.ttf").Hash
            wallpapers = '1768F055C45382B3DC0219827388AC0AC949C547BBBEC17ACCA532EA3C0103C4'
        }
        if (!(Test-InstalledAssets "$programs\aeos" $expected)) { throw "Expected the installed files to match. Got $(Get-FolderHash $pictures)." }
        foreach ($name in @($expected.Keys)) {
            $changed = $expected.Clone()
            $changed[$name] = '0'
            if (Test-InstalledAssets "$programs\aeos" $changed) { throw "Expected a different $name to need the full installer" }
        }
        [IO.Directory]::CreateDirectory("$programs\aeos\shell\extra") | Out-Null
        if (Test-InstalledAssets "$programs\aeos" $expected) { throw 'Expected a folder the update would leave behind to need the full installer' }
        [IO.Directory]::Delete("$programs\aeos\shell\extra")
        $installedWaku = '0.13.3.0'
        Set-Content -LiteralPath "$programs\build.json" -Value ($expected | ConvertTo-Json)
        & "$programs\prepare.ps1" -WakuVersion 0.13.4 -Update
        if ($LASTEXITCODE -ne 9 -and $LASTEXITCODE -ne 3) { throw "Expected an update to refuse an older waku. Got $LASTEXITCODE." }
        $installedWaku = '0.13.4.0'
        Set-Content -LiteralPath "$backup\state.txt" -Value 'started'
        & "$programs\prepare.ps1" -WakuVersion 0.13.4 -Update
        if ($LASTEXITCODE -or "$(Get-Content -LiteralPath "$programs\aeos\undone.txt")" -ne 'UndoUpgrade') { throw 'Expected the installer to undo the earlier upgrade' }

        # An agent that won't stop keeps running, and nothing is left to undo.
        [IO.File]::Delete("$backup\state.txt")
        function Get-Process($Name) { 'aeos-agent' }
        $otherTasks = @{'Aeos recovery' = "conhost.exe -File ""$backup\scripts\setup.ps1"" -Mode UndoUpgrade"}
        function Start-ScheduledTask($TaskName) { $operations.Add("start $TaskName") }
        function Unregister-ScheduledTask($TaskName, $TaskPath, [switch]$Confirm) { $operations.Add("unregister $TaskName") }
        $operations.Clear()
        & "$programs\prepare.ps1" -WakuVersion 0.13.4
        if ($LASTEXITCODE -ne 1 -or (Test-Path -LiteralPath $backup)) { throw 'Expected a running agent to stop the upgrade' }
        Assert-Operations 'start Aeos agent,unregister Aeos recovery'
    } finally {
        $env:LOCALAPPDATA = $savedLocal
        Microsoft.PowerShell.Management\Remove-Item -Path function:Get-Process, function:Wait-Process, function:Export-ScheduledTask, function:New-ScheduledTaskTrigger, function:New-ScheduledTaskSettingsSet, function:reg.exe -ErrorAction SilentlyContinue
        function Stop-ScheduledTask($TaskName) { $script:operations.Add('stop') }
        ${function:Remove-Item} = $recordRemoval
    }
    # Versions through Beta 6 list the Windows settings in status. Later ones list them in config.
    Set-Content -LiteralPath "$programs\options.ps1" -Value ([IO.File]::ReadAllText("$scripts\options.ps1").Replace('aeosctl.exe', 'aeosctl.cmd'))
    $changes = '"changes":[{"change":"animations","recorded":true,"applied":true},{"change":"recall","recorded":false,"applied":false}]'
    Set-Content -LiteralPath "$programs\aeos\settings.json" -Value '{"look":{"theme":"ocean","font":"Arial","customThemes":{"Ocean":{},"ocean":{}}},"keys":{"modifier":"alt"},"tiling":{"layout":"float"}}'
    foreach ($command in 'status','config') {
        Set-Content -LiteralPath "$programs\aeos\aeosctl.cmd" -Value @(
            "@if `"%1`"==`"$command`" (echo {`"ok`":true,`"wallpaperRecorded`":true,$changes}& exit /b 0)",
            '@if "%1"=="status" (echo {"ok":false,"agent":{"running":true}}& exit /b 1)', '@exit /b 2'
        )
        $env:LOCALAPPDATA = $programs
        try { $picked = & "$PSHOME\powershell.exe" -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$programs\options.ps1" }
        finally { $env:LOCALAPPDATA = $savedLocal }
        if ($LASTEXITCODE -or "$picked" -ne 'modifier=alt font=Arial theme=ocean layout=float wallpaper animations') { throw "Expected current choices from aeosctl $command. Got $LASTEXITCODE, $picked." }
    }
    [IO.File]::Delete("$programs\aeos\owner.txt")
    $installedWaku = '0.13.3.0'
    $operations.Clear()
    & "$scripts\prepare.ps1" -WakuVersion 0.13.4
    if ($LASTEXITCODE -ne 3) { throw "Expected prepare.ps1 to refuse another waku version. Got $LASTEXITCODE." }
    Assert-Operations ''
} finally {
    $env:ProgramW6432 = $realPrograms
    [IO.Directory]::Delete($programs, $true)
}
'Installer preflight checks passed.'

function Assert-Settings([string]$Expected, [string]$Message, [string]$Changes = '{}') {
    # In a UTF-8 console, Windows PowerShell adds a byte order mark to piped text, which jq rejects.
    [IO.File]::WriteAllText("$folder\expected.json", "$Expected$Changes", $utf8)
    jq.exe -e -s 'length == 3 and .[0] == (.[1] + .[2])' $settings "$folder\expected.json" | Out-Null
    [IO.File]::Delete("$folder\expected.json")
    if ($LASTEXITCODE) { throw $Message }
}

$folder = Join-Path ([IO.Path]::GetTempPath()) ([IO.Path]::GetRandomFileName())
New-Item -ItemType Directory -Path $folder | Out-Null
$settings = "$folder\settings.json"
$utf8 = [Text.UTF8Encoding]::new($false)
try {
    [IO.File]::WriteAllText($settings, '{"test":"old"}')
    Save-Preferences
    [IO.File]::WriteAllText($settings, '{"test":"new"}')
    Restore-Preferences
    if ([IO.File]::ReadAllText($settings) -ne '{"test":"old"}') { throw 'Lost settings on rollback' }
    $Mode = 'Prepare'
    $Clean = $false
    $Changes = 'wallpaper-sync'
    $Theme = 'dracula'
    $Layout = 'float'
    Update-Settings
    $defaults = '{"keys":{"modifier":"win"}}'
    Assert-Settings $defaults 'Expected the chosen theme, wallpaper sync, and layout' '{"look":{"theme":"dracula","wallpaperSync":true},"tiling":{"layout":"float"}}'
    $Mode = 'Install'
    $Changes = ''
    $Theme = 'dustveil'
    $Layout = 'mainStack'
    Update-Settings
    Assert-Settings $defaults 'Expected the default theme and layout to stay out of settings'
    $earlier = '{"keys":{"modifier":"alt"},"look":{"font":"Arial","lockScreenSync":true},"tiling":{"layout":"float"}}'
    [IO.File]::WriteAllText($settings, $earlier, $utf8)
    Update-Settings
    Assert-Settings $defaults 'Expected new settings to replace an earlier install''s settings'
    $earlier = '{"keys":{"modifier":"alt","bindings":{"close":"Alt+Shift+Q"}},"look":{"font":"Arial","theme":"dracula","lockScreenSync":true},"tiling":{"layout":"float"},"bar":{"start":["launcher"],"disabled":["weather"]}}'
    [IO.File]::WriteAllText($settings, $earlier, $utf8)
    $ImportSettings = $true
    $Changes = 'wallpaper-sync'
    Update-Settings
    if ([IO.File]::ReadAllText($settings) -cne $earlier) { throw 'Expected imported settings to stay unchanged' }

    $legacy = $earlier.Replace('"modifier":"alt"', '"modifier":"alt","unavailable":["launcher"]')
    [IO.File]::WriteAllText($settings, $legacy, $utf8)
    Update-Settings
    Assert-Settings $earlier 'Expected only the obsolete key setting to be removed on import'

    # Update choices join the kept settings without changing the others.
    [IO.File]::WriteAllText($settings, $earlier, $utf8)
    $UpdateMode = 'install'
    $UpdateChannel = 'beta'
    $UpdateFrequency = 'weekly'
    Update-Settings
    Assert-Settings $earlier 'Expected only the update preferences to change' '{"updates":{"mode":"install","channel":"beta","frequency":"weekly"}}'
    # A Nightly installer sets only the channel and frequency.
    $UpdateMode = ''
    $UpdateChannel = 'nightly'
    $UpdateFrequency = 'daily'
    Update-Settings
    Assert-Settings $earlier 'Expected Nightly to keep the update mode' '{"updates":{"mode":"install","channel":"nightly","frequency":"daily"}}'
    $ImportSettings = $false
    Update-Settings
    $nightly = '{"updates":{"channel":"nightly","frequency":"daily"}}'
    Assert-Settings '{"keys":{"modifier":"win"},"look":{"wallpaperSync":true}}' 'Expected new settings to include the update channel' $nightly
    $Mode = 'Upgrade'
    $Clean = $true
    Update-Settings
    Assert-Settings $defaults 'Expected a clean upgrade to enable sync later' $nightly
    $Clean = $false
    [IO.File]::Delete($settings)
    Update-Settings
    Assert-Settings $nightly 'Expected an upgrade to create settings for the update preferences'
    $Mode = 'Install'
    $ImportSettings = $true
    $UpdateChannel = $UpdateFrequency = ''

    $keptChanges = "$folder\kept-changes.json"
    $configReply = '{"ok":true,"changes":[' +
        '{"change":"copilot-app","group":"ai","recorded":true,"applied":true},' +
        '{"change":"recall","group":"ai","recorded":true,"applied":false},' +
        '{"change":"overview-key","group":"panels","recorded":true,"applied":true},' +
        '{"change":"notification-popups","group":"panels","recorded":true,"applied":true},' +
        '{"change":"square-corners","group":"theme-sync","recorded":true,"applied":true}]}'
    $optionalGroups = 'ai','panels'
    $KeepGroups = 'ai,panels'
    Save-KeptChanges
    $configReply = '{"ok":true,"changes":[{"change":"overview-key"},{"change":"square-corners"},{"change":"copilot-app","confirm":true}]}'
    $operations.Clear()
    Set-Changes @('copilot-app','onedrive-uninstall','overview-key')
    Assert-Operations 'config,apply overview-key'
    $configReply = '{"ok":true,"changes":[{"change":"paint-ai"},{"change":"overview-key"}]}'
    $failedCommands['apply paint-ai'] = '{"ok":false,"error":"Change paused. Check System Protection and retry."}'
    $operations.Clear()
    $failures = @(Set-Changes @('paint-ai','missing','overview-key'))
    Assert-Operations 'config,apply paint-ai,apply overview-key'
    if ($failures.Count -ne 2 -or $failures[0] -ne 'Could not apply paint-ai. Change paused. Check System Protection and retry.' -or
        $failures[1] -ne 'Unknown change missing') { throw "Expected the reason for each failed change. Got $($failures -join '; ')." }
    $failedCommands.Clear()
    $configReply = '{"ok":true,"changes":[{"change":"paint-ai","allAccounts":true,"applied":false},{"change":"recall","allAccounts":true,"applied":true}]}'
    $operations.Clear()
    if (@(Set-Changes @('paint-ai','recall')).Count) { throw 'Expected an import to skip changes for all accounts' }
    Assert-Operations 'config,apply recall'
    $configReply = '{"ok":true,"changes":[{"change":"paint-ai"},{"change":"overview-key"}]}'
    $EnableSystemProtection = $true
    $operations.Clear()
    if (@(Set-Changes @('paint-ai')).Count) { throw 'Expected no failures' }
    Assert-Operations 'config,enable-system-protection,apply paint-ai'
    $EnableSystemProtection = $false
    $configReply = '{"ok":true,"changes":[{"change":"overview-key"},{"change":"square-corners"},{"change":"copilot-app","confirm":true}]}'
    $ImportSettings = $false
    foreach ($reason in 'Not installed', 'Could not check. Try again.') {
        $configReply = "{`"ok`":true,`"changes`":[{`"change`":`"recall`",`"confirm`":true,`"unavailable`":`"$reason`"}]}"
        if ("$(Set-Changes @('recall'))" -ne "$(if ($reason -ne 'Not installed') { $reason })") { throw "Expected a removal to fail only if Windows didn't say what is installed" }
    }
    $ImportSettings = $true
    $configReply = '{"ok":true,"changes":[{"change":"overview-key"},{"change":"square-corners"},{"change":"copilot-app","confirm":true}]}'
    $kept = @(Get-KeptChanges)
    if ($kept -join ',' -ne 'overview-key') { throw "Expected only applied, kept changes this agent offers. Got $($kept -join ',')." }
    $ImportSettings = $false
    if (@(Get-KeptChanges).Count) { throw 'Expected kept changes only on import' }
    $KeepGroups = ''
    Save-KeptChanges
    if (Test-Path -LiteralPath $keptChanges) { throw 'Expected an uninstall retry to forget the changes kept in the first attempt' }

    [IO.File]::Delete($settings)
    $ImportSettings = $true
    $errorMessage = try { Update-Settings } catch { $_.Exception.Message }
    if ($errorMessage -notmatch 'Cannot find the settings to import' -or (Test-Path -LiteralPath $settings)) {
        throw 'Expected missing imported settings to fail without creating new preferences'
    }
} finally {
    [IO.Directory]::Delete($folder, $true)
}
'Installer settings checks passed.'

$stepLimit = (Get-Command Invoke-UserSetup).ScriptBlock.Ast.Parameters[0].DefaultValue.Extent.Text
$answerWait = Select-String -LiteralPath "$PSScriptRoot\..\agent\crates\aeos-agent\src\pipe.rs" -Pattern 'ANSWER_WAIT: Duration = Duration::from_secs\((\d+)\)'
if ((& ([scriptblock]::Create($stepLimit))).TotalSeconds -le [int]$answerWait.Matches[0].Groups[1].Value) {
    throw 'Expected a setup step to outlast one agent request'
}

# The rest runs the real functions in temporary folders.
Microsoft.PowerShell.Management\Remove-Item -Path function:Remove-Item
. $loadFunctions 'user.ps1','receipt.ps1'
$root = Join-Path ([IO.Path]::GetTempPath()) ([IO.Path]::GetRandomFileName())
$testKey = "HKCU:\Software\aeos-test-$([IO.Path]::GetRandomFileName())"
$app = $installer = "$root\app"
$folder = "$root\local\aeos"
$config = "$root\local\Programs\aeos"
$staged = "$config-test.new"
$previous = "$config-test.old"
$userBackup = "$folder\upgrade-test"
$startupTasks = 'waku', 'waku keys'
$receipt = "$folder\installation.json"
$logs = "$folder\logs"
$settings = "$folder\settings.json"
$keptChanges = "$folder\kept-changes.json"
$desktopKey = "$testKey\Desktop"
$virtualDesktops = "$testKey\Desktops"
$aliases = "$root\aliases"
$fontFile = "$root\font.ttf"
$installId = 'test'
$installedWaku = $version
$KeepGroups = $Changes = $Restore = ''
$KeepWallpaper = $DeleteSettings = $Clean = $Rollback = $ImportSettings = $false
$account = [Security.Principal.WindowsIdentity]::GetCurrent()
$client = {
    if ('quit' -in $args) { $script:shellRuns = $false }
    if ('enable' -in $args) {
        $script:shellTask = [pscustomobject]@{
            TaskName = 'waku'; Actions = @{Arguments = "--config-home $config $($args[4..99] -join ' ')"}; Triggers = @([pscustomobject]@{Enabled = $true})
            Settings = [pscustomobject]@{RestartCount = 0; RestartInterval = ''}
        }
    }
    if ('disable' -in $args) { $script:shellTask = $null }
    $script:LASTEXITCODE = if ('status' -in $args -and !$shellRuns) { 2 } else { 0 }
    if ('status' -in $args -and $shellRuns) { 'running; pid=1; error=none' }
}
function Start-Process { $script:shellRuns = $true; @{HasExited = $false} }
# A task cmdlet without a stand-in would load its module, which replaces the other stand-ins and changes real tasks.
Import-Module Microsoft.PowerShell.Management, Microsoft.PowerShell.Utility
$PSModuleAutoLoadingPreference = 'None'
function Get-ScheduledTask($TaskName) { $shellTask | Where-Object { !$TaskName -or $_.TaskName -in $TaskName } }
function Export-ScheduledTask { 'startup task' }
function New-ScheduledTaskTrigger { [pscustomobject]@{Delay = ''} }
function Set-ScheduledTask($InputObject) { $script:shellTask = $InputObject }
function Get-Process { }
function Start-ScheduledTask { $script:shellRuns = $true }
$supervisorCommands = [Collections.Generic.List[string]]::new()
$supervisorResult = 'works'
function Invoke-Supervisor([string]$Command) {
    $supervisorCommands.Add($Command)
    if ($supervisorResult -eq 'blocked') { throw 'blocked' }
    $script:shellRuns = $supervisorResult -eq 'works' -and $Command -eq 'start'
    $supervisorResult -eq 'works'
}
$failedCommands.Clear()

function Write-File([string]$Path, [string]$Text) {
    New-Item -ItemType Directory -Path (Split-Path $Path) -Force | Out-Null
    [IO.File]::WriteAllText($Path, $Text)
}
function Read-Folder([string]$Path) {
    (Get-ChildItem -LiteralPath $Path -Recurse -File -ErrorAction SilentlyContinue | ForEach-Object {
        $_.FullName.Substring($Path.Length + 1) + '=' + [IO.File]::ReadAllText($_.FullName)
    } | Sort-Object) -join ', '
}
function Assert-Folder([string]$Path, [string]$Expected, [string]$Message) {
    $actual = Read-Folder $Path
    if ($actual -ne $Expected) { throw "$Message. Expected $Expected. Got $actual." }
}
function Set-Package([hashtable]$Files) {
    if (Test-Path "$installer\shell") { Remove-Item "$installer\shell" -Recurse }
    foreach ($name in $Files.Keys) { Write-File "$installer\shell\$name" $Files[$name] }
}
function Reset-Installation {
    foreach ($path in $installer, "$root\local") { if (Test-Path $path) { Remove-Item $path -Recurse -Force } }
    New-Item -ItemType Directory -Path $folder, (Split-Path $config) -Force | Out-Null
    Set-ItemProperty -Path $desktopKey -Name Wallpaper -Value 'C:\Pictures\mine.png'
    New-ItemProperty -Path "$virtualDesktops\one" -Name Wallpaper -PropertyType String -Value '' -Force | Out-Null
    $script:state = @{id=$installId; package=$null; font=$false; shell=$false; startup=$false}
    $script:shellTask = $null
    Set-Package @{'shell.qml'='1'; 'wallpapers\a.png'='a'; 'wallpapers\b.png'='b'}
    $script:Mode = 'Install'
}

try {
    New-Item -Path $desktopKey, "$virtualDesktops\one" -Force | Out-Null
    [IO.Directory]::CreateDirectory($root) | Out-Null
    [IO.File]::WriteAllText($fontFile, '')

    # A write that fails partway keeps the old receipt.
    Reset-Installation
    Save-Receipt
    $state.shell = $true
    [IO.Directory]::CreateDirectory("$receipt.tmp") | Out-Null
    $lock = [IO.File]::Open($receipt, 'Open', 'Read', 'ReadWrite')
    try { Save-Receipt } catch { } finally { $lock.Dispose() }
    if ((Get-Receipt).shell) { throw 'Expected a failed receipt write to keep the old receipt' }
    [IO.Directory]::Delete("$receipt.tmp")
    Save-Receipt
    if (!(Get-Receipt).shell) { throw 'Expected the new receipt' }

    foreach ($record in 'desktop.json', 'recovery.json', 'recovery-look.json', 'supervisor.json') { Write-File "$folder\$record" 'null' }
    Finish-Removal
    Finish-Removal
    Assert-Folder $folder '' 'Expected a repeated final step to succeed'
    [IO.File]::WriteAllText($receipt, $validReceipt.Replace('test', 'other'))
    $errorMessage = try { Finish-Removal } catch { $_.Exception.Message }
    if ($errorMessage -notmatch 'mismatched') { throw 'Expected another installation''s receipt to stay' }
    'Installer receipt checks passed.'

    # Uninstall deletes the records of a return to Windows and of a desktop without Explorer, so it finishes those first.
    foreach ($case in @(
        @('null', ''), @('{"remaining":[],"was_auto_hidden":true}', ''),
        @('{"remaining":["taskbar"],"was_auto_hidden":false}', 'recover'), @('{', 'recover'), @('', 'recover'),
        @('{}', 'recover'), @('[]', 'recover'), @('{"remaining":null}', 'recover'),
        @('{"session":0,"owner":"explorer","pending":null}', '', 'desktop.json'),
        @('{"session":7,"owner":"aeos","pending":null}', 'recover', 'desktop.json'),
        @('{"session":7,"owner":"explorer","pending":"aeos"}', 'recover', 'desktop.json'),
        @('{', 'recover', 'desktop.json'), @('', 'recover', 'desktop.json')
    )) {
        foreach ($supervisorResult in 'works', 'fails', 'blocked') {
            Reset-Installation
            Install-Shell
            Write-File "$folder\$(if ($case[2]) { $case[2] } else { 'recovery.json' })" $case[0]
            $supervisorCommands.Clear()
            $operations.Clear()
            $Mode = 'Remove'
            $errorMessage = try { Remove-Shell } catch { $_.Exception.Message }
            if ($supervisorCommands -join ',' -ne $case[1]) { throw "Unexpected recovery before uninstall for $($case[0]): $supervisorCommands" }
            $isBlocked = $errorMessage -match 'Some of Windows did not come back|blocked'
            if ($isBlocked -ne ($case[1] -and $supervisorResult -ne 'works')) { throw "Unexpected uninstall result for $($case[0]): $errorMessage" }
            if ($missing = $mandatory -split ',' | Where-Object { $_ -notin $operations }) { throw "Expected uninstall to try every step. Missing $($missing -join ', ')." }
            if ($isBlocked -ne (Test-Path "$config\shell.qml")) { throw 'Expected only a finished recovery to let uninstall continue' }
        }
    }
    $supervisorResult = 'works'

    # A failed first install leaves nothing that blocks the next one.
    $saveTask = ${function:Set-ScheduledTask}
    $supervisor = ${function:Invoke-Supervisor}
    $writeToDisk = ${function:Write-ToDisk}
    $fontFile = "$root\local\Fonts\font.ttf"
    $fontKey = "$testKey\Fonts"
    $fontName = 'test'
    $getPackage = ${function:Get-AppxPackage}
    $addPackage = ${function:Add-AppxPackage}
    $removePackage = ${function:Remove-AppxPackage}
    function Get-AppxPackage { if ($wakuName) { @{Version=$version; PackageFullName=$wakuName} } }
    function Add-AppxPackage {
        $script:wakuName = "JanDeDobbeleer.Waku_${version}_x64__id"
        if ($failure -eq 'waku') { throw 'denied' }
    }
    function Remove-AppxPackage($Package) { if ($Package -eq $wakuName) { $script:wakuName = $null } }
    foreach ($failure in 'waku', 'font copy', 'font name', 'Copy-Item', 'move', 'startup') {
        Reset-Installation
        [IO.File]::WriteAllText("$app\IosevkaNerdFont-Regular.ttf", 'font')
        $wakuName = $null
        function Test-FontInstalled { $false }
        Prepare-Install
        if ($failure -eq 'font copy') {
            function Write-ToDisk($Path, $Bytes) {
                if ($Path -ne "$fontFile.tmp") { & $writeToDisk $Path $Bytes; return }
                [IO.File]::WriteAllText($Path, 'fo')
                throw 'disk full'
            }
        }
        if ($failure -eq 'font name') { function New-ItemProperty { throw 'denied' } }
        if ($failure -eq 'Copy-Item') {
            function Copy-Item($Destination) { Write-File "$Destination\shell.qml" '1'; throw 'disk full' }
        } elseif ($failure -eq 'move') {
            function Switch-Shell { throw 'denied' }
        } else {
            function Set-ScheduledTask { throw 'denied' }
        }
        $errorMessage = try { Install-Shell } catch { $_.Exception.Message }
        if ($failure -eq 'Copy-Item') { Microsoft.PowerShell.Management\Remove-Item function:Copy-Item }
        if ($failure -eq 'font name') { Microsoft.PowerShell.Management\Remove-Item function:New-ItemProperty }
        ${function:Set-ScheduledTask} = $saveTask
        . $loadFunctions 'user.ps1'
        ${function:Invoke-Supervisor} = $supervisor
        if ($errorMessage -notmatch 'disk full|denied') { throw "Expected the install to fail. Got $errorMessage." }
        $Mode = 'Remove'
        $Rollback = $true
        Remove-Shell
        Finish-Removal
        $Rollback = $false
        $Mode = 'Install'
        Prepare-Install
        Assert-Folder "$root\local\Programs" '' "Expected rollback after $failure to clean up"
        Assert-Folder "$root\local\Fonts" '' "Expected rollback after $failure to remove the font"
        if ($wakuName -or (Get-Item $fontKey -ErrorAction SilentlyContinue).ValueCount) { throw "Expected rollback after $failure to remove waku and the font's entry" }
    }
    ${function:Get-AppxPackage} = $getPackage
    ${function:Add-AppxPackage} = $addPackage
    ${function:Remove-AppxPackage} = $removePackage
    $fontFile = "$root\font.ttf"

    # Only disabling the logs stops the shell's log. Uninstall removes them, unless the installation failed.
    Reset-Installation
    foreach ($case in @(
        @($null, $true), @('{"logs":{"level":"basic"}}', $true), @('{"logs":{"level":"detailed"}}', $true),
        @('{"logs":{"level":"disabled"}}', $false), @('{', $false)
    )) {
        if ($case[0]) { [IO.File]::WriteAllText($settings, $case[0]) }
        Enable-Startup
        $hasLog = $shellTask.Actions.Arguments.EndsWith("--no-keys --no-tiling --log-file $logs\waku.log")
        if ($hasLog -ne $case[1]) { throw "Unexpected startup options for $($case[0]): $($shellTask.Actions.Arguments)" }
    }
    [IO.File]::Delete($settings)
    foreach ($number in 0..3) { Write-File "$folder\waku.log$(if ($number) { ".$number" })" $number }
    Move-EarlierLogs
    Move-EarlierLogs
    Assert-Folder $folder 'logs\waku.log.1=0, logs\waku.log.2=1, logs\waku.log.3=2' 'Expected the earlier logs to move'
    $Rollback = $true
    Finish-Removal
    $Rollback = $false
    if (!(Test-Path "$logs\waku.log.1")) { throw 'Expected the logs of a failed installation to stay' }
    Finish-Removal
    Assert-Folder $folder '' 'Expected uninstall to remove the logs'

    # Upgrades keep added files and back up edited ones.
    Reset-Installation
    $applied = [Collections.Generic.List[string]]::new()
    & {
        function Invoke-Agent { $applied.Add($args -join ' ') }
        Install-Shell
    }
    if ($applied.Count) { throw "Expected setup to change only the Windows settings the user picks. Got $($applied -join ', ')." }
    if ($shellTask.Triggers.Enabled -or $shellTask.Settings.RestartCount) { throw 'Expected only the supervisor to start the shell' }
    Write-File "$config\wallpapers\mine.png" 'mine'
    Write-File "$config\shell.qml" 'edited'
    Write-File "$config\wallpapers\c.png" 'my c'
    $list = foreach ($file in Get-ChildItem "$installer\shell" -Recurse -File) {
        "$((Get-FileHash -LiteralPath $file.FullName).Hash) $($file.FullName.Substring("$installer\shell\".Length))"
    }
    [IO.File]::WriteAllLines("$installer\shell-files.txt", [string[]]$list)
    Set-Package @{'shell.qml'='2'; 'wallpapers\a.png'='a2'; 'wallpapers\c.png'='c'}
    $Mode = 'Upgrade'
    $shellRuns = $true
    function Copy-Item { throw 'disk full' }
    $errorMessage = try { Update-Shell } catch { $_.Exception.Message }
    Microsoft.PowerShell.Management\Remove-Item function:Copy-Item
    if ($errorMessage -notmatch 'disk full') { throw "Expected the upgrade to fail. Got $errorMessage." }
    Assert-Folder $config 'shell.qml=edited, wallpapers\a.png=a, wallpapers\b.png=b, wallpapers\c.png=my c, wallpapers\mine.png=mine' 'Expected a failed upgrade to keep the old shell'
    if (!$shellRuns) { throw 'Expected a failed copy to leave the shell running' }
    $lock = [IO.File]::Open("$config\wallpapers\a.png", 'Open', 'Read', 'Read')
    try { $errorMessage = try { Update-Shell } catch { $_.Exception.Message } } finally { $lock.Dispose() }
    if ($errorMessage -notmatch 'Close programs') { throw "Expected a file in use to stop the upgrade. Got $errorMessage." }
    Assert-Folder $config 'shell.qml=edited, wallpapers\a.png=a, wallpapers\b.png=b, wallpapers\c.png=my c, wallpapers\mine.png=mine' 'Expected a blocked upgrade to keep the old shell'
    # Setup can stop between moving the old shell away and the new one in.
    [IO.Directory]::Move($config, $previous)
    Update-Shell
    Complete-Shell
    Assert-Folder $config 'shell.qml=2, wallpapers\a.png=a2, wallpapers\c.png=c, wallpapers\mine.png=mine' 'Expected the new shell with the added picture'
    Assert-Folder "$folder\shell-backup" 'shell.qml=edited, wallpapers\c.png=my c' 'Expected backups of the edited files'
    if ((Test-Path $staged) -or (Test-Path $previous)) { throw 'Expected no leftover shell folders' }

    # A second upgrade keeps the first backup.
    foreach ($text in 'edited again', 'edited') {
        Write-File "$config\shell.qml" $text
        Update-Shell
        Complete-Shell
    }
    Assert-Folder "$folder\shell-backup" 'shell.qml.2=edited again, shell.qml=edited, wallpapers\c.png=my c' 'Expected one backup for each edit'

    # Only this installation's copies, or a shell an earlier version moved away, can be replaced.
    foreach ($name in 'aeos.new', 'aeos.old') { Write-File "$root\local\Programs\$name\mine.txt" 'mine' }
    Update-Shell
    Complete-Shell
    [IO.Directory]::Move($config, "$root\moved")
    $errorMessage = try { Restore-Shell; if (Test-Path $config) { 'moved an unrelated folder' } } catch { $_.Exception.Message }
    if ($errorMessage) { throw $errorMessage }
    [IO.Directory]::Move("$root\moved", $config)
    $Mode = 'Remove'
    Remove-Shell
    Assert-Folder "$root\local\Programs" 'aeos.new\mine.txt=mine, aeos.old\mine.txt=mine, aeos\wallpapers\mine.png=mine' 'Expected unrelated folders to stay'
    & {
        function Get-AppxPackage { }
        $client = { throw 'Uninstall retry called the missing wakuc.exe' }
        Remove-Shell
    }
    Reset-Installation
    Write-File "$config.old\shell.qml" 'old'
    Write-File "$config.old\modules\Aeos\Bar\qmldir" 'module'
    Restore-Shell
    Assert-Folder $config 'modules\Aeos\Bar\qmldir=module, shell.qml=old' 'Expected the shell an interrupted Beta 7 upgrade moved away'
    'Installer shell checks passed.'

    # Uninstall keeps the picture Windows still shows.
    foreach ($desktop in 'desktop', 'virtual desktop', 'unreadable') {
        Reset-Installation
        Install-Shell
        $path = "$config\wallpapers\a.png"
        if ($desktop -eq 'desktop') { Set-ItemProperty -Path $desktopKey -Name Wallpaper -Value $path.Replace('\', '/') }
        if ($desktop -eq 'virtual desktop') { Set-ItemProperty -Path "$virtualDesktops\one" -Name Wallpaper -Value $path }
        if ($desktop -eq 'unreadable') { New-ItemProperty -Path "$virtualDesktops\one" -Name Wallpaper -PropertyType Binary -Value ([byte[]](1, 2)) -Force | Out-Null }
        foreach ($name in 'waku.log', 'waku.log.1', 'waku.log.notes') { Write-File "$folder\$name" '' }
        $Mode = 'Remove'
        $KeepWallpaper = $true
        Remove-Shell
        Finish-Removal
        $expected = if ($desktop -eq 'unreadable') { 'wallpapers\a.png=a, wallpapers\b.png=b' } else { 'wallpapers\a.png=a' }
        Assert-Folder $config $expected "Expected the picture on the $desktop to stay"
        Assert-Folder $folder 'waku.log.notes=' 'Expected only waku''s logs to go'
        $KeepWallpaper = $false
        $Mode = 'Install'
        Prepare-Install
        Install-Shell
        Assert-Folder $config 'shell.qml=1, wallpapers\a.png=a, wallpapers\b.png=b' 'Expected a reinstall over the kept picture'
    }

    # Names that differ only in case are separate settings.
    Reset-Installation
    $json = ('{"look":{"customThemes":{"Ocean":{"base":"dustveil","colors":{}},"ocean":{"base":"dracula","colors":{}},"S{0}d":{"base":"dracula","colors":{}}}},"tiling":{"ratio":0.55},"keys":{"modifier":"alt","unavailable":["launcher"]}}').Replace('S{0}d', "S$([char]0xFC)d")
    [IO.File]::WriteAllText($settings, $json, $utf8)
    $Mode = 'Upgrade'
    Update-Settings
    Assert-Settings ($json.Replace(',"unavailable":["launcher"]', '')) 'Expected only the obsolete key setting to go'

    # An import syncs the wallpaper again, and an upgrade leaves the user's own alone.
    $synced = '{"look":{"wallpaperSync":true,"syncedTheme":"dustveil"}}'
    [IO.File]::WriteAllText($settings, $synced, $utf8)
    Update-Settings
    Assert-Settings $synced 'Expected an upgrade to remember the synced wallpaper'
    $Mode = 'Prepare'
    $ImportSettings = $true
    Update-Settings
    $ImportSettings = $false
    $Mode = 'Upgrade'
    Assert-Settings '{"look":{"wallpaperSync":true}}' 'Expected an import to sync the wallpaper again'

    # Only a setting copy still needed for rollback can remain.
    [IO.File]::WriteAllText($settings, $json, $utf8)
    $held = [IO.File]::Open($settings, 'Open', 'Read', 'Read')
    try { $errorMessage = try { Update-Settings } catch { $_.Exception.Message } } finally { $held.Dispose() }
    if (!$errorMessage) { throw 'Expected the settings write to fail' }
    Assert-Folder $folder "settings.json=$json" 'Expected the earlier settings and no copy after a failed write'
    Reset-Installation
    Install-Shell
    $earlier = "settings-$([guid]::NewGuid())"
    foreach ($name in 'settings.json', "$earlier.bak", "$earlier.bak.tmp", "$earlier.bak.absent", "$earlier.tmp") { Write-File "$folder\$name" '' }
    foreach ($name in 'settings-personal.bak', 'settings-local.tmp', 'settings-notes.txt') { Write-File "$folder\$name" '' }
    $Mode = 'Remove'
    $DeleteSettings = $true
    Remove-Shell
    Finish-Removal
    $DeleteSettings = $false
    Assert-Folder $folder 'settings-local.tmp=, settings-notes.txt=, settings-personal.bak=' 'Expected only settings copies to go'

    # One list decides which groups exist.
    $optionalGroups = 'ai', 'panels'
    $KeepGroups = 'all'
    if ((Get-KeptGroups) -join ',' -ne 'ai,panels') { throw 'Expected every group to stay' }
    $KeepGroups = 'panels'
    if ((Get-KeptGroups) -join ',' -ne 'panels') { throw 'Expected one group to stay' }
    $KeepGroups = 'panels,unknown'
    $operations.Clear()
    $errorMessage = try { Remove-Shell } catch { $_.Exception.Message }
    if ($errorMessage -notmatch 'unknown') { throw 'Expected an unknown group to fail' }
    Assert-Operations ''

    $downloads = "$root\wallpapers"
    foreach ($name in 'one\listed.png', 'one\stray.png', 'two\listed.png.partial') { Write-File "$downloads\$name" 'x' }
    Remove-UnlistedFiles $downloads 'one\listed.png'
    Assert-Folder $downloads 'one\listed.png=x' 'Expected only listed wallpapers in the package'
    'Installer cleanup checks passed.'
} finally {
    if (Test-Path $testKey) { Remove-Item $testKey -Recurse -Force }
    if (Test-Path $root) { [IO.Directory]::Delete($root, $true) }
}
