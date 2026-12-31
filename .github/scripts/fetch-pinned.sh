#!/usr/bin/env bash
# Take the pinned checker (artifact `pinned`: frob, grimble, crunk, their analysis cache and the
# key that signed it, as one tar) from the last green full run on dev-next.
# frob:ticket 01MANH33E5DDQ4264A0PW11PWV
# Usage: fetch-pinned.sh DEST. Needs GH_TOKEN. Sets found=true|false in $GITHUB_OUTPUT when set.
# Found: DEST holds bin/, config/ and cache/ (export XDG_CONFIG_HOME and XDG_CACHE_HOME from it).
# Not found (no green run yet, or the artifact expired): says so, exits 0 with found=false, and the
# caller builds the checker itself.
set -euo pipefail
dest=${1:?usage: fetch-pinned.sh DEST}
report() { if [ -n "${GITHUB_OUTPUT:-}" ]; then echo "found=$1" >> "$GITHUB_OUTPUT"; fi; }
run=$(gh run list --workflow ci.yml --branch dev-next --event push --status success --limit 1 \
  --json databaseId --jq '.[0].databaseId // empty' || true)
mkdir -p "$dest"
if [ -n "$run" ] && gh run download "$run" -n pinned -D "$dest" 2>/dev/null; then
  tar -C "$dest" -xpf "$dest/pinned.tar"
  echo "pinned checker taken from run $run"
  report true
else
  echo "no pinned checker found (run '${run:-none}'): building one"
  report false
fi
