param(
    [Parameter(Mandatory)][ValidateSet('Install','Upgrade','Remove')][string]$Mode,
    [ValidateSet('Win','Alt','CtrlAlt')][string]$Modifier = 'Win',
    [ValidatePattern('^[^"\\\x00-\x1f]{1,100}$')][string]$Font = 'Iosevka NF',
    [ValidatePattern('^[a-z-]{1,40}$')][string]$Theme = 'dustveil',
    [ValidatePattern('^[A-Za-z]{1,40}$')][string]$Layout = 'mainStack',
    [switch]$KeepSnap, [switch]$KeepAnimations, [switch]$KeepWallpaper, [switch]$DeleteSettings,
    [ValidatePattern('^([a-z-]+(,|$))*$')][string]$Changes = '',
    [switch]$Clean, [switch]$Rollback, [switch]$ImportSettings,
    [ValidatePattern('^([a-z-]+(,|$))*$')][string]$Restore = '',
    [ValidatePattern('^((remaps|pointer|window-behavior|panels|ai|ads|web-and-cloud|privacy|theme-sync|sign-in)(,|$))*$')][string]$KeepGroups = ''
)

$ErrorActionPreference = 'Stop'
$account = [Security.Principal.WindowsIdentity]::GetCurrent()
if ([Security.Principal.WindowsPrincipal]::new($account).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw 'The user setup must run without elevation'
}
$folder = "$env:LOCALAPPDATA\aeos"
$config = "$env:LOCALAPPDATA\Programs\aeos"
$settings = "$folder\settings.json"
$receipt = "$folder\installation.json"
# Names of the Windows changes the user kept at uninstall. Importing settings applies them again.
$keptChanges = "$folder\kept-changes.json"
$fontKey = 'HKCU:\Software\Microsoft\Windows NT\CurrentVersion\Fonts'
$fontName = 'Iosevka NF Regular (TrueType)'
$fontFile = "$env:LOCALAPPDATA\Microsoft\Windows\Fonts\IosevkaNerdFont-Regular.ttf"
$aliases = "$env:LOCALAPPDATA\Microsoft\WindowsApps"
$client = "$aliases\wakuc.exe"
$aeosctl = "$PSScriptRoot\aeosctl.exe"
$version = (Get-Content -LiteralPath "$PSScriptRoot\WAKU_VERSION" -Raw).Trim() + '.0'
$utf8 = [Text.UTF8Encoding]::new($false)
# Plain string: Get-Content adds file properties that ConvertTo-Json would save in the receipt.
$installId = [string](Get-Content -LiteralPath "$PSScriptRoot\owner.txt" -Tail 1)

function Save-Receipt {
    [IO.File]::WriteAllText($receipt, ($state | ConvertTo-Json), $utf8)
}

# Optional groups the agent knows, in installer order.
$optionalGroups = 'remaps','pointer','window-behavior','panels','ai','ads','web-and-cloud','privacy','theme-sync','sign-in'

<#
.SYNOPSIS
Whether every failure is an app Windows may no longer have to register again during uninstall.
#>
function Test-PackageFailures($Failed) {
    if ($Failed -isnot [array] -or !$Failed.Count) { return $false }
    foreach ($failure in $Failed) {
        if ($failure -isnot [pscustomobject] -or $failure.change -isnot [string] -or
            $failure.change -cnotin 'copilot-app','widgets-app') { return $false }
    }
    return $true
}

function Invoke-Agent {
    $answer = & $aeosctl @args --json | ConvertFrom-Json
    if ($answer.ok -is [bool]) {
        if (!$LASTEXITCODE -and $answer.ok) { return }
        if ($LASTEXITCODE -and !$answer.ok -and $args[0] -eq 'revert' -and $args[1] -eq '--group' -and
            (Test-PackageFailures $answer.failed)) { return }
    }
    throw "Could not $($args -join ' '). Check aeosctl status."
}

<#
.SYNOPSIS
Runs the uninstaller Windows registered for this account's OneDrive, without elevation.
The elevated agent never runs it, because OneDriveSetup.exe lives where any of the user's programs can replace it.
#>
function Uninstall-OneDrive {
    $entry = Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\OneDriveSetup.exe' -ErrorAction SilentlyContinue
    if (!$entry) { return }
    if ($entry.UninstallString -notmatch '^"?(?<exe>[^"]+\\OneDriveSetup\.exe)"?\s+/uninstall') { throw 'Unexpected OneDrive uninstall entry' }
    $exe = $Matches.exe
    if (!$exe.StartsWith("$env:LOCALAPPDATA\Microsoft\OneDrive\", [StringComparison]::OrdinalIgnoreCase)) {
        throw 'OneDrive is not installed for this account only'
    }
    $process = Start-Process -FilePath $exe -ArgumentList '/uninstall' -Wait -PassThru
    if ($process.ExitCode) { throw 'OneDrive did not uninstall' }
}

<#
.SYNOPSIS
Applies the changes the installer picked. Skips missing apps and features. The installer confirmed
removals and leaves them out of silent installs.
#>
function Set-Changes([string[]]$Requested) {
    $status = & $aeosctl status --json | ConvertFrom-Json
    if ($LASTEXITCODE) { throw 'Could not read the agent status' }
    foreach ($change in $Requested) {
        if ($change -eq 'onedrive-uninstall') { Uninstall-OneDrive; continue }
        if ($change -in 'wallpaper-sync','lock-screen-sync') { continue }
        if ($change -eq 'onedrive-startup' -and 'onedrive-uninstall' -in $Requested) { continue }
        $entry = $status.changes | Where-Object { $_.change -eq $change }
        if (!$entry) { throw "Unknown change $change" }
        if ($entry.unavailable) { continue }
        if ($entry.confirm) { Invoke-Agent apply $change --confirm-removal } else { Invoke-Agent apply $change }
    }
}

function Split-Choices([string]$List) {
    @($List -split ',' | Where-Object { $_ })
}

function Restore-Choices {
    foreach ($choice in (Split-Choices $Restore)) {
        $targets = switch ($choice) {
            'wallpaper-sync' { 'wallpaper'; 'all-desktops-wallpaper' }
            'lock-screen-sync' { 'lock-screen' }
            default { $choice }
        }
        foreach ($target in $targets) {
            try { Invoke-Agent revert $target }
            catch { "Could not restore $target. Check aeosctl status." }
        }
    }
}


# keys.unavailable is obsolete since the agent's keyboard hook took over the bindings.
function Update-Settings {
    $overrides = [pscustomobject]@{}
    # A new install replaces settings an earlier install left, unless the user imports them.
    $keep = if ($Mode -eq 'Install') { $ImportSettings } else { !$Clean }
    if ($keep -and (Test-Path -LiteralPath $settings)) {
        $overrides = Get-Content -Raw -Encoding UTF8 -LiteralPath $settings | ConvertFrom-Json
        if ($overrides -isnot [pscustomobject]) { throw 'Invalid settings.json' }
    }
    if ($Mode -eq 'Upgrade' -and !$Clean -and (!$overrides.keys -or !$overrides.keys.PSObject.Properties['unavailable'])) { return }
    if (!$overrides.PSObject.Properties['keys']) { $overrides | Add-Member keys ([pscustomobject]@{}) }
    if ($overrides.keys -isnot [pscustomobject]) { throw 'Invalid key settings' }
    if ($Mode -eq 'Install' -or $Clean) {
        $chosen = Split-Choices $Changes
        # Imported settings keep their own modifier, font, theme, and layout. The wizard skips those pages.
        $choose = !$ImportSettings
        if ($choose) { $overrides.keys | Add-Member modifier (@{ Win='win'; Alt='alt'; CtrlAlt='ctrl + alt' }[$Modifier]) -Force }
        if (($choose -and ($Font -ne 'Iosevka NF' -or $Theme -ne 'dustveil')) -or 'wallpaper-sync' -in $chosen -or 'lock-screen-sync' -in $chosen) {
            if (!$overrides.PSObject.Properties['look']) { $overrides | Add-Member look ([pscustomobject]@{}) }
            if ($overrides.look -isnot [pscustomobject]) { throw 'Invalid look settings' }
            if ($choose -and $Font -ne 'Iosevka NF') { $overrides.look | Add-Member font $Font -Force }
            if ($choose -and $Theme -ne 'dustveil') { $overrides.look | Add-Member theme $Theme -Force }
            if ('wallpaper-sync' -in $chosen) { $overrides.look | Add-Member wallpaperSync $true -Force }
            if ('lock-screen-sync' -in $chosen) { $overrides.look | Add-Member lockScreenSync $true -Force }
        }
        if ($choose -and $Layout -ne 'mainStack') {
            if (!$overrides.PSObject.Properties['tiling']) { $overrides | Add-Member tiling ([pscustomobject]@{}) }
            if ($overrides.tiling -isnot [pscustomobject]) { throw 'Invalid tiling settings' }
            $overrides.tiling | Add-Member layout $Layout -Force
        }
    }
    $overrides.keys.PSObject.Properties.Remove('unavailable')
    $temp = Join-Path $folder ([IO.Path]::GetRandomFileName())
    [IO.File]::WriteAllText($temp, ($overrides | ConvertTo-Json -Depth 64), $utf8)
    Move-Item -LiteralPath $temp -Destination $settings -Force
}

function Install-Shell {
    if (Test-Path -LiteralPath $config) { throw 'Config directory already exists' }
    if (Test-Path -LiteralPath $receipt) { throw 'An install receipt already exists' }
    if (Get-ScheduledTask -TaskName 'waku','waku keys' -ErrorAction SilentlyContinue) { throw 'Existing waku startup tasks found' }
    if (Get-Process waku,wakukeys -ErrorAction SilentlyContinue) { throw 'Close waku and wakukeys before installing' }
    $package = Get-AppxPackage JanDeDobbeleer.Waku
    if ($package -and $package.Version -ne $version) { throw "Aeos needs waku $version. Existing package kept." }
    Save-Receipt
    if (!$package) {
        Add-AppxPackage -Path "$PSScriptRoot\waku.msix"
        $state.package = (Get-AppxPackage JanDeDobbeleer.Waku).PackageFullName
        Save-Receipt
    }
    if ((Get-AppxPackage JanDeDobbeleer.Waku).Version -ne $version) { throw 'Unexpected waku version' }
    Add-Type -AssemblyName System.Drawing
    if ('Iosevka NF' -notin [Drawing.Text.InstalledFontCollection]::new().Families.Name -and !(Test-Path -LiteralPath $fontFile)) {
        New-Item -ItemType Directory -Force -Path (Split-Path $fontFile) | Out-Null
        Copy-Item -LiteralPath "$PSScriptRoot\IosevkaNerdFont-Regular.ttf" -Destination $fontFile
        if (!(Test-Path $fontKey)) { New-Item -Path $fontKey | Out-Null }
        New-ItemProperty -Path $fontKey -Name $fontName -PropertyType String -Value $fontFile | Out-Null
        $state.font = $true
        Save-Receipt
    }
    Copy-Item -LiteralPath "$PSScriptRoot\shell" -Destination $config -Recurse
    $state.shell = $true
    Save-Receipt
    Update-Settings
    $trial = Start-Process -FilePath "$aliases\waku.exe" -ArgumentList "--config-home ""$config"" --keep-taskbar --no-tiling --no-keys --no-hotkeys --no-tray" -PassThru -WindowStyle Hidden
    try {
        for ($i = 0; $i -lt 30; $i++) {
            Start-Sleep -Milliseconds 500
            if ($trial.HasExited) { throw 'The shell exited unexpectedly' }
            $status = & $client --config-home $config status
            if (!$LASTEXITCODE -and $status -match 'error=none') { break }
        }
        if ($LASTEXITCODE -or $status -notmatch 'error=none') { throw 'The shell did not start' }
    } finally {
        & $client --config-home $config quit | Out-Null
    }
    foreach ($change in 'snap-assist','snap-bar','snap-flyout','animations') { Invoke-Agent apply $change }
    Enable-Startup
    $state.startup = $true
    Save-Receipt
}

# Only a waku package that Aeos installed is updated. prepare.ps1 stops an upgrade before any change otherwise.
function Update-Waku {
    if ((Get-AppxPackage JanDeDobbeleer.Waku).Version -eq $version) { return }
    if (!$state.package) { throw "Aeos needs waku $version. Existing package kept." }
    Add-AppxPackage -Path "$PSScriptRoot\waku.msix" -ForceUpdateFromAnyVersion -ForceApplicationShutdown
    $state.package = (Get-AppxPackage JanDeDobbeleer.Waku).PackageFullName
    Save-Receipt
    if ((Get-AppxPackage JanDeDobbeleer.Waku).Version -ne $version) { throw 'Unexpected waku version' }
}

function Enable-Startup {
    # The agent's keyboard hook owns every binding, so waku never starts wakukeys. The agent tiles
    # windows, so waku's tiler stays off. The log shows why the shell stopped after a crash.
    & $client --config-home $config startup enable -- --no-keys --no-tiling --log-file "$folder\waku.log"
    if ($LASTEXITCODE) { throw 'Could not enable startup' }
}

function Stop-Shell {
    & $client --config-home $config quit | Out-Null
    # quit returns before waku exits, and waku keeps its log open until then.
    for ($attempt = 0; $attempt -lt 40; $attempt++) {
        & $client --config-home $config status | Out-Null
        if ($LASTEXITCODE -eq 2) { return }
        Start-Sleep -Milliseconds 250
    }
    throw 'The shell did not quit'
}

function Remove-Keys {
    $daemon = "$aliases\wakukeys.exe"
    if (Test-Path -LiteralPath $daemon) {
        $status = & $daemon status | Out-String
        if ($status.Trim().EndsWith("config=$config\keys.conf", [StringComparison]::OrdinalIgnoreCase)) {
            & $daemon stop | Out-Null
        }
    }
    $keys = "$config\keys.conf"
    if ((Test-Path -LiteralPath $keys) -and (Get-Content -LiteralPath $keys -First 1) -eq '# Generated by Aeos') {
        Remove-Item -LiteralPath $keys
    }
}

function Get-Receipt {
    $retry = 'Restore %LOCALAPPDATA%\aeos\installation.json from a backup of this installation and retry.'
    $installed = $null
    try {
        if (Test-Path -LiteralPath $receipt) {
            $installed = Get-Content -LiteralPath $receipt -Raw | ConvertFrom-Json
        }
    } catch {
        throw "Cannot read installation.json. $retry"
    }
    # The first installer saved the id with those file properties, as an object holding value.
    $id = if ($installed.id -is [string]) { $installed.id } else { $installed.id.value }
    if ($id -isnot [string] -or !$id -or $id -ne $installId) {
        # A new install can fail before saving its first receipt.
        if ($Rollback) { return $null }
        throw "Missing or mismatched installation.json. $retry"
    }
    if ($installed.shell -isnot [bool] -or $installed.startup -isnot [bool] -or $installed.font -isnot [bool] -or
        !$installed.PSObject.Properties['package'] -or ($null -ne $installed.package -and $installed.package -isnot [string])) {
        throw "Invalid installation.json. $retry"
    }
    $installed
}

function Update-Shell {
    $installed = Get-Receipt
    if (!$installed.shell) { throw 'No Aeos shell to upgrade' }
    foreach ($key in 'package','font','shell','startup') { $state[$key] = $installed.$key }
    Save-Receipt
    Invoke-Agent revert shortcuts
    # Restoring the wallpaper on every desktop needs the running shell.
    if ($Clean) { $script:restoreWarnings = @(Restore-Choices) }
    Stop-Shell
    Remove-Keys
    Update-Waku
    # Config home holds only Aeos's own files. Settings live in %LOCALAPPDATA%\aeos.
    foreach ($item in 'modules\Aeos','shell.qml','theme.qml','defaults.json','version.txt','wallpapers') {
        $path = Join-Path $config $item
        if (Test-Path -LiteralPath $path) { Remove-Item -LiteralPath $path -Recurse }
    }
    Copy-Item -Path "$PSScriptRoot\shell\*" -Destination $config -Recurse -Force
    Update-Settings
    if ($Clean) { Invoke-Agent reload }
    if ($installed.startup) {
        & $client --config-home $config startup disable
        if ($LASTEXITCODE) { throw 'Could not replace the startup tasks' }
        Enable-Startup
        Start-ScheduledTask -TaskName 'waku'
    }
    if ($Clean -and $Changes) { Set-Changes (Split-Choices $Changes) }
}

function Remove-Shell {
    # Every revert runs even if another failed, and the error lists every failure. Aeos stays
    # installed until all succeed, so the uninstaller can retry.
    $failures = [Collections.Generic.List[string]]::new()
    $revert = {
        try { Invoke-Agent @args } catch { $failures.Add($_.Exception.Message) }
    }
    & $revert windows restore
    & $revert revert notification-popups
    & $revert revert automatic-sign-in

    try {
        $installed = Get-Receipt
    } catch {
        $failures.Add($_.Exception.Message)
        throw ($failures -join "`n")
    }
    if (!$installed) {
        if ($failures.Count) { throw ($failures -join "`n") }
        return
    }
    if (!$KeepSnap) {
        foreach ($change in 'snap-assist','snap-bar','snap-flyout') { & $revert revert $change }
    }
    if (!$KeepWallpaper) {
        foreach ($change in 'wallpaper','all-desktops-wallpaper') { & $revert revert $change }
        # A lock screen Windows won't restore doesn't stop uninstall. Settings > Lock screen fixes
        # it.
        & $aeosctl revert lock-screen --json | Out-Null
    }
    if (!$KeepAnimations) { & $revert revert animations }
    & $revert revert shortcuts
    $kept = Split-Choices $KeepGroups
    foreach ($group in $optionalGroups) {
        if ($group -notin $kept) { & $revert revert --group $group }
    }
    if ($failures.Count) { throw ($failures -join "`n") }
    if ($installed.startup) {
        foreach ($task in Get-ScheduledTask -TaskName 'waku','waku keys' -ErrorAction SilentlyContinue) {
            if ($task.Actions.Arguments -notlike "*$config*") { throw 'Another waku configuration owns startup' }
        }
        & $client --config-home $config startup disable
        if ($LASTEXITCODE) { throw 'Could not disable startup' }
    }
    if ($installed.shell -and (Test-Path -LiteralPath $config)) {
        Stop-Shell
        foreach ($log in Get-ChildItem -Path "$folder\waku.log*" -File -ErrorAction SilentlyContinue) { Remove-Item -LiteralPath $log.FullName }
        Remove-Keys
        foreach ($source in Get-ChildItem -LiteralPath "$PSScriptRoot\shell" -Recurse -File) {
            $path = Join-Path $config $source.FullName.Substring("$PSScriptRoot\shell\".Length)
            if ((Test-Path -LiteralPath $path) -and (Get-FileHash -LiteralPath $source.FullName).Hash -eq (Get-FileHash -LiteralPath $path).Hash) {
                Remove-Item -LiteralPath $path
            }
        }
        $dirs = @(Get-ChildItem -LiteralPath "$PSScriptRoot\shell" -Recurse -Directory | Sort-Object FullName -Descending)
        foreach ($dir in $dirs + @(Get-Item -LiteralPath "$PSScriptRoot\shell")) {
            $destination = $config + $dir.FullName.Substring("$PSScriptRoot\shell".Length)
            if ((Test-Path -LiteralPath $destination) -and !(Get-ChildItem -LiteralPath $destination -Force)) {
                [IO.Directory]::Delete($destination)
            }
        }
    }
    if ($installed.font -and (Test-Path -LiteralPath $fontFile) -and
        (Get-FileHash -LiteralPath $fontFile).Hash -eq (Get-FileHash -LiteralPath "$PSScriptRoot\IosevkaNerdFont-Regular.ttf").Hash) {
        if ((Get-ItemPropertyValue -Path $fontKey -Name $fontName -ErrorAction SilentlyContinue) -eq $fontFile) {
            Remove-ItemProperty -Path $fontKey -Name $fontName
        }
        Remove-Item -LiteralPath $fontFile
    }
    if ($installed.package -and $installed.package -eq (Get-AppxPackage JanDeDobbeleer.Waku).PackageFullName) {
        Remove-AppxPackage -Package $installed.package
    }
    if ($DeleteSettings) {
        foreach ($path in $settings, $keptChanges) {
            if (Test-Path -LiteralPath $path) { Remove-Item -LiteralPath $path }
        }
    } else {
        Save-KeptChanges
    }
    Remove-Item -LiteralPath $receipt
}

<#
.SYNOPSIS
Saves the applied changes in kept groups, since uninstall deletes the agent's record of them. Without
that record, frame and key changes stop and Theme Sync stops following the theme.
#>
function Save-KeptChanges {
    $kept = Split-Choices $KeepGroups
    if (!$kept) { return }
    $status = & $aeosctl status --json | ConvertFrom-Json
    if ($LASTEXITCODE -or !$status.ok) { throw 'Could not read the changes to keep. Check aeosctl status.' }
    # Focus delay needs its value, and uninstall always undoes the others.
    $names = @($status.changes | Where-Object {
        $_.recorded -and $_.applied -and $_.group -in $kept -and
        $_.change -notin 'focus-delay','notification-popups','automatic-sign-in'
    } | ForEach-Object { $_.change })
    if ($names) { [IO.File]::WriteAllText($keptChanges, (ConvertTo-Json -InputObject $names), $utf8) }
}

<#
.SYNOPSIS
Changes saved at uninstall that this agent still offers, when the user imports settings.
#>
function Get-KeptChanges {
    if (!$ImportSettings -or !(Test-Path -LiteralPath $keptChanges)) { return }
    $names = Get-Content -Raw -Encoding UTF8 -LiteralPath $keptChanges | ConvertFrom-Json
    $status = & $aeosctl status --json | ConvertFrom-Json
    if ($LASTEXITCODE) { throw 'Could not read the agent status' }
    $offered = @($status.changes | ForEach-Object { $_.change })
    @($names) | Where-Object { $_ -is [string] -and $_ -in $offered }
}

$restoreWarnings = @()
$exitCode = 0
try {
    New-Item -ItemType Directory -Path $folder -Force | Out-Null
    $state = @{id=$installId; package=$null; font=$false; shell=$false; startup=$false}
    switch ($Mode) {
        'Install' {
            Install-Shell
            $requested = @(Split-Choices $Changes) + @(Get-KeptChanges) | Select-Object -Unique
            if ($requested) { Set-Changes $requested }
            if (Test-Path -LiteralPath $keptChanges) { Remove-Item -LiteralPath $keptChanges }
            Start-ScheduledTask -TaskName 'waku'
        }
        'Upgrade' { Update-Shell }
        'Remove' { Remove-Shell }
    }
    if ($restoreWarnings) {
        Set-Content -LiteralPath "$folder\setup.log" -Value $restoreWarnings
        $exitCode = 2
    }
} catch {
    Set-Content -LiteralPath "$folder\setup.log" -Value ($restoreWarnings + $_.Exception.Message)
    $exitCode = 1
}
# The task runs through conhost, which drops the exit code, so setup.ps1 reads this file.
Set-Content -LiteralPath "$folder\setup-result.txt" -Value $exitCode
exit $exitCode
