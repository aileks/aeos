param(
    [Parameter(Mandatory)][ValidateSet('Prepare','Install','Upgrade','Remove','Recover','Finish')][string]$Mode,
    [ValidateSet('Win','Alt','CtrlAlt')][string]$Modifier = 'Win',
    [ValidatePattern('^[^"\\\x00-\x1f]{1,100}$')][string]$Font = 'Iosevka NF',
    [ValidatePattern('^[a-z-]{1,40}$')][string]$Theme = 'dustveil',
    [ValidatePattern('^[A-Za-z]{1,40}$')][string]$Layout = 'mainStack',
    [switch]$KeepSnap, [switch]$KeepAnimations, [switch]$KeepWallpaper, [switch]$DeleteSettings,
    [ValidatePattern('^([a-z-]+(,|$))*$')][string]$Changes = '',
    [switch]$Clean, [switch]$Rollback, [switch]$ImportSettings,
    [ValidatePattern('^([a-z-]+(,|$))*$')][string]$Restore = '',
    [ValidatePattern('^([a-z-]+(,|$))*$')][string]$KeepGroups = '',
    [ValidatePattern('^[0-9a-f]{32}$')][string]$ResultId
)

$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\receipt.ps1"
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
$desktopKey = 'HKCU:\Control Panel\Desktop'
$virtualDesktops = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops\Desktops'
$aliases = "$env:LOCALAPPDATA\Microsoft\WindowsApps"
$client = "$aliases\wakuc.exe"
$aeosctl = "$PSScriptRoot\aeosctl.exe"
$version = (Get-Content -LiteralPath "$PSScriptRoot\WAKU_VERSION" -Raw).Trim() + '.0'
$utf8 = [Text.UTF8Encoding]::new($false)
# Plain string: Get-Content adds file properties that ConvertTo-Json would save in the receipt.
$installId = [string](Get-Content -LiteralPath "$PSScriptRoot\owner.txt" -Tail 1)
# New and replaced copies of the installed shell. The id keeps them apart from folders Aeos didn't make.
$staged = "$config-$installId.new"
$previous = "$config-$installId.old"

function Save-Receipt {
    [IO.File]::WriteAllText("$receipt.tmp", ($state | ConvertTo-Json), $utf8)
    if (Test-Path -LiteralPath $receipt) {
        [IO.File]::Replace("$receipt.tmp", $receipt, [NullString]::Value)
    } else {
        [IO.File]::Move("$receipt.tmp", $receipt)
    }
}

$optionalGroups = 'remaps','pointer','window-behavior','panels','ai','ads','web-and-cloud','privacy','theme-sync','sign-in'

function Get-WindowsSettings {
    $listed = & $aeosctl config --json | ConvertFrom-Json
    if ($LASTEXITCODE) { throw 'Could not read the Windows settings' }
    $listed
}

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
    throw "Could not $($args -join ' '). Check aeosctl config."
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
    $status = Get-WindowsSettings
    foreach ($change in $Requested) {
        if ($ImportSettings -and $change -eq 'onedrive-uninstall') { continue }
        if ($change -eq 'onedrive-uninstall') { Uninstall-OneDrive; continue }
        if ($change -in 'wallpaper-sync','lock-screen-sync') { continue }
        if ($change -eq 'onedrive-startup' -and 'onedrive-uninstall' -in $Requested) { continue }
        $entry = $status.changes | Where-Object { $_.change -eq $change }
        if (!$entry) { throw "Unknown change $change" }
        if ($entry.unavailable -or ($ImportSettings -and $entry.confirm)) { continue }
        if ($entry.confirm) { Invoke-Agent apply $change --confirm-removal } else { Invoke-Agent apply $change }
    }
}

function Split-Choices([string]$List) {
    @($List -split ',' | Where-Object { $_ })
}

function Get-KeptGroups {
    if ($KeepGroups -eq 'all') { return $optionalGroups }
    $kept = Split-Choices $KeepGroups
    foreach ($group in $kept) {
        if ($group -notin $optionalGroups) { throw "Unknown group $group" }
    }
    $kept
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
            catch { "Could not restore $target. Check aeosctl config." }
        }
    }
}


# keys.unavailable is obsolete since the agent's keyboard hook took over the bindings.
function Update-Settings {
    $overrides = [pscustomobject]@{}
    $keep = if ($Mode -in 'Prepare','Install') { $ImportSettings } else { !$Clean }
    if ($keep) {
        if (!(Test-Path -LiteralPath $settings)) {
            if ($ImportSettings) { throw 'Cannot find the settings to import' }
            return
        }
        # ConvertFrom-Json rejects names that differ only in case.
        Add-Type -AssemblyName System.Web.Extensions
        $json = [Web.Script.Serialization.JavaScriptSerializer]::new()
        $json.MaxJsonLength = [int]::MaxValue
        $overrides = $json.DeserializeObject([IO.File]::ReadAllText($settings))
        if ($overrides -isnot [Collections.IDictionary]) { throw 'Invalid settings.json' }
        if (!$overrides.ContainsKey('keys')) { return }
        if ($overrides['keys'] -isnot [Collections.IDictionary]) { throw 'Invalid key settings' }
        if (!$overrides['keys'].Remove('unavailable')) { return }
        $text = $json.Serialize($overrides)
    } else {
        $chosen = Split-Choices $Changes
        $overrides | Add-Member keys ([pscustomobject]@{modifier = @{ Win='win'; Alt='alt'; CtrlAlt='ctrl + alt' }[$Modifier]})
        if ($Font -ne 'Iosevka NF' -or $Theme -ne 'dustveil' -or 'wallpaper-sync' -in $chosen -or 'lock-screen-sync' -in $chosen) {
            $overrides | Add-Member look ([pscustomobject]@{})
            if ($Font -ne 'Iosevka NF') { $overrides.look | Add-Member font $Font -Force }
            if ($Theme -ne 'dustveil') { $overrides.look | Add-Member theme $Theme -Force }
            if ('wallpaper-sync' -in $chosen) { $overrides.look | Add-Member wallpaperSync $true -Force }
            if ('lock-screen-sync' -in $chosen) { $overrides.look | Add-Member lockScreenSync $true -Force }
        }
        if ($Layout -ne 'mainStack') {
            $overrides | Add-Member tiling ([pscustomobject]@{layout = $Layout})
        }
        $text = $overrides | ConvertTo-Json -Depth 64
    }
    $temp = "$folder\settings-$installId.tmp"
    try {
        [IO.File]::WriteAllText($temp, $text, $utf8)
        Move-Item -LiteralPath $temp -Destination $settings -Force
    } finally {
        [IO.File]::Delete($temp)
    }
}

function Save-Preferences {
    $backup = "$folder\settings-$installId.bak"
    if (Test-Path -LiteralPath $settings) {
        [IO.File]::Copy($settings, "$backup.tmp")
        [IO.File]::Move("$backup.tmp", $backup)
    } else {
        [IO.File]::WriteAllText("$backup.absent", '')
    }
}

function Restore-Preferences {
    $backup = "$folder\settings-$installId.bak"
    if (Test-Path -LiteralPath $backup) {
        Move-Item -LiteralPath $backup -Destination $settings -Force
    } elseif (Test-Path -LiteralPath "$backup.absent") {
        if (Test-Path -LiteralPath $settings) { Remove-Item -LiteralPath $settings }
        Remove-Item -LiteralPath "$backup.absent"
    }
}

<#
.SYNOPSIS
Copies the package next to the installed shell, along with any files the user added to it. Shipped
files the user edited go to shell-backup.
#>
function New-Shell {
    if (Test-Path -LiteralPath $staged) { Remove-Item -LiteralPath $staged -Recurse -Force }
    Copy-Item -LiteralPath "$PSScriptRoot\shell" -Destination $staged -Recurse
    if (!(Test-Path -LiteralPath $config)) { return }
    $shipped = @{}
    # prepare.ps1 lists the files of the replaced package as "hash path".
    if (Test-Path -LiteralPath "$PSScriptRoot\shell-files.txt") {
        foreach ($line in [IO.File]::ReadAllLines("$PSScriptRoot\shell-files.txt")) {
            $hash, $name = $line -split ' ', 2
            $shipped[$name] = @($shipped[$name]) + $hash
        }
    }
    foreach ($file in Get-ChildItem -LiteralPath $config -Recurse -File -Force) {
        $name = $file.FullName.Substring("$config\".Length)
        $hash = (Get-FileHash -LiteralPath $file.FullName).Hash
        $replacement = "$staged\$name"
        if ($hash -in $shipped[$name]) { continue }
        $hasReplacement = Test-Path -LiteralPath $replacement
        if ($hasReplacement -and $hash -eq (Get-FileHash -LiteralPath $replacement).Hash) { continue }
        if ($hasReplacement -or $shipped[$name]) {
            $destination = $backup = "$folder\shell-backup\$name"
            # Keep the backups from earlier upgrades.
            for ($copy = 2; (Test-Path -LiteralPath $destination) -and (Get-FileHash -LiteralPath $destination).Hash -ne $hash; $copy++) {
                $destination = "$backup.$copy"
            }
        } else {
            $destination = $replacement
        }
        New-Item -ItemType Directory -Path (Split-Path $destination) -Force | Out-Null
        Copy-Item -LiteralPath $file.FullName -Destination $destination -Force
    }
}

<#
.SYNOPSIS
Puts the shell from New-Shell in place. Keeps the installed one if Windows refuses.
#>
function Switch-Shell {
    if (Test-Path -LiteralPath $config) {
        try { [IO.Directory]::Move($config, $previous) }
        catch { throw 'Could not replace the shell. Close programs that use files in %LOCALAPPDATA%\Programs\aeos and try again.' }
    }
    try {
        [IO.Directory]::Move($staged, $config)
    } catch {
        Restore-Shell
        throw
    }
    Remove-Item -LiteralPath $previous -Recurse -Force -ErrorAction SilentlyContinue
}

<#
.SYNOPSIS
Finishes or undoes a Switch-Shell that was interrupted.
#>
function Restore-Shell {
    # Versions through Beta 7 moved the shell to a folder anything could have made.
    $earlier = "$config.old"
    if (!(Test-Path -LiteralPath $previous) -and !(Test-Path -LiteralPath $config) -and
        (Test-Path -LiteralPath "$earlier\shell.qml") -and (Test-Path -LiteralPath "$earlier\modules\Aeos")) {
        [IO.Directory]::Move($earlier, $config)
        return
    }
    if (!(Test-Path -LiteralPath $previous)) { return }
    if (Test-Path -LiteralPath $config) {
        Remove-Item -LiteralPath $previous -Recurse -Force
    } else {
        [IO.Directory]::Move($previous, $config)
    }
}

function Get-CompatibleWaku {
    $package = Get-AppxPackage JanDeDobbeleer.Waku
    if ($package -and $package.Version -ne $version) { throw "Aeos needs waku $version. Existing package kept." }
    $package
}

function Prepare-Install {
    # Uninstall can leave the wallpaper in use and pictures the user added.
    if (Get-ChildItem -LiteralPath $config -Recurse -File -Force -ErrorAction SilentlyContinue |
        Where-Object { !$_.FullName.StartsWith("$config\wallpapers\", [StringComparison]::OrdinalIgnoreCase) }) {
        throw 'Config directory already exists'
    }
    if (Test-Path -LiteralPath $receipt) { throw 'An install receipt already exists' }
    if (Get-ScheduledTask -TaskName 'waku','waku keys' -ErrorAction SilentlyContinue) { throw 'Existing waku startup tasks found' }
    if (Get-Process waku,wakukeys -ErrorAction SilentlyContinue) { throw 'Close waku and wakukeys before installing' }
    Get-CompatibleWaku | Out-Null
    Save-Preferences
    Update-Settings
}

function Install-Shell {
    $package = Get-CompatibleWaku
    Save-Receipt
    if (!$package) { Install-Waku }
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
    New-Shell
    # Saved first, so rollback removes the shell even if the next step is interrupted.
    $state.shell = $true
    Save-Receipt
    Switch-Shell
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

function Install-Waku {
    Add-AppxPackage -Path "$PSScriptRoot\waku.msix" @args
    $state.package = (Get-AppxPackage JanDeDobbeleer.Waku).PackageFullName
    Save-Receipt
}

function Update-Waku {
    if ((Get-AppxPackage JanDeDobbeleer.Waku).Version -eq $version) { return }
    if (!$state.package) { throw "Aeos needs waku $version. Existing package kept." }
    Install-Waku -ForceUpdateFromAnyVersion -ForceApplicationShutdown
    if ((Get-AppxPackage JanDeDobbeleer.Waku).Version -ne $version) { throw 'Unexpected waku version' }
}

function Enable-Startup {
    # The agent handles shortcuts and tiling, so disable both in waku.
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

function Update-Shell {
    $installed = Get-Receipt
    if (!$installed.shell) { throw 'No Aeos shell to upgrade' }
    foreach ($key in 'package','font','shell','startup') { $state[$key] = $installed.$key }
    Save-Receipt
    Restore-Shell
    Remove-Keys
    New-Shell
    Invoke-Agent revert shortcuts
    # Restoring the wallpaper on every desktop needs the running shell.
    if ($Clean) { $script:restoreWarnings = @(Restore-Choices) }
    Stop-Shell
    Update-Waku
    Switch-Shell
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

<#
.SYNOPSIS
Pictures Windows shows on any virtual desktop. Fails if Windows doesn't say which.
#>
function Get-ShownWallpapers {
    $keys = @($desktopKey)
    if (Test-Path -LiteralPath $virtualDesktops) {
        $keys += @(Get-ChildItem -LiteralPath $virtualDesktops -ErrorAction Stop | ForEach-Object { $_.PSPath })
    }
    foreach ($key in $keys) {
        $path = (Get-Item -LiteralPath $key -ErrorAction Stop).GetValue('Wallpaper')
        if ($null -eq $path -or $path -eq '') { continue }
        if ($path -isnot [string]) { throw 'Unexpected wallpaper value' }
        [IO.Path]::GetFullPath($path)
    }
}

# waku v0.13.4 src/features/startup/startup_service.cpp quotes a path only if it needs to.
function Test-StartupOwner([string]$Arguments) {
    $Arguments -match '--config-home\s+(?:"([^"]+)"|(\S+))' -and "$($Matches[1])$($Matches[2])" -eq $config
}

function Remove-Shell {
    $kept = Get-KeptGroups
    # Try every revert and keep Aeos installed until all succeed so uninstall can retry.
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
    if ($Mode -eq 'Recover' -or !$installed) {
        if ($failures.Count) { throw ($failures -join "`n") }
        if ($Rollback -and $Mode -eq 'Remove') { Restore-Preferences }
        return
    }
    if (!$KeepSnap) {
        foreach ($change in 'snap-assist','snap-bar','snap-flyout') { & $revert revert $change }
    }
    if (!$KeepWallpaper) {
        foreach ($change in 'wallpaper','all-desktops-wallpaper') { & $revert revert $change }
        & $revert revert lock-screen
    }
    if (!$KeepAnimations) { & $revert revert animations }
    & $revert revert shortcuts
    foreach ($group in $optionalGroups) {
        if ($group -notin $kept) { & $revert revert --group $group }
    }
    if ($failures.Count) { throw ($failures -join "`n") }
    if ($installed.startup) {
        foreach ($task in Get-ScheduledTask -TaskName 'waku','waku keys' -ErrorAction SilentlyContinue) {
            if (!(Test-StartupOwner $task.Actions.Arguments)) { throw 'Another waku configuration owns startup' }
        }
        & $client --config-home $config startup disable
        if ($LASTEXITCODE) { throw 'Could not disable startup' }
    }
    foreach ($copy in $staged, $previous) {
        if (Test-Path -LiteralPath $copy) { Remove-Item -LiteralPath $copy -Recurse -Force }
    }
    if ($installed.shell -and (Test-Path -LiteralPath $config)) {
        Stop-Shell
        foreach ($log in Get-ChildItem -LiteralPath $folder -File | Where-Object Name -Match '^waku\.log(\.[1-3])?$') { Remove-Item -LiteralPath $log.FullName }
        Remove-Keys
        $shown = @()
        if ($KeepWallpaper -or $Rollback) {
            try { $shown = @(Get-ShownWallpapers) }
            catch { $shown = @(Get-ChildItem -LiteralPath "$config\wallpapers" -Recurse -File | ForEach-Object { $_.FullName }) }
        }
        foreach ($source in Get-ChildItem -LiteralPath "$PSScriptRoot\shell" -Recurse -File) {
            $path = Join-Path $config $source.FullName.Substring("$PSScriptRoot\shell\".Length)
            if ($path -notin $shown -and (Test-Path -LiteralPath $path) -and (Get-FileHash -LiteralPath $source.FullName).Hash -eq (Get-FileHash -LiteralPath $path).Hash) {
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
    if ($Rollback) {
        Restore-Preferences
    } elseif ($DeleteSettings) {
        foreach ($file in Get-ChildItem -LiteralPath $folder -File) {
            if ($file.FullName -in $settings, $keptChanges -or $file.Name -match '^settings-[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}\.(bak|bak\.tmp|bak\.absent|tmp)$') {
                Remove-Item -LiteralPath $file.FullName
            }
        }
    } else {
        Save-KeptChanges
    }
}

function Finish-Removal {
    # A retry can come here again after the receipt is gone.
    if ((Test-Path -LiteralPath $receipt) -and (Get-Receipt)) { Remove-Item -LiteralPath $receipt }
    [IO.File]::Delete("$receipt.tmp")
}

<#
.SYNOPSIS
Saves the applied changes in kept groups, since uninstall deletes the agent's record of them. Without
that record, frame and key changes stop and Theme Sync stops following the theme.
#>
function Save-KeptChanges {
    $kept = Get-KeptGroups
    if (!$kept) { return }
    $status = & $aeosctl config --json | ConvertFrom-Json
    if ($LASTEXITCODE -or !$status.ok) { throw 'Could not read the changes to keep. Check aeosctl config.' }
    # Focus delay needs its value, and uninstall always undoes the others.
    $names = @($status.changes | Where-Object {
        !$_.confirm -and $_.recorded -and $_.applied -and $_.group -in $kept -and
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
    $status = Get-WindowsSettings
    $offered = @($status.changes | Where-Object { !$_.confirm } | ForEach-Object { $_.change })
    @($names) | Where-Object { $_ -is [string] -and $_ -in $offered }
}

$restoreWarnings = @()
$exitCode = 0
try {
    New-Item -ItemType Directory -Path $folder -Force | Out-Null
    $state = @{id=$installId; package=$null; font=$false; shell=$false; startup=$false}
    switch ($Mode) {
        'Prepare' { Prepare-Install }
        'Install' {
            Install-Shell
            $requested = if ($ImportSettings) { Get-KeptChanges } else { Split-Choices $Changes }
            if ($requested) { Set-Changes ($requested | Select-Object -Unique) }
            Start-ScheduledTask -TaskName 'waku'
            foreach ($path in $keptChanges, "$folder\settings-$installId.bak", "$folder\settings-$installId.bak.absent") {
                Remove-Item -LiteralPath $path -ErrorAction SilentlyContinue
            }
        }
        'Upgrade' { Update-Shell }
        'Remove' { Remove-Shell }
        'Recover' { Remove-Shell }
        'Finish' { Finish-Removal }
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
Set-Content -LiteralPath "$folder\setup-result.txt" -Value "$ResultId $exitCode"
exit $exitCode
