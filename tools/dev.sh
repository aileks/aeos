#!/bin/bash
set -euo pipefail

usage() {
    cat >&2 <<'EOF'
usage: tools/dev.sh <task>
  run                            start a trial bar from this clone
  status                         show whether the trial bar runs; exit code 2 means it doesn't
  stop                           stop the trial bar
  check [shell | installer | agent]
                                 run every check, or one part: lint and the Qt tests, the installer
                                 tests, or the agent's fmt, clippy and tests
  installer [arm64] [--release | --nightly]
                                 build the installer under installer/build/<architecture> (default x64)
                                 --release names and labels it with the version in agent/Cargo.toml
                                 --nightly names and labels it with the commit date and hash
EOF
    exit 2
}

case ${1:-} in
run | status | stop | check | installer) ;;
*) usage ;;
esac
if ! command -v cygpath >/dev/null; then
    echo "tools/dev.sh needs MSYS2 or Git Bash. WSL's bash can't run it." >&2
    exit 1
fi

repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
home=$(cygpath -w "$repo")
manifest=$(cygpath -w "$repo/agent/Cargo.toml")

step() {
    echo "== $1"
    shift
    "$@"
}

case ${1:-} in
run)
    # Ctrl+C misses native waku and its alias can exit early. Track the bar through wakuc.
    trap 'wakuc --config-home "$home" quit >/dev/null 2>&1 || true' INT TERM
    waku --config-home "$home" --watch --keep-taskbar --no-tray --no-keys --no-tiling --log-file "$LOCALAPPDATA\\Temp\\waku.log" &
    for _ in {1..30}; do
        wakuc --config-home "$home" status >/dev/null 2>&1 && break
        sleep 0.5
    done
    while wakuc --config-home "$home" status >/dev/null 2>&1; do sleep 1; done
    ;;
status) exec wakuc --config-home "$home" status ;;
stop) exec wakuc --config-home "$home" quit ;;
check)
    part=${2:-all}
    case $part in
    all | shell | installer | agent) ;;
    *) usage ;;
    esac
    if [[ $part == all || $part == shell ]]; then
        step lint "$repo/tools/lint.sh"
        step tests "$(cygpath -u "$LOCALAPPDATA")/aeos-dev/qt/Scripts/python.exe" "$(cygpath -w "$repo/tools/test.py")"
    fi
    if [[ $part == all || $part == installer ]]; then
        unset PSModulePath
        step "installer tests" powershell.exe -NoProfile -File "$(cygpath -w "$repo/installer/test-setup.ps1")"
        step "upgrade tests" powershell.exe -NoProfile -File "$(cygpath -w "$repo/installer/test-upgrade.ps1")"
        step "release tests" powershell.exe -NoProfile -File "$(cygpath -w "$repo/installer/test-release.ps1")"
    fi
    if [[ $part == all || $part == agent ]]; then
        step "cargo fmt" cargo fmt --manifest-path "$manifest" --check
        step "cargo clippy" cargo clippy --manifest-path "$manifest" --workspace --all-targets -- -D warnings
        step "cargo test" cargo test --manifest-path "$manifest" --workspace
    fi
    ;;
installer)
    shift
    architecture=x64
    type=dev
    for arg in "$@"; do
        case $arg in
        x64 | arm64) architecture=$arg ;;
        --release) type=release ;;
        --nightly) type=nightly ;;
        *) usage ;;
        esac
    done
    # Let Windows PowerShell find its own modules when Git Bash inherited PowerShell 7's paths.
    unset PSModulePath
    exec powershell.exe -NoProfile -File "$(cygpath -w "$repo/installer/build.ps1")" -Architecture "$architecture" -Type "$type"
    ;;
*) usage ;;
esac
