param(
    [Parameter(Mandatory)][ValidateSet('Install','Remove')][string]$Mode,
    [ValidateSet('Win','Alt','CtrlAlt')][string]$Modifier = 'Win',
    [switch]$KeepSnap, [switch]$KeepAnimations, [switch]$KeepShortcuts, [switch]$DeleteSettings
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
$fontKey = 'HKCU:\Software\Microsoft\Windows NT\CurrentVersion\Fonts'
$fontName = 'Iosevka NF Regular (TrueType)'
$font = "$env:LOCALAPPDATA\Microsoft\Windows\Fonts\IosevkaNerdFont-Regular.ttf"
$aliases = "$env:LOCALAPPDATA\Microsoft\WindowsApps"
$client = "$aliases\wakuc.exe"
$version = (Get-Content -LiteralPath "$PSScriptRoot\WAKU_VERSION" -Raw).Trim() + '.0'
$utf8 = [Text.UTF8Encoding]::new($false)
$installId = Get-Content -LiteralPath "$PSScriptRoot\owner.txt" -Tail 1

function Save-Receipt {
    [IO.File]::WriteAllText($receipt, ($state | ConvertTo-Json), $utf8)
}

function Invoke-Agent([string]$Verb, [string]$Change) {
    & "$PSScriptRoot\aeosctl.exe" $Verb $Change --json | Out-Null
    if ($LASTEXITCODE) { throw "Could not $Verb $Change. Check aeosctl status." }
}

function Set-Modifier {
    param([string[]]$Unavailable)
    $value = @{ Win='win'; Alt='alt'; CtrlAlt='ctrl + alt' }[$Modifier]
    $overrides = [pscustomobject]@{}
    if (Test-Path -LiteralPath $settings) {
        $overrides = Get-Content -Raw -Encoding UTF8 -LiteralPath $settings | ConvertFrom-Json
        if ($overrides -isnot [pscustomobject]) { throw 'Invalid settings.json' }
    }
    if (!$overrides.PSObject.Properties['keys']) { $overrides | Add-Member keys ([pscustomobject]@{}) }
    if ($overrides.keys -isnot [pscustomobject]) { throw 'Invalid key settings' }
    $overrides.keys | Add-Member modifier $value -Force
    if ($Unavailable) {
        $skipped = @($overrides.keys.unavailable) + $Unavailable | Where-Object { $_ } | Select-Object -Unique
        $overrides.keys | Add-Member unavailable @($skipped) -Force
    }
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
    if ('Iosevka NF' -notin [Drawing.Text.InstalledFontCollection]::new().Families.Name -and !(Test-Path -LiteralPath $font)) {
        New-Item -ItemType Directory -Force -Path (Split-Path $font) | Out-Null
        Copy-Item -LiteralPath "$PSScriptRoot\IosevkaNerdFont-Regular.ttf" -Destination $font
        if (!(Test-Path $fontKey)) { New-Item -Path $fontKey | Out-Null }
        New-ItemProperty -Path $fontKey -Name $fontName -PropertyType String -Value $font | Out-Null
        $state.font = $true
        Save-Receipt
    }
    Copy-Item -LiteralPath "$PSScriptRoot\shell" -Destination $config -Recurse
    $state.shell = $true
    Save-Receipt
    Set-Modifier
    $trial = Start-Process -FilePath "$aliases\waku.exe" -ArgumentList "--config-home ""$config"" --keep-taskbar --no-tiling --no-keys --no-hotkeys --no-tray" -PassThru -WindowStyle Hidden
    try {
        for ($i = 0; $i -lt 30; $i++) {
            Start-Sleep -Milliseconds 500
            if ($trial.HasExited) { throw 'The shell exited unexpectedly' }
            if (Test-Path -LiteralPath "$config\keys.conf") { break }
        }
        $status = & $client --config-home $config status
        if ($LASTEXITCODE -or $status -notmatch 'error=none' -or !(Test-Path -LiteralPath "$config\keys.conf")) {
            throw 'Shell or key generation failed'
        }
        $probe = Get-Content -LiteralPath "$config\keys.conf" | & "$PSScriptRoot\aeosctl.exe" check-keys | ConvertFrom-Json
        if ($LASTEXITCODE -or !$probe.ok) { throw 'Could not check keyboard shortcuts' }
        if ($probe.unavailable) {
            Set-Modifier -Unavailable $probe.unavailable
            for ($i = 0; $i -lt 20; $i++) {
                Start-Sleep -Milliseconds 250
                $bindings = Get-Content -LiteralPath "$config\keys.conf"
                $conflicts = $bindings | Where-Object { ($_ -split ' : ')[0] -in $probe.unavailable }
                if (!$conflicts) { break }
            }
            if ($conflicts) { throw 'Could not exclude unavailable shortcuts' }
        }
    } finally {
        & $client --config-home $config quit | Out-Null
    }
    foreach ($change in 'snap-assist','snap-bar','snap-flyout','animations') { Invoke-Agent apply $change }
    if ($Modifier -eq 'Win') { Invoke-Agent apply shortcuts }
    & $client --config-home $config startup enable
    if ($LASTEXITCODE) { throw 'Could not enable startup' }
    $state.startup = $true
    Save-Receipt
}

function Remove-Shell {
    if (!$KeepSnap) {
        foreach ($change in 'snap-assist','snap-bar','snap-flyout') { Invoke-Agent revert $change }
    }
    if (!$KeepAnimations) { Invoke-Agent revert animations }
    if (!$KeepShortcuts) { Invoke-Agent revert shortcuts }
    if (!(Test-Path -LiteralPath $receipt)) { return }
    $installed = Get-Content -LiteralPath $receipt -Raw | ConvertFrom-Json
    if ($installed.id -ne $installId) { return }
    if ($installed.startup) {
        foreach ($task in Get-ScheduledTask -TaskName 'waku','waku keys' -ErrorAction SilentlyContinue) {
            if ($task.Actions.Arguments -notlike "*$config*") { throw 'Another waku configuration owns startup' }
        }
        & $client --config-home $config startup disable
        if ($LASTEXITCODE) { throw 'Could not disable startup' }
    }
    if ($installed.shell -and (Test-Path -LiteralPath $config)) {
        & $client --config-home $config quit | Out-Null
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
    if ($installed.font -and (Test-Path -LiteralPath $font) -and
        (Get-FileHash -LiteralPath $font).Hash -eq (Get-FileHash -LiteralPath "$PSScriptRoot\IosevkaNerdFont-Regular.ttf").Hash) {
        if ((Get-ItemPropertyValue -Path $fontKey -Name $fontName -ErrorAction SilentlyContinue) -eq $font) {
            Remove-ItemProperty -Path $fontKey -Name $fontName
        }
        Remove-Item -LiteralPath $font
    }
    if ($installed.package -and $installed.package -eq (Get-AppxPackage JanDeDobbeleer.Waku).PackageFullName) {
        Remove-AppxPackage -Package $installed.package
    }
    if ($DeleteSettings -and (Test-Path -LiteralPath $settings)) { Remove-Item -LiteralPath $settings }
    Remove-Item -LiteralPath $receipt
}

try {
    New-Item -ItemType Directory -Path $folder -Force | Out-Null
    $state = @{id=$installId; package=$null; font=$false; shell=$false; startup=$false}
    if ($Mode -eq 'Install') { Install-Shell } else { Remove-Shell }
} catch {
    Set-Content -LiteralPath "$folder\setup.log" -Value $_.Exception.Message
    exit 1
}
