#!/bin/bash
# Lint aeos's QML and JavaScript against the waku release named in installer/WAKU_VERSION.
#
# Needs Qt 6's qmlformat and qmllint, on PATH or in the folder QT_BIN names. waku's type files (waku-qml-types.zip from the release) are cached outside
# the repo, because waku scans every qmldir under its config home.
set -euo pipefail

repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
version=$(<"$repo/installer/WAKU_VERSION")
version=${version%$'\r'}
if [[ -z ${QT_BIN:-} && -n ${LOCALAPPDATA:-} ]] && command -v cygpath >/dev/null; then
    qt="$(cygpath -u "$LOCALAPPDATA")/aeos-dev/qt/Lib/site-packages/PySide6"
    if [[ -x $qt/qmllint.exe ]]; then
        QT_BIN=$qt
    fi
fi
qmlformat=${QT_BIN:+$QT_BIN/}qmlformat
qmllint=${QT_BIN:+$QT_BIN/}qmllint
types="${XDG_CACHE_HOME:-$HOME/.cache}/aeos/waku-$version"

for tool in "$qmlformat" "$qmllint"; do
    if ! command -v "$tool" >/dev/null; then
        echo "lint: $tool not found; put Qt's QML tools on PATH or set QT_BIN" >&2
        exit 2
    fi
done

if [[ ! -d $types ]]; then
    mkdir -p "$(dirname "$types")"
    staging=$(mktemp -d "$types.XXXXXXXX")
    trap 'rm -rf "$staging"' EXIT
    release="https://github.com/JanDeDobbeleer/waku/releases/download/v$version"
    curl -fsSL -o "$staging/waku-qml-types.zip" "$release/waku-qml-types.zip"
    curl -fsSL -o "$staging/checksums.txt" "$release/checksums.txt"
    (cd "$staging" && grep ' waku-qml-types.zip$' checksums.txt | sha256sum --check --quiet)
    if command -v unzip >/dev/null; then
        unzip -q "$staging/waku-qml-types.zip" -d "$staging/types"
    else
        mkdir "$staging/types"
        "$WINDIR/System32/tar.exe" -xf "$staging/waku-qml-types.zip" -C "$staging/types"
    fi
    mv "$staging/types" "$types"
fi

cd "$repo"
mapfile -t files < <(git ls-files --cached --others --exclude-standard -- '*.qml' '*.js')

status=0
for file in "${files[@]}"; do
    # Windows stdout adds a carriage return even when qmlformat already emits CRLF.
    if ! "$qmlformat" --newline unix "$file" | diff --strip-trailing-cr -u --label "$file" --label "$file (qmlformat)" "$file" -; then
        status=1
    fi
done

# Absolute paths: given a relative path, qmllint misses the singleton entries in the file's qmldir.
"$qmllint" --max-warnings 0 -I "$repo/modules" -I "$types" "${files[@]/#/$repo/}" || status=1

exit "$status"
