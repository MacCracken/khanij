#!/usr/bin/env bash
# Sets the version: VERSION, which cyrius.cyml reads; the bundles, which carry it in their first lines; and khanij's tag
# in the manifests that the documents show.
#
#   ./scripts/version-bump.sh 2.0.0
#
# cyrius distlib ends with 1 because a bridge's bundle does not compile alone (ADR 004), so --check decides. When it
# refuses, or the script is stopped, every file is put back as it was. scripts/check_docs.py holds the rest of the
# documents to the version.
set -euo pipefail
cd "$(dirname "$0")/.."
[[ "${1:-}" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "usage: $0 X.Y.Z"; exit 2; }
command -v cyrius > /dev/null || { echo "$0: cyrius is not on PATH; nothing is changed"; exit 1; }
mapfile -t shown < <(grep -lFx '[deps.khanij]' README.md docs/*.md docs/*/*.md)
kept=$(mktemp -d)
cp --parents VERSION dist/* "${shown[@]}" "$kept"
done=
finish() {
    local rc=$?
    [ -n "$done" ] || { cp -R "$kept/." . && echo "$0: not finished; every file is as it was"; }
    rm -r "$kept"
    exit $rc
}
trap finish EXIT
# Once the command that runs has ended, so that it writes nothing after the files are back.
trap 'exit 1' HUP INT TERM

echo "$1" > VERSION
sed -i '/^\[deps\.khanij\]$/,/^tag = /s/^tag = ".*"$/tag = "'"$1"'"/' "${shown[@]}"
cyrius distlib --all > /dev/null 2>&1 || true
cyrius distlib --check
done=1
grep -q "^## \[$1\]" CHANGELOG.md || echo "CHANGELOG.md has no section [$1] yet"
grep -qF "**Version**: $1" docs/development/state.md || echo "docs/development/state.md names another version"
