param(
    [Parameter(Mandatory)][ValidateSet('Prepare','Install','Upgrade','FinishUpgrade','Choice','UndoUpgrade','Remove','Recover','Finish','Startup')][string]$Mode,
    [ValidateSet('Win','Alt','CtrlAlt')][string]$Modifier = 'Win',
    [ValidatePattern('^[^"\\\x00-\x1f]{1,100}$')][string]$Font = 'Iosevka NF',
    [ValidatePattern('^[a-z-]{1,40}$')][string]$Theme = 'dustveil',
    [ValidatePattern('^[A-Za-z]{1,40}$')][string]$Layout = 'mainStack',
    [switch]$KeepWallpaper, [switch]$DeleteSettings,
    # Update preferences to save, even when an upgrade keeps the other settings.
    [ValidateSet('','disabled','download','install')][string]$UpdateMode = '',
    [ValidateSet('','stable','beta','nightly')][string]$UpdateChannel = '',
    [ValidateSet('','daily','weekly','monthly')][string]$UpdateFrequency = '',
    [ValidatePattern('^([a-z-]+(,|$))*$')][string]$Changes = '',
    [switch]$Clean, [switch]$Rollback, [switch]$ImportSettings, [switch]$EnableSystemProtection,
    [ValidatePattern('^([a-z-]+(,|$))*$')][string]$Restore = '',
    [ValidatePattern('^([a-z-]+(,|$))*$')][string]$KeepGroups = '',
    [ValidatePattern('^[0-9a-f]{32}$')][string]$ResultId
)

$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\receipt.ps1"
$app = "$env:ProgramFiles\aeos"
$account = [Security.Principal.WindowsIdentity]::GetCurrent()
if ([Security.Principal.WindowsPrincipal]::new($account).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw 'The user setup must run without elevation'
}
$folder = "$env:LOCALAPPDATA\aeos"
$config = "$env:LOCALAPPDATA\Programs\aeos"
$settings = "$folder\settings.json"
$receipt = "$folder\installation.json"
# waku's log and the agent's. log.rs has the same path.
$logs = "$folder\logs"
# Settings runs Startup by itself, without setup to show the steps.
$steps = if ($Mode -ne 'Startup') { "$folder\setup-steps.txt" }
# Names of the Windows changes the user kept at uninstall. Importing settings applies them again.
$keptChanges = "$folder\kept-changes.json"
$fontKey = 'HKCU:\Software\Microsoft\Windows NT\CurrentVersion\Fonts'
$fontName = 'Iosevka NF Regular (TrueType)'
$fontFile = "$env:LOCALAPPDATA\Microsoft\Windows\Fonts\IosevkaNerdFont-Regular.ttf"
$desktopKey = 'HKCU:\Control Panel\Desktop'
$virtualDesktops = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops\Desktops'
$aliases = "$env:LOCALAPPDATA\Microsoft\WindowsApps"
$client = "$aliases\wakuc.exe"
$aeosctl = "$app\aeosctl.exe"
$version = (Get-Content -LiteralPath "$app\WAKU_VERSION" -Raw).Trim() + '.0'
$utf8 = [Text.UTF8Encoding]::new($false)
# Plain string: Get-Content adds file properties that ConvertTo-Json would save in the receipt.
$installId = [string](Get-Content -LiteralPath "$app\owner.txt" -Tail 1)
# New and replaced copies of the installed shell. The id keeps them apart from folders Aeos didn't make.
$staged = "$config-$installId.new"
$previous = "$config-$installId.old"
# The user's files and tasks from before an upgrade.
$userBackup = "$folder\upgrade-$installId"
$startupTasks = 'waku', 'waku keys'

<#
.SYNOPSIS
Writes a file to the disk now, because a hard reset can lose what Windows still holds in memory.
Save-ToDisk in upgrade.ps1 needs administrator rights.
#>
function Write-ToDisk([string]$Path, [byte[]]$Bytes) {
    $file = [IO.File]::Create($Path)
    try {
        $file.Write($Bytes, 0, $Bytes.Length)
        $file.Flush($true)
    } finally { $file.Dispose() }
}

function Save-Receipt {
    Write-ToDisk "$receipt.tmp" $utf8.GetBytes(($state | ConvertTo-Json))
    if (Test-Path -LiteralPath $receipt) {
        [IO.File]::Replace("$receipt.tmp", $receipt, [NullString]::Value)
    } else {
        [IO.File]::Move("$receipt.tmp", $receipt)
    }
}

<#
.SYNOPSIS
Reports a step to setup, which shows and logs it. Setup shows "name: result" with the change's label.
#>
function Write-Step([string]$Text) {
    if (!$steps) { return }
    try { [IO.File]::AppendAllText($steps, "$($Text -replace '\s+', ' ')`n", $utf8) } catch { }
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
        if ($args[0] -eq 'revert') {
            $restored = if ($args[1] -eq '--group') { $answer.done } elseif ($answer.ok -and !$answer.unchanged) { $args[1] }
            foreach ($change in $restored) { Write-Step "${change}: Restored" }
        }
        if (!$LASTEXITCODE -and $answer.ok) { return }
        if ($LASTEXITCODE -and !$answer.ok -and $args[0] -eq 'revert' -and $args[1] -eq '--group' -and
            (Test-PackageFailures $answer.failed)) { return }
    }
    $reason = if ($answer.error) { $answer.error } else { 'Check aeosctl config.' }
    throw "Could not $($args -join ' '). $reason"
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
Applies the changes the installer picked and returns a message for each one that failed. Skips missing
apps and features. The installer confirmed removals and leaves them out of silent installs.
#>
function Set-Changes([string[]]$Requested) {
    $status = Get-WindowsSettings
    if ($EnableSystemProtection) {
        try {
            Invoke-Agent enable-system-protection
            Write-Step 'Turned on System Protection'
        } catch {
            Write-Step $_.Exception.Message
            $_.Exception.Message
        }
    }
    foreach ($change in $Requested) {
        if ($ImportSettings -and $change -eq 'onedrive-uninstall') { continue }
        # A new installation has saved these with its other settings.
        $syncSetting = Get-SyncSetting $change
        if ($syncSetting -and $Mode -ne 'Choice') { continue }
        if ($change -eq 'onedrive-startup' -and 'onedrive-uninstall' -in $Requested) { continue }
        try {
            if ($syncSetting) {
                Enable-Sync $syncSetting
                Write-Step "${change}: Done"
                continue
            }
            if ($change -eq 'onedrive-uninstall') {
                Uninstall-OneDrive
                Write-Step "${change}: Done"
                continue
            }
            $entry = $status.changes | Where-Object { $_.change -eq $change }
            if (!$entry) { throw "Unknown change $change" }
            if ($entry.unavailable) {
                if ($entry.confirm -and $entry.unavailable -ne 'Not installed') { throw $entry.unavailable }
                Write-Step "${change}: Skipped. $($entry.unavailable)"
                continue
            }
            if ($ImportSettings -and $entry.confirm) {
                Write-Step "${change}: Skipped. Importing settings never removes apps"
                continue
            }
            # Any program can change the list of kept changes, and these need an administrator's approval.
            if ($ImportSettings -and $entry.allAccounts -and !$entry.applied) {
                Write-Step "${change}: Skipped. Importing settings never changes all accounts"
                continue
            }
            if ($entry.confirm) { Invoke-Agent apply $change --confirm-removal } else { Invoke-Agent apply $change }
            Write-Step "${change}: Done"
        } catch {
            Write-Step "${change}: Failed. $($_.Exception.Message)"
            $_.Exception.Message
        }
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
            try {
                Invoke-Agent revert $target
            } catch {
                Write-Step "${target}: Failed. $($_.Exception.Message)"
                "Could not restore $target. Check aeosctl config."
            }
        }
    }
}


# ConvertFrom-Json rejects names that differ only in case.
function New-JsonSerializer {
    Add-Type -AssemblyName System.Web.Extensions
    $json = [Web.Script.Serialization.JavaScriptSerializer]::new()
    $json.MaxJsonLength = [int]::MaxValue
    $json
}

function Read-Settings {
    $text = if (Test-Path -LiteralPath $settings) { [IO.File]::ReadAllText($settings) } else { '{}' }
    $overrides = (New-JsonSerializer).DeserializeObject($text)
    if ($overrides -isnot [Collections.IDictionary]) { throw 'Invalid settings.json' }
    $overrides
}

function Get-SyncSetting([string]$Change) {
    @{ 'wallpaper-sync' = 'wallpaperSync'; 'lock-screen-sync' = 'lockScreenSync' }[$Change]
}

# The running shell reads the change and sets the pictures.
function Enable-Sync([string]$Name) {
    $overrides = Read-Settings
    if ($overrides['look'] -isnot [Collections.IDictionary]) {
        $overrides['look'] = [Collections.Generic.Dictionary[string,object]]::new()
    }
    $overrides['look'][$Name] = $true
    Save-Settings (New-JsonSerializer).Serialize($overrides)
}

# keys.unavailable is obsolete since the agent's keyboard hook took over the bindings. Uninstall can put the
# original wallpaper back, so importing settings clears look.syncedTheme to sync the theme's wallpaper again.
function Update-Settings {
    $overrides = [pscustomobject]@{}
    $updates = [ordered]@{}
    if ($UpdateMode) { $updates.mode = $UpdateMode }
    if ($UpdateChannel) { $updates.channel = $UpdateChannel }
    if ($UpdateFrequency) { $updates.frequency = $UpdateFrequency }
    $keep = if ($Mode -in 'Prepare','Install') { $ImportSettings } else { !$Clean }
    if ($keep) {
        $hasFile = Test-Path -LiteralPath $settings
        if (!$hasFile -and $ImportSettings) { throw 'Cannot find the settings to import' }
        if (!$hasFile -and !$updates.Count) { return }
        $overrides = Read-Settings
        $removed = $false
        if ($overrides.ContainsKey('keys')) {
            if ($overrides['keys'] -isnot [Collections.IDictionary]) { throw 'Invalid key settings' }
            $removed = $overrides['keys'].Remove('unavailable')
        }
        if ($ImportSettings -and $overrides['look'] -is [Collections.IDictionary] -and $overrides['look'].Remove('syncedTheme')) {
            $removed = $true
        }
        if (!$removed -and !$updates.Count) { return }
        if ($updates.Count -and $overrides['updates'] -isnot [Collections.IDictionary]) {
            $overrides['updates'] = [Collections.Generic.Dictionary[string,object]]::new()
        }
        foreach ($name in $updates.Keys) { $overrides['updates'][$name] = $updates[$name] }
        $text = (New-JsonSerializer).Serialize($overrides)
    } else {
        # A rollback can't put the earlier pictures back, so an upgrade enables sync once it's complete.
        $chosen = if ($Mode -ne 'Upgrade') { Split-Choices $Changes }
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
        if ($updates.Count) { $overrides | Add-Member updates ([pscustomobject]$updates) }
        $text = $overrides | ConvertTo-Json -Depth 64
    }
    Save-Settings $text
}

# If this fails, the earlier settings stay. Move-Item -Force deletes them first.
function Save-Settings([string]$Text) {
    $temp = "$folder\settings-$installId.tmp"
    try {
        [IO.File]::WriteAllText($temp, $Text, $utf8)
        if ([IO.File]::Exists($settings)) {
            [IO.File]::Replace($temp, $settings, [NullString]::Value)
        } else {
            [IO.File]::Move($temp, $settings)
        }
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
    Copy-Item -LiteralPath "$app\shell" -Destination $staged -Recurse
    if (!(Test-Path -LiteralPath $config)) { return }
    $shipped = @{}
    # prepare.ps1 lists the files of the replaced package as "hash path".
    if (Test-Path -LiteralPath "$app\shell-files.txt") {
        foreach ($line in [IO.File]::ReadAllLines("$app\shell-files.txt")) {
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
Puts the shell from New-Shell in place and keeps the earlier one beside it. Moves it back if Windows refuses.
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
}

<#
.SYNOPSIS
Cleans up after an earlier installation. Undo-Upgrade in setup.ps1 has already undone an unfinished upgrade.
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
    Write-Step 'Checking for an earlier installation'
    # Uninstall can leave the wallpaper in use and pictures the user added.
    if (Get-ChildItem -LiteralPath $config -Recurse -File -Force -ErrorAction SilentlyContinue |
        Where-Object { !$_.FullName.StartsWith("$config\wallpapers\", [StringComparison]::OrdinalIgnoreCase) }) {
        throw 'Config directory already exists'
    }
    if (Test-Path -LiteralPath $receipt) { throw 'An install receipt already exists' }
    if (Get-ScheduledTask -TaskName 'waku','waku keys' -ErrorAction SilentlyContinue) { throw 'Existing waku startup tasks found' }
    if (Get-Process waku,wakukeys -ErrorAction SilentlyContinue) { throw 'Close waku and wakukeys before installing' }
    Get-CompatibleWaku | Out-Null
    Write-Step 'Saving your settings'
    Save-Preferences
    Update-Settings
}

function Test-FontInstalled {
    Add-Type -AssemblyName System.Drawing
    'Iosevka NF' -in [Drawing.Text.InstalledFontCollection]::new().Families.Name
}

function Install-Shell {
    $package = Get-CompatibleWaku
    # Each change is saved first, so rollback and uninstall undo it even if setup is interrupted.
    # Windows picks the rest of waku's package name.
    if (!$package) { $state.package = "JanDeDobbeleer.Waku_${version}_" }
    Save-Receipt
    if (!$package) { Install-Waku }
    if ((Get-AppxPackage JanDeDobbeleer.Waku).Version -ne $version) { throw 'Unexpected waku version' }
    if (!(Test-FontInstalled) -and !(Test-Path -LiteralPath $fontFile)) {
        Write-Step 'Installing the Iosevka NF font'
        $state.font = $true
        Save-Receipt
        New-Item -ItemType Directory -Force -Path (Split-Path $fontFile) | Out-Null
        # Uninstall only removes a font that matches the shipped one, so never leave part of it there.
        Write-ToDisk "$fontFile.tmp" ([IO.File]::ReadAllBytes("$app\IosevkaNerdFont-Regular.ttf"))
        [IO.File]::Move("$fontFile.tmp", $fontFile)
        if (!(Test-Path $fontKey)) { New-Item -Path $fontKey | Out-Null }
        New-ItemProperty -Path $fontKey -Name $fontName -PropertyType String -Value $fontFile | Out-Null
    }
    Write-Step 'Copying the shell'
    New-Shell
    $state.shell = $true
    Save-Receipt
    Switch-Shell
    Write-Step 'Checking that the shell starts'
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
    Write-Step 'Adding Aeos to startup'
    $state.startup = $true
    Save-Receipt
    Enable-Startup
}

function Install-Waku {
    Write-Step "Installing waku $version"
    Add-AppxPackage -Path "$app\waku.msix" @args
    $state.package = (Get-AppxPackage JanDeDobbeleer.Waku).PackageFullName
    Save-Receipt
}

function Update-Waku {
    if ((Get-AppxPackage JanDeDobbeleer.Waku).Version -eq $version) { return }
    if (!$state.package) { throw "Aeos needs waku $version. Existing package kept." }
    Install-Waku -ForceUpdateFromAnyVersion -ForceApplicationShutdown
    if ((Get-AppxPackage JanDeDobbeleer.Waku).Version -ne $version) { throw 'Unexpected waku version' }
}

<#
.SYNOPSIS
Whether the shell keeps a log. Settings nobody can read count as disabled, as they do in the agent.
#>
function Test-Logging {
    if (!(Test-Path -LiteralPath $settings)) { return $true }
    try { $saved = (New-JsonSerializer).DeserializeObject([IO.File]::ReadAllText($settings)) } catch { return $false }
    !($saved -is [Collections.IDictionary] -and $saved['logs'] -is [Collections.IDictionary] -and $saved['logs']['level'] -eq 'disabled')
}

function Enable-Startup {
    # The agent handles shortcuts and tiling, so disable both in waku.
    $options = '--no-keys', '--no-tiling'
    if (Test-Logging) { $options += '--log-file', "$logs\waku.log" }
    & $client --config-home $config startup enable -- @options
    if ($LASTEXITCODE) { throw 'Could not enable startup' }
    # Only the supervisor starts the shell at sign-in, so nothing can start it after a return to Windows.
    $task = Get-ScheduledTask -TaskName 'waku'
    foreach ($trigger in $task.Triggers) { $trigger.Enabled = $false }
    Set-ScheduledTask -InputObject $task | Out-Null
}

<#
.SYNOPSIS
Runs aeos-shell.exe and returns whether it succeeded. Doesn't use Start-Process -Wait, which would also wait for
an Explorer it started.
#>
function Invoke-Supervisor([ValidateSet('start', 'recover')][string]$Command) {
    try { $process = Start-Process -FilePath "$app\aeos-shell.exe" -ArgumentList $Command -PassThru }
    catch { throw "Could not run aeos-shell.exe. $($_.Exception.Message)" }
    try {
        # .NET can only read the exit code later if something asked for the handle first.
        $process.Handle | Out-Null
        if ($process.WaitForExit(120000)) { return $process.ExitCode -eq 0 }
        # This one only passes on the request. The supervisor and Explorer keep running.
        try { $process.Kill() } catch { }
        $false
    } finally { $process.Dispose() }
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

function Stop-Keys {
    $daemon = "$aliases\wakukeys.exe"
    if (Test-Path -LiteralPath $daemon) {
        $status = & $daemon status | Out-String
        if ($status.Trim().EndsWith("config=$config\keys.conf", [StringComparison]::OrdinalIgnoreCase)) {
            & $daemon stop | Out-Null
        }
    }
}

function Remove-Keys {
    $keys = "$config\keys.conf"
    if ((Test-Path -LiteralPath $keys) -and (Get-Content -LiteralPath $keys -First 1) -eq '# Generated by Aeos') {
        Remove-Item -LiteralPath $keys
    }
}

function Update-Shell {
    $installed = Get-Receipt
    if (!$installed.shell) { throw 'No Aeos shell to upgrade' }
    foreach ($key in 'package','font','shell','startup') { $state[$key] = $installed.$key }
    Write-Step 'Copying the new shell'
    Restore-UserState
    Restore-Shell
    New-Shell
    Write-Step 'Backing up your settings and replacing the shell'
    Stop-Shell
    Stop-Keys
    # The shell can save a setting until it stops.
    Save-UserState
    Save-Receipt
    Update-Waku
    Switch-Shell
    Remove-Keys
    Update-Settings
    if ($Clean) { Invoke-Agent reload }
    if ($installed.startup) {
        & $client --config-home $config startup disable
        if ($LASTEXITCODE) { throw 'Could not replace the startup tasks' }
        Enable-Startup
    }
    Write-Step 'Checking that Aeos starts'
    # Also turns shortcuts and workspaces back on if Aeos was off.
    if ($installed.startup -and !(Invoke-Supervisor start)) {
        $problem = Get-StartProblem
        throw $(if ($problem) { $problem } else { 'Aeos did not start. See %LOCALAPPDATA%\aeos\logs\shell.log.' })
    }
    Wait-Healthy
}

<#
.SYNOPSIS
Copies what an upgrade changes in the user's profile. Restore-UserState ignores a copy without its ready file.
#>
function Save-UserState {
    if (Test-Path -LiteralPath $userBackup) { Remove-Item -LiteralPath $userBackup -Recurse -Force }
    New-Item -ItemType Directory -Path $userBackup | Out-Null
    foreach ($file in $settings, $receipt) {
        if (Test-Path -LiteralPath $file) { Write-ToDisk "$userBackup\$(Split-Path $file -Leaf)" ([IO.File]::ReadAllBytes($file)) }
    }
    foreach ($name in $startupTasks) {
        if (Get-ScheduledTask -TaskName $name -ErrorAction SilentlyContinue) {
            Write-ToDisk "$userBackup\$name.xml" $utf8.GetBytes((Export-ScheduledTask -TaskName $name))
        }
    }
    Write-ToDisk "$userBackup\ready" @()
}

<#
.SYNOPSIS
Stops the shell, even one that no longer answers.
#>
function Stop-AnyShell {
    try { Stop-Shell; return } catch { }
    foreach ($process in Get-CimInstance Win32_Process -Filter "Name = 'waku.exe'") {
        if (Test-StartupOwner $process.CommandLine) { Stop-Process -Id $process.ProcessId -Force }
    }
}

<#
.SYNOPSIS
Undoes Update-Shell from any point. setup.ps1 has already restored the earlier package, so $app holds that
version's waku. The backup goes last, so an interrupted undo can run again.
#>
function Restore-UserState {
    if (!(Test-Path -LiteralPath "$userBackup\ready")) {
        foreach ($copy in $staged, $userBackup) {
            if (Test-Path -LiteralPath $copy) { Remove-Item -LiteralPath $copy -Recurse -Force }
        }
        return
    }
    Stop-AnyShell
    if (Test-Path -LiteralPath $previous) {
        # Windows can keep a file open briefly after the shell exits.
        for ($attempt = 1; ; $attempt++) {
            try {
                if (Test-Path -LiteralPath $config) { Remove-Item -LiteralPath $config -Recurse -Force }
                [IO.Directory]::Move($previous, $config)
                break
            } catch {
                if ($attempt -eq 20) { throw }
                Start-Sleep -Milliseconds 500
            }
        }
    }
    if (Test-Path -LiteralPath $staged) { Remove-Item -LiteralPath $staged -Recurse -Force }
    foreach ($file in $settings, $receipt) {
        $saved = "$userBackup\$(Split-Path $file -Leaf)"
        if (Test-Path -LiteralPath $saved) {
            Write-ToDisk "$file.undo" ([IO.File]::ReadAllBytes($saved))
            Move-Item -LiteralPath "$file.undo" -Destination $file -Force
        } elseif (Test-Path -LiteralPath $file) {
            Remove-Item -LiteralPath $file
        }
    }
    if ((Get-AppxPackage JanDeDobbeleer.Waku).Version -ne $version) {
        if (!(Get-Receipt).package) { throw "Aeos needs waku $version" }
        Add-AppxPackage -Path "$app\waku.msix" -ForceUpdateFromAnyVersion -ForceApplicationShutdown
    }
    foreach ($name in $startupTasks) {
        if (Test-Path -LiteralPath "$userBackup\$name.xml") {
            Register-ScheduledTask -TaskName $name -Xml ([IO.File]::ReadAllText("$userBackup\$name.xml")) -Force | Out-Null
        } else {
            $task = Get-ScheduledTask -TaskName $name -ErrorAction SilentlyContinue
            if ($task -and (Test-StartupOwner $task.Actions.Arguments)) { Unregister-ScheduledTask -TaskName $name -Confirm:$false }
        }
    }
    Remove-Item -LiteralPath "$userBackup\ready"
    Remove-Item -LiteralPath $userBackup -Recurse -Force
}

<#
.SYNOPSIS
Returns why this version isn't running correctly, or nothing if it is.
#>
function Get-StartProblem {
    $status = $null
    try { $status = & $aeosctl status --json | ConvertFrom-Json } catch { }
    # Versions through Beta 6 list the Windows settings in status.
    if (!$status.agent.running -and !$status.changes) { return 'The agent did not start.' }
    $build = "$app\build.json"
    if ((Test-Path -LiteralPath $build) -and $status.agent -and $status.agent.PSObject.Properties['build']) {
        $commit = (Get-Content -LiteralPath $build -Raw | ConvertFrom-Json).commit
        if ($status.agent.build -ne $commit) { return 'The previous agent is still running.' }
    }
    if (!(Get-Receipt).startup) { return }
    $shell = & $client --config-home $config status | Out-String
    if ($LASTEXITCODE) { return 'The shell did not start.' }
    if ($shell -notmatch 'error=none') { return "The shell reported an error: $(($shell -split 'error=', 2)[-1].Trim())" }
    $shipped = "$app\shell\version.txt"
    if ((Test-Path -LiteralPath $shipped) -and
        (Get-FileHash -LiteralPath $shipped).Hash -ne (Get-FileHash -LiteralPath "$config\version.txt").Hash) { return 'The previous shell is still installed.' }
}

<#
.SYNOPSIS
Waits for the agent and shell, then checks that they stay up. Gives up after 15 seconds, or
once the shell repeats an error, because waku doesn't load the shell again by itself.
#>
function Wait-Healthy {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $problem = $null
    for ($attempt = 1; $attempt -le 15 -and $clock.Elapsed.TotalSeconds -lt 15; $attempt++) {
        $last = $problem
        $problem = Get-StartProblem
        if ($problem -like 'The shell reported an error*' -and $problem -eq $last) { break }
        if (!$problem) {
            Start-Sleep -Milliseconds 3000
            $problem = Get-StartProblem
            if (!$problem) { return }
        }
        Start-Sleep -Milliseconds 1000
    }
    throw $problem
}

<#
.SYNOPSIS
Moves the logs of versions through 1.0.0-rc, which kept them beside the settings.
#>
function Move-EarlierLogs {
    for ($number = 3; $number -ge 0; $number--) {
        $earlier = if ($number) { "$folder\waku.log.$number" } else { "$folder\waku.log" }
        if (!(Test-Path -LiteralPath $earlier)) { continue }
        $moved = "$logs\waku.log.$($number + 1)"
        # waku keeps three old copies.
        if ($number -eq 3 -or (Test-Path -LiteralPath $moved)) {
            Remove-Item -LiteralPath $earlier
        } else {
            New-Item -ItemType Directory -Path $logs -Force | Out-Null
            Move-Item -LiteralPath $earlier -Destination $moved
        }
    }
}

<#
.SYNOPSIS
Removes the earlier shell after the startup check. Setup runs each Windows choice separately.
#>
function Complete-Shell {
    foreach ($copy in $previous, $userBackup) {
        if (Test-Path -LiteralPath $copy) { Remove-Item -LiteralPath $copy -Recurse -Force }
    }
    # A log that can't move must not leave the upgrade unfinished.
    try { Move-EarlierLogs } catch { }
    try { Invoke-Agent revert shortcuts } catch { $_.Exception.Message }
}

function Invoke-Choice {
    if ($Restore) { Restore-Choices; return }
    try { Set-Changes (Split-Choices $Changes) } catch { $_.Exception.Message }
}

function Undo-Shell {
    Write-Step 'Restoring your settings and shell'
    # A shell that wouldn't quit stops the upgrade before there's a backup.
    Stop-AnyShell
    Restore-UserState
    if ((Get-Receipt).startup) {
        if (Test-Path -LiteralPath "$app\aeos-shell.exe") {
            # The check below says what's wrong. An error here would leave the rollback unfinished.
            try { Invoke-Supervisor start | Out-Null } catch { }
        } else {
            # Versions through 1.0.0 have no supervisor.
            foreach ($name in $startupTasks) {
                if (Get-ScheduledTask -TaskName $name -ErrorAction SilentlyContinue) { Start-ScheduledTask -TaskName $name }
            }
        }
    }
    try { Wait-Healthy } catch { $_.Exception.Message }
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

<#
.SYNOPSIS
Whether a return to Windows still has steps left, or Aeos has the desktop. A record nobody can read counts.
#>
function Test-UnfinishedRecovery {
    foreach ($name in 'recovery.json', 'desktop.json') {
        $record = "$folder\$name"
        if (!(Test-Path -LiteralPath $record)) { continue }
        try {
            $text = [IO.File]::ReadAllText($record)
            if ($text.Trim() -eq 'null') { continue }
            $saved = $text | ConvertFrom-Json
            # An empty file or one without the expected values isn't an error in ConvertFrom-Json.
            if ($name -eq 'desktop.json') {
                if ($saved.owner -ne 'explorer' -or $saved.pending) { return $true }
            } elseif ($saved.remaining -isnot [array] -or $saved.remaining.Count -gt 0) { return $true }
        } catch { return $true }
    }
    $false
}

function Remove-Shell {
    Write-Step 'Undoing changes to Windows'
    $kept = Get-KeptGroups
    # Try every revert and keep Aeos installed until all succeed so uninstall can retry.
    $failures = [Collections.Generic.List[string]]::new()
    # The record has the taskbar's earlier setting, and uninstall deletes it.
    try {
        if ((Test-UnfinishedRecovery) -and !(Invoke-Supervisor recover)) {
            throw 'Some of Windows did not come back. See %LOCALAPPDATA%\aeos\logs\shell.log.'
        }
    } catch { $failures.Add($_.Exception.Message) }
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
    if (!$KeepWallpaper) {
        foreach ($change in 'wallpaper','all-desktops-wallpaper') { & $revert revert $change }
        & $revert revert lock-screen
    }
    & $revert revert shortcuts
    # Only earlier versions offered this change, so the Sign-in group no longer includes it.
    if ('sign-in' -notin $kept) { & $revert revert sign-in-background }
    foreach ($group in $optionalGroups) {
        if ($group -notin $kept) { & $revert revert --group $group }
    }
    if ($failures.Count) { throw ($failures -join "`n") }
    if ($installed.startup) {
        $tasks = @(Get-ScheduledTask -TaskPath '\' -ErrorAction Stop | Where-Object { $_.TaskName -in 'waku','waku keys' })
        foreach ($task in $tasks) {
            if (!(Test-StartupOwner $task.Actions.Arguments)) { throw 'Another waku configuration owns startup' }
        }
        if ($tasks) {
            & $client --config-home $config startup disable
            if ($LASTEXITCODE) { throw 'Could not disable startup' }
        }
    }
    if (!$Rollback -and !$DeleteSettings) { Save-KeptChanges }
    $package = Get-AppxPackage JanDeDobbeleer.Waku
    Write-Step 'Removing the shell'
    # An update check can be using its folder.
    Stop-Process -Name aeos-update -Force -ErrorAction SilentlyContinue
    Wait-Process -Name aeos-update -Timeout 5 -ErrorAction SilentlyContinue
    foreach ($copy in $staged, $previous, $userBackup, "$folder\update") {
        if (Test-Path -LiteralPath $copy) { Remove-Item -LiteralPath $copy -Recurse -Force }
    }
    if ($installed.shell -and (Test-Path -LiteralPath $config)) {
        if ($package) { Stop-Shell }
        foreach ($log in Get-ChildItem -LiteralPath $folder -File | Where-Object Name -Match '^waku\.log(\.[1-3])?$') { Remove-Item -LiteralPath $log.FullName }
        Stop-Keys
        Remove-Keys
        $shown = @()
        if ($KeepWallpaper -or $Rollback) {
            try { $shown = @(Get-ShownWallpapers) }
            catch { $shown = @(Get-ChildItem -LiteralPath "$config\wallpapers" -Recurse -File | ForEach-Object { $_.FullName }) }
        }
        foreach ($source in Get-ChildItem -LiteralPath "$app\shell" -Recurse -File) {
            $path = Join-Path $config $source.FullName.Substring("$app\shell\".Length)
            if ($path -notin $shown -and (Test-Path -LiteralPath $path) -and (Get-FileHash -LiteralPath $source.FullName).Hash -eq (Get-FileHash -LiteralPath $path).Hash) {
                Remove-Item -LiteralPath $path
            }
        }
        $dirs = @(Get-ChildItem -LiteralPath "$app\shell" -Recurse -Directory | Sort-Object FullName -Descending)
        foreach ($dir in $dirs + @(Get-Item -LiteralPath "$app\shell")) {
            $destination = $config + $dir.FullName.Substring("$app\shell".Length)
            if ((Test-Path -LiteralPath $destination) -and !(Get-ChildItem -LiteralPath $destination -Force)) {
                [IO.Directory]::Delete($destination)
            }
        }
    }
    if ($installed.font -and (Test-Path -LiteralPath "$fontFile.tmp")) { Remove-Item -LiteralPath "$fontFile.tmp" }
    if ($installed.font -and (Test-Path -LiteralPath $fontFile) -and
        (Get-FileHash -LiteralPath $fontFile).Hash -eq (Get-FileHash -LiteralPath "$app\IosevkaNerdFont-Regular.ttf").Hash) {
        if ((Get-ItemProperty -Path $fontKey -Name $fontName -ErrorAction SilentlyContinue).$fontName -eq $fontFile) {
            Remove-ItemProperty -Path $fontKey -Name $fontName
        }
        Remove-Item -LiteralPath $fontFile
    }
    if ($Rollback) {
        Restore-Preferences
    } elseif ($DeleteSettings) {
        foreach ($file in Get-ChildItem -LiteralPath $folder -File) {
            if ($file.FullName -in $settings, $keptChanges -or $file.Name -match '^settings-[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}\.(bak|bak\.tmp|bak\.absent|tmp)$') {
                Remove-Item -LiteralPath $file.FullName
            }
        }
    }
    # An interrupted installation saves only the start of the name.
    if ($installed.package -and "$($package.PackageFullName)" -like "$($installed.package)*") {
        Write-Step 'Removing waku'
        Remove-AppxPackage -Package $package.PackageFullName
    }
}

function Finish-Removal {
    # A retry can come here again after the receipt is gone.
    if ((Test-Path -LiteralPath $receipt) -and (Get-Receipt)) { Remove-Item -LiteralPath $receipt }
    foreach ($file in 'desktop.json', 'recovery.json', 'recovery-look.json', 'supervisor.json') { [IO.File]::Delete("$folder\$file") }
    [IO.File]::Delete("$receipt.tmp")
    # Setup has stopped the agent by now. After a failed installation, the logs help find the reason.
    if (!$Rollback -and (Test-Path -LiteralPath $logs)) { Remove-Item -LiteralPath $logs -Recurse -Force }
}

<#
.SYNOPSIS
Saves the applied changes in kept groups, since uninstall deletes the agent's record of them. Without
that record, frame and key changes stop and Theme Sync stops following the theme.
#>
function Save-KeptChanges {
    # An interrupted uninstall can have saved another choice.
    [IO.File]::Delete($keptChanges)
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

$warnings = @()
$exitCode = 0
try {
    New-Item -ItemType Directory -Path $folder -Force | Out-Null
    $state = @{id=$installId; package=$null; font=$false; shell=$false; startup=$false}
    switch ($Mode) {
        'Prepare' { Prepare-Install }
        'Install' {
            Install-Shell
            $requested = if ($ImportSettings) { Get-KeptChanges } else { Split-Choices $Changes }
            if ($requested) { $warnings = @(Set-Changes ($requested | Select-Object -Unique)) }
            Write-Step 'Starting Aeos'
            Start-ScheduledTask -TaskName 'waku'
        }
        'Upgrade' { Update-Shell }
        'FinishUpgrade' { $warnings = @(Complete-Shell) }
        'Choice' { $warnings = @(Invoke-Choice) }
        'UndoUpgrade' { $warnings = @(Undo-Shell) }
        'Remove' { Remove-Shell }
        'Recover' { Remove-Shell }
        'Finish' { Finish-Removal }
        'Startup' { if ((Get-Receipt).startup) { Enable-Startup } }
    }
    if ($warnings) {
        Set-Content -LiteralPath "$folder\setup.log" -Value $warnings
        $exitCode = 2
    }
} catch {
    Write-Step "Failed: $($_.Exception.Message)"
    Set-Content -LiteralPath "$folder\setup.log" -Value $_.Exception.Message
    $exitCode = 1
}
# The task runs through conhost, which drops the exit code, so setup.ps1 reads this file.
if ($ResultId) { Set-Content -LiteralPath "$folder\setup-result.txt" -Value "$ResultId $exitCode" }
exit $exitCode
