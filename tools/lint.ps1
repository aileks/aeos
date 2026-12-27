#Requires -Version 7.0
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$root = Split-Path $PSScriptRoot
$version = (Get-Content -LiteralPath "$root\installer\WAKU_VERSION" -Raw).Trim()
$qt = "$env:LOCALAPPDATA\aeos-dev\qt\Lib\site-packages\PySide6"
if ($env:QT_BIN) { $qt = $env:QT_BIN }
elseif (!(Test-Path -LiteralPath "$qt\qmllint.exe")) { $qt = $null }
$format = if ($qt) { "$qt\qmlformat.exe" } else { 'qmlformat.exe' }
$lint = if ($qt) { "$qt\qmllint.exe" } else { 'qmllint.exe' }
Get-Command $format, $lint | Out-Null

# waku scans every qmldir under the config home, so keep type files outside the clone.
$cache = if ($env:XDG_CACHE_HOME) { $env:XDG_CACHE_HOME } else { "$HOME\.cache" }
$types = "$cache\aeos\waku-$version"
if (!(Test-Path -LiteralPath $types -PathType Container)) {
    $release = "https://github.com/JanDeDobbeleer/waku/releases/download/v$version"
    $staging = "$types.$([IO.Path]::GetRandomFileName())"
    New-Item -ItemType Directory -Path $staging | Out-Null
    try {
        $zip = "$staging\waku-qml-types.zip"
        Invoke-WebRequest "$release/checksums.txt" -OutFile "$staging\checksums.txt" -MaximumRetryCount 3
        $sums = Get-Content -LiteralPath "$staging\checksums.txt" -Raw
        if ($sums -notmatch '(?m)^([a-f0-9]{64})\s+waku-qml-types\.zip\s*$') { throw 'Missing waku type checksum' }
        Invoke-WebRequest "$release/waku-qml-types.zip" -OutFile $zip -MaximumRetryCount 3
        if ((Get-FileHash -LiteralPath $zip).Hash -ne $Matches[1]) { throw 'Invalid waku type checksum' }
        Expand-Archive -LiteralPath $zip -DestinationPath "$staging\types"
        [IO.Directory]::Move("$staging\types", $types)
    } finally {
        Remove-Item -LiteralPath $staging -Recurse -Force
    }
}

$files = git -C $root -c core.quotepath=false ls-files --cached --others --exclude-standard -- '*.qml' '*.js'
if ($LASTEXITCODE -or !$files) { throw 'Could not list QML and JavaScript files' }

# qmlformat's batch mode edits in place. Compare two copies to leave the working tree alone.
$temp = Join-Path ([IO.Path]::GetTempPath()) ([IO.Path]::GetRandomFileName())
New-Item -ItemType Directory -Path $temp | Out-Null
try {
    $copies = foreach ($file in $files) {
        $source = "$temp\source\$file"
        $copy = "$temp\formatted\$file"
        [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($source)) | Out-Null
        [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($copy)) | Out-Null
        [IO.File]::Copy("$root\$file", $source)
        [IO.File]::Copy($source, $copy)
        $copy
    }
    [IO.File]::WriteAllLines("$temp\files.txt", [string[]]$copies)
    & $format --newline unix --files "$temp\files.txt"
    if ($LASTEXITCODE) { throw 'qmlformat failed' }
    git -C $temp -c core.autocrlf=false --no-pager diff --no-index --ignore-cr-at-eol -- source formatted
    $formatFailed = $LASTEXITCODE -ne 0
} finally {
    Remove-Item -LiteralPath $temp -Recurse -Force
}

# Relative paths make qmllint miss singleton entries in the file's qmldir.
$paths = @($files | ForEach-Object { "$root\$_" })
& $lint --max-warnings 0 -I "$root\modules" -I $types @paths
if ($LASTEXITCODE -or $formatFailed) { throw 'QML and JavaScript checks failed' }
