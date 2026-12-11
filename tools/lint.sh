#!/usr/bin/env bash
# Lint aeos's QML and JavaScript on Linux against the waku release named in WAKU_VERSION.
#
# Needs qmlformat and qmllint (Debian/Ubuntu: qt6-declarative-dev-tools). QT_BIN overrides the
# folder they live in. waku's type files (waku-qml-types.zip from the release) are cached outside
# the repo, because waku scans every qmldir under its config home.
set -euo pipefail

repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
version=$(<"$repo/WAKU_VERSION")
qt_bin=${QT_BIN:-/usr/lib/qt6/bin}
types="${XDG_CACHE_HOME:-$HOME/.cache}/aeos/waku-$version"

for tool in qmlformat qmllint; do
    if [[ ! -x $qt_bin/$tool ]]; then
        echo "lint: $qt_bin/$tool not found; install qt6-declarative-dev-tools or set QT_BIN" >&2
        exit 2
    fi
done

if [[ ! -d $types ]]; then
    staging="$types.partial"
    release="https://github.com/JanDeDobbeleer/waku/releases/download/v$version"
    rm -rf "$staging"
    mkdir -p "$staging"
    curl -fsSL -o "$staging/waku-qml-types.zip" "$release/waku-qml-types.zip"
    curl -fsSL -o "$staging/checksums.txt" "$release/checksums.txt"
    (cd "$staging" && grep ' waku-qml-types.zip$' checksums.txt | sha256sum --check --quiet)
    unzip -q "$staging/waku-qml-types.zip" -d "$staging/types"
    mv "$staging/types" "$types"
    rm -rf "$staging"
fi

cd "$repo"
mapfile -t files < <(git ls-files --cached --others --exclude-standard -- '*.qml' '*.js')

status=0
for file in "${files[@]}"; do
    if ! "$qt_bin/qmlformat" "$file" | diff -u --label "$file" --label "$file (qmlformat)" "$file" -; then
        status=1
    fi
done

# Absolute paths: given a relative path, qmllint misses the singleton entries in the file's qmldir.
"$qt_bin/qmllint" --max-warnings 0 -I "$repo/modules" -I "$types" "${files[@]/#/$repo/}" || status=1

exit "$status"
