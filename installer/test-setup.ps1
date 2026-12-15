$ErrorActionPreference = 'Stop'

# Load only the function under test. All Task Scheduler commands below are stubs.
$parseErrors = $null
$script = [System.Management.Automation.Language.Parser]::ParseFile(
    (Join-Path $PSScriptRoot 'setup.ps1'), [ref]$null, [ref]$parseErrors
)
if ($parseErrors) { throw ($parseErrors | Out-String) }
$function = $script.Find({
    param($node)
    $node -is [System.Management.Automation.Language.FunctionDefinitionAst] -and $node.Name -eq 'Invoke-UserSetup'
}, $false)
. ([scriptblock]::Create($function.Extent.Text))

$Mode = 'Upgrade'
$Modifier = 'Win'
$Font = 'Iosevka NF'
$KeepSnap = $KeepAnimations = $KeepWallpaper = $DeleteSettings = $Clean = $false
$Changes = $Restore = $KeepGroups = ''
$sid = 'test'
$policy = 'test'
$setup = 'test'
$before = [datetime]'2026-01-01'
$run = $before.AddMinutes(1)

function New-ScheduledTaskAction($Execute, $Argument) { 'test' }
function New-ScheduledTaskPrincipal($UserId, $LogonType, $RunLevel) { 'test' }
function Register-ScheduledTask($TaskName, $Action, $Principal, $Settings) { }
function Start-ScheduledTask($TaskName) { $script:operations.Add('start') }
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

function Reset-Fixture($Samples, $States) {
    $script:samples = [Collections.Queue]::new($Samples)
    $script:states = [Collections.Queue]::new($States)
    $script:operations = [Collections.Generic.List[string]]::new()
    $script:failCleanup = $script:timeOut = $script:waited = $false
}

function Assert-Operations([string]$Expected) {
    $actual = $script:operations -join ','
    if ($actual -ne $Expected) { throw "Expected $Expected. Got $actual." }
}

Reset-Fixture @('baseline missing', @($before, 1), @($run, 1), @($run, 1), @($run, 1), 'result missing', @($run, 1), @($run, 0)) @('missing', 'Running', 'Ready', 'Ready')
if ((Invoke-UserSetup) -ne 0) { throw 'Expected success after transient query failures' }
Assert-Operations 'start,unregister'

$Clean = $true
Reset-Fixture @(@($before, 0), @($run, 0), @($run, 2)) @('Ready')
if ((Invoke-UserSetup) -ne 2) { throw 'Expected the clean installation warning' }
Assert-Operations 'start,unregister'

$Clean = $false
Reset-Fixture @(@($before, 0), @($run, 0), @($run, 1)) @('Ready')
$script:failCleanup = $true
$errorMessage = try { Invoke-UserSetup } catch { $_.Exception.Message }
if ($errorMessage -notmatch 'User setup failed \(exit code 1\)' -or
    $errorMessage -notmatch 'Unregister-ScheduledTask: could not unregister') {
    throw "Expected both the user setup and cleanup errors. Got $errorMessage."
}
Assert-Operations 'start,unregister'

Reset-Fixture @(,@($before, 0)) @()
$script:timeOut = $true
$errorMessage = try { Invoke-UserSetup ([TimeSpan]::FromSeconds(1)) } catch { $_.Exception.Message }
if ($errorMessage -notmatch 'User setup timed out. Get-ScheduledTaskInfo: task info missing') {
    throw "Expected the timeout and query error. Got $errorMessage."
}
Assert-Operations 'start,stop,unregister'

'Installer task polling checks passed.'
