param(
    [ValidateSet('x64', 'arm64')][string]$Architecture = 'x64',
    [string]$Compiler = "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe",
    [ValidateSet('dev', 'nightly', 'release')][string]$Type = 'dev'
)

$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\release.ps1"
$root = Split-Path $PSScriptRoot
$version = (Get-Content -LiteralPath "$PSScriptRoot\WAKU_VERSION" -Raw).Trim()

$identity = Get-BuildIdentity $root $Type $Architecture
$installedVersion = $display = $identity.display
switch ($Type) {
    'dev' {
        $installedVersion = $display = 'Development'
        $fileVersion = '0.0.0.0'
    }
    'nightly' {
        $fileVersion = "$([regex]::Match($display, '[\d.]+').Value -replace '\.0', '.').$($identity.order)"
    }
    'release' {
        Get-ReleaseNotes $root $identity.version | Out-Null
        $installedVersion = $identity.version
        $fileVersion = "$($identity.version -replace '-.*').0"
    }
}
$output = Get-PackageName $identity
$target = if ($Architecture -eq 'x64') { 'x86_64' } else { 'aarch64' }
$target += '-pc-windows-msvc'
$build = Join-Path $PSScriptRoot "build\$Architecture"
New-Item -Path $build -ItemType Directory -Force | Out-Null
Set-Content -LiteralPath "$build\version.txt" -Value $identity.display -NoNewline -Encoding ASCII

function Get-VerifiedFile([string]$Url, [string]$Name, [string]$Hash, [string]$Folder = $build) {
    $path = Join-Path $Folder $Name
    if (!(Test-Path -LiteralPath $path) -or (Get-FileHash -LiteralPath $path).Hash -ne $Hash) {
        New-Item -Path (Split-Path $path) -ItemType Directory -Force | Out-Null
        Invoke-WebRequest -Uri $Url -OutFile "$path.partial" -UseBasicParsing
        if ((Get-FileHash -LiteralPath "$path.partial").Hash -ne $Hash) { throw "Invalid checksum for $Name" }
        Move-Item -LiteralPath "$path.partial" -Destination $path -Force
    }
}

function Get-FolderHash([string[]]$Folders) {
    $lines = foreach ($folder in $Folders) {
        foreach ($file in Get-ChildItem -LiteralPath $folder -Recurse -File) {
            "$($file.FullName.Substring($folder.Length + 1).Replace('\', '/')) $((Get-FileHash -LiteralPath $file.FullName).Hash)"
        }
    }
    [Array]::Sort($lines, [StringComparer]::Ordinal)
    $stream = [IO.MemoryStream]::new([Text.Encoding]::UTF8.GetBytes($lines -join "`n"))
    (Get-FileHash -InputStream $stream).Hash
}

# aeos.iss packages every file in the wallpapers folder.
function Remove-UnlistedFiles([string]$Folder, [string[]]$Listed) {
    foreach ($file in Get-ChildItem -LiteralPath $Folder -Recurse -File) {
        if ($file.FullName.Substring($Folder.Length + 1) -notin $Listed) { Remove-Item -LiteralPath $file.FullName }
    }
}

$wakuRelease = "https://github.com/JanDeDobbeleer/waku/releases/download/v$version"
$sums = (Invoke-WebRequest -Uri "$wakuRelease/checksums.txt" -UseBasicParsing).Content
if ($sums -is [byte[]]) { $sums = [Text.Encoding]::UTF8.GetString($sums) }
if ($sums -notmatch "(?m)^([a-f0-9]{64})\s+waku-$Architecture\.msix\s*$") { throw 'Missing waku checksum' }
Get-VerifiedFile "$wakuRelease/waku-$Architecture.msix" "waku-$version.msix" $Matches[1]
$font = 'https://raw.githubusercontent.com/ryanoasis/nerd-fonts/v3.5.1/patched-fonts/Iosevka'
Get-VerifiedFile "$font/IosevkaNerdFont-Regular.ttf" 'IosevkaNerdFont-Regular.ttf' '5E3F3B0A70FCDC5F1ACE66ECAD69B9913DFD8822FEE221DC5E552C7DBC8C17DF'
Get-VerifiedFile "$font/LICENSE.md" 'Iosevka-LICENSE.md' '7484961B97B41985D54C21700E53F7142A7007D72401ACBD32C0B9C6A5A0B558'
Get-VerifiedFile "$font/README.md" 'Iosevka-README.md' 'C5C8B2EC14A7BD4F96658F3DD501CD076B52BDE43E9FEA6592E1F48BA0EA313F'
Invoke-WebRequest "https://raw.githubusercontent.com/JanDeDobbeleer/waku/v$version/LICENSE" -OutFile "$build\waku-LICENSE.txt" -UseBasicParsing

$wallpapers = Join-Path $PSScriptRoot 'build\wallpapers'
$raw = 'https://raw.githubusercontent.com'
$images = @(
    @('catppuccin\catppuccin-mocha.png', "$raw/zhichaoh/catppuccin-wallpapers/1023077979591cdeca76aae94e0359da1707a60e/minimalistic/catppuccin_triangle.png", 'd90fb89f6aa1c744ec8979ae6012a4017ace1c0502be2905f537a1a967fbdadd'),
    @('catppuccin\catppuccin-latte.png', "$raw/zhichaoh/catppuccin-wallpapers/1023077979591cdeca76aae94e0359da1707a60e/mandelbrot/mandelbrot_gap_lavender.png", 'b8941c5fd2404ee6d424600b75a4f2d011344d9a4f8ba53811df3b8ff0386531'),
    @('gruvbox\gruvbox-dark.png', "$raw/AngelJumbo/gruvbox-wallpapers/a403bfce623a28ee3c2ead4e33f2f747a6bdaedc/wallpapers/minimalistic/gruv-abstract-maze.png", '551667be7e34e449c0bf5cdae1ea05febcaf1a7f5b3250b8bf1f7aeb6a8d48ee'),
    @('gruvbox\gruvbox-light.png', "$raw/AngelJumbo/gruvbox-wallpapers/a403bfce623a28ee3c2ead4e33f2f747a6bdaedc/wallpapers/minimalistic/light/clouds.png", 'a75cca9ce5693738838aa0d152abfa481e6bdd7742d194990cf72880859f255d'),
    @('dracula\dracula.png', "$raw/dracula/wallpaper/f2b8cc4223bcc2dfd5f165ab80f701bbb84e3303/first-collection/base.png", '257066e9d33d917a636aebea95ac77a4f162e142822d311830f2a094e2497a1b'),
    @('rose-pine\rose-pine.png', "$raw/rose-pine/wallpapers/5231136a4c03c027bad61f9a9d775f23feb1e5d9/illustration/block-wave-moon.png", '55e9cd3f6689e79854f007ea678287cd3922abef46bde1ea2faf6f8129913e51'),
    @('rose-pine\rose-pine-dawn.png', "$raw/rose-pine/wallpapers/5231136a4c03c027bad61f9a9d775f23feb1e5d9/illustration/block-wave-dawn.png", '1bbe32f45349c64700cb60e28925d977d8db31b891bbd163f9c8bbbf453bcf62'),
    @('tokyo-night\tokyo-night.png', "$raw/tokyo-night/wallpapers/9a72582d7505da9a28b2fd77c155fbf140f6c8f0/night/abstract/lockscreen_00_3840x2160.png", 'b3112974e0822baca43f0d01af37ec9c574b08b9bee4b1744b5f0750b346377a'),
    @('tokyo-night\tokyo-night-day.png', "$raw/tokyo-night/wallpapers/9a72582d7505da9a28b2fd77c155fbf140f6c8f0/light/abstract/lockscreen_00_3840x2160.png", '991e781fbc8e26b0aa4660756d73ebb8bd194233e339e4769986498c120f7303')
)
foreach ($image in $images) { Get-VerifiedFile $image[1] $image[0] $image[2] $wallpapers }
Remove-UnlistedFiles $wallpapers ($images | ForEach-Object { $_[0] })

# The packages this build needs, so an update can tell which ones changed.
$identity.waku = $version
$identity.font = (Get-FileHash -LiteralPath "$build\IosevkaNerdFont-Regular.ttf").Hash
$identity.wallpapers = Get-FolderHash "$root\wallpapers", $wallpapers
[IO.File]::WriteAllText("$build\build.json", ($identity | ConvertTo-Json))

$env:AEOS_COMMIT = $identity.commit
cargo build --locked --manifest-path "$root\agent\Cargo.toml" --release --target $target
$env:AEOS_COMMIT = $null
if ($LASTEXITCODE) { throw 'Agent build failed' }
if (!(Test-Path -LiteralPath $Compiler)) { $Compiler = Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe' }
& $Compiler /Q "/DArch=$Architecture" "/DTarget=$target" "/DWaku=$version" "/DVersion=$installedVersion" "/DLabel=$display" "/DFileVersion=$fileVersion" "/DOutput=$output" "$PSScriptRoot\aeos.iss"
if ($LASTEXITCODE) { throw 'Installer compilation failed' }
Get-FileHash "$build\$output.exe"
