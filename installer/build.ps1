param(
    [ValidateSet('x64', 'arm64')][string]$Architecture = 'x64',
    [string]$Compiler = "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
)

$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$version = (Get-Content -LiteralPath "$root\WAKU_VERSION" -Raw).Trim()
$target = if ($Architecture -eq 'x64') { 'x86_64' } else { 'aarch64' }
$target += '-pc-windows-msvc'
$build = Join-Path $PSScriptRoot "build\$Architecture"
New-Item -Path $build -ItemType Directory -Force | Out-Null

function Get-VerifiedFile([string]$Url, [string]$Name, [string]$Hash) {
    $path = Join-Path $build $Name
    if (!(Test-Path -LiteralPath $path)) {
        Invoke-WebRequest -Uri $Url -OutFile "$path.partial" -UseBasicParsing
        if ((Get-FileHash -LiteralPath "$path.partial").Hash -ne $Hash) { throw "Invalid checksum for $Name" }
        Move-Item -LiteralPath "$path.partial" -Destination $path
    }
    if ((Get-FileHash -LiteralPath $path).Hash -ne $Hash) { throw "Invalid checksum for $Name" }
}

$release = "https://github.com/JanDeDobbeleer/waku/releases/download/v$version"
$sums = (Invoke-WebRequest -Uri "$release/checksums.txt" -UseBasicParsing).Content
if ($sums -is [byte[]]) { $sums = [Text.Encoding]::UTF8.GetString($sums) }
if ($sums -notmatch "(?m)^([a-f0-9]{64})\s+waku-$Architecture\.msix\s*$") { throw 'Missing waku checksum' }
Get-VerifiedFile "$release/waku-$Architecture.msix" "waku-$version.msix" $Matches[1]
$font = 'https://raw.githubusercontent.com/ryanoasis/nerd-fonts/v3.5.1/patched-fonts/Iosevka'
Get-VerifiedFile "$font/IosevkaNerdFont-Regular.ttf" 'IosevkaNerdFont-Regular.ttf' '5E3F3B0A70FCDC5F1ACE66ECAD69B9913DFD8822FEE221DC5E552C7DBC8C17DF'
Get-VerifiedFile "$font/LICENSE.md" 'Iosevka-LICENSE.md' '7484961B97B41985D54C21700E53F7142A7007D72401ACBD32C0B9C6A5A0B558'
Get-VerifiedFile "$font/README.md" 'Iosevka-README.md' 'C5C8B2EC14A7BD4F96658F3DD501CD076B52BDE43E9FEA6592E1F48BA0EA313F'
Invoke-WebRequest "https://raw.githubusercontent.com/JanDeDobbeleer/waku/v$version/LICENSE" -OutFile "$build\waku-LICENSE.txt" -UseBasicParsing

cargo build --locked --manifest-path "$root\agent\Cargo.toml" --release --target $target
if ($LASTEXITCODE) { throw 'Agent build failed' }
if (!(Test-Path -LiteralPath $Compiler)) { $Compiler = Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe' }
& $Compiler /Q "/DArch=$Architecture" "/DTarget=$target" "/DWaku=$version" "$PSScriptRoot\aeos.iss"
if ($LASTEXITCODE) { throw 'Installer compilation failed' }
Get-FileHash "$build\aeos-$Architecture.exe"
