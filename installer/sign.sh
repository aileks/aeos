#!/bin/bash
# Signs an update manifest with the minisign key in UPDATE_SIGNING_KEY, then checks the signature
# against the public keys Aeos trusts. The signature goes beside the manifest, with .sig added.
set -euo pipefail

manifest=$1
minisign=${MINISIGN:-minisign}
trusted=${TRUSTED_KEYS:-$(dirname "${BASH_SOURCE[0]}")/../agent/crates/aeos-update/update-keys.txt}
if [[ -z ${UPDATE_SIGNING_KEY:-} ]]; then
    echo "UPDATE_SIGNING_KEY is empty. See Update Signing in AGENTS.md." >&2
    exit 1
fi

key=$(mktemp)
trap 'rm -f "$key"' EXIT
printf '%s\n' "$UPDATE_SIGNING_KEY" >"$key"
"$minisign" -S -W -s "$key" -m "$manifest" -x "$manifest.sig" -t "Aeos update manifest" </dev/null >/dev/null

while read -r public _; do
    if [[ -z $public || $public == \#* ]]; then continue; fi
    if "$minisign" -V -q -P "$public" -m "$manifest" -x "$manifest.sig" 2>/dev/null; then
        echo "Signed $(basename "$manifest")"
        exit 0
    fi
done < <(tr -d '\r' <"$trusted")
rm -f "$manifest.sig"
echo "The signing key matches no key in $(basename "$trusted")" >&2
exit 1
