#Requires -Version 7.0
[CmdletBinding(PositionalBinding = $false)]
param(
    [Parameter(Position = 0)][ValidateSet('setup', 'check', 'run', 'status', 'stop', 'installer')][string]$Task,
    [Parameter(Position = 1)][ValidateSet('all', 'shell', 'installer', 'agent')][string]$Part = 'all',
    [ValidateSet('x64', 'arm64')][string]$Architecture = 'x64',
    [ValidateSet('dev', 'nightly', 'release')][string]$Type = 'dev'
)

$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$venv = "$env:LOCALAPPDATA\aeos-dev\qt"
$python = "$venv\Scripts\python.exe"
$manifest = "$root\agent\Cargo.toml"

if (!$Task -or ($Task -notin 'setup', 'check' -and $PSBoundParameters.ContainsKey('Part')) -or
    ($Task -ne 'installer' -and ($PSBoundParameters.ContainsKey('Architecture') -or $PSBoundParameters.ContainsKey('Type')))) {
    throw @'
Usage: .\tools\dev.ps1 setup | check [shell | installer | agent]
       .\tools\dev.ps1 run | status | stop
       .\tools\dev.ps1 installer [-Architecture x64 | arm64] [-Type dev | nightly | release]
'@
}

function Invoke-Step([string]$Name, [string]$Command) {
    Write-Host "== $Name"
    & $Command @args
    if ($LASTEXITCODE) { throw "$Name failed (exit code $LASTEXITCODE)" }
}

function Test-Trial {
    wakuc.exe --config-home $root status *> $null
    $LASTEXITCODE -eq 0
}

switch ($Task) {
    'setup' {
        Invoke-Step 'Git' git.exe --version
        if ($Part -in 'all', 'installer') {
            Invoke-Step 'jq' jq.exe --version
        }
        if ($Part -in 'all', 'shell') {
            if (!(Test-Path -LiteralPath $python)) {
                Invoke-Step 'Python environment' python.exe -m venv $venv
            }
            Invoke-Step 'Qt' $python -m pip install PySide6-Essentials==6.12.1
        }
        if ($Part -in 'all', 'agent') {
            Invoke-Step 'Rust' rustc.exe --version
            Invoke-Step 'rustfmt' cargo.exe fmt --version
            Invoke-Step 'Clippy' cargo.exe clippy --version
        }
    }
    'check' {
        if ($Part -in 'all', 'shell') {
            if (!(Test-Path -LiteralPath $python)) { throw 'Run .\tools\dev.ps1 setup shell first.' }
            Write-Host '== lint'
            & "$PSScriptRoot\lint.ps1"
            Invoke-Step 'Qt tests' $python "$PSScriptRoot\test.py"
        }
        if ($Part -in 'all', 'installer') {
            # Setup and upgrade exercise the shipped scripts, which use .NET Framework.
            Invoke-Step 'installer tests' powershell.exe -NoProfile -File "$root\installer\test-setup.ps1"
            Invoke-Step 'upgrade tests' powershell.exe -NoProfile -File "$root\installer\test-upgrade.ps1"
            Invoke-Step 'release tests' pwsh.exe -NoProfile -File "$root\installer\test-release.ps1"
        }
        if ($Part -in 'all', 'agent') {
            Invoke-Step 'cargo fmt' cargo.exe fmt --manifest-path $manifest --check
            Invoke-Step 'cargo clippy' cargo.exe clippy --manifest-path $manifest --workspace --all-targets '--' -D warnings
            Invoke-Step 'cargo test' cargo.exe test --manifest-path $manifest --workspace
        }
    }
    'installer' {
        & "$root\installer\build.ps1" -Architecture $Architecture -Type $Type
    }
    'run' {
        if (Test-Trial) { throw 'A trial is already running for this clone.' }
        # The app execution alias can exit before the bar. Track the trial through wakuc.
        $log = "$env:TEMP\waku.log"
        $arguments = '--config-home "{0}" --watch --keep-taskbar --no-tray --no-keys --no-tiling --log-file "{1}"' -f $root, $log
        Start-Process -FilePath waku.exe -ArgumentList $arguments -WindowStyle Hidden
        try {
            foreach ($attempt in 1..30) {
                Start-Sleep -Milliseconds 500
                if (Test-Trial) {
                    do { Start-Sleep -Seconds 1 } while (Test-Trial)
                    return
                }
            }
            throw "The trial did not start. Check $log."
        } finally {
            if (Test-Trial) { wakuc.exe --config-home $root quit }
        }
    }
    'status' {
        wakuc.exe --config-home $root status
        exit $LASTEXITCODE
    }
    'stop' {
        wakuc.exe --config-home $root quit
        exit $LASTEXITCODE
    }
}
