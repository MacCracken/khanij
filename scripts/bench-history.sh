#!/usr/bin/env bash
# Runs the benches and appends their times to bench-history.csv (kept out of git: the figures are this computer's).
#
#   ./scripts/bench-history.sh "before the change"
#
# A run adds a line `# <date> <revision> <label>`, then `<bench>,<least>,<mean>`, as cyrius prints them. The least is
# `-` where cyrius says that the clock does not resolve it, and shows the mean in its place. A run that fails adds
# nothing.
set -euo pipefail
cd "$(dirname "$0")/.."
rev="$(git rev-parse --short HEAD 2> /dev/null || echo unknown)"
git diff --quiet HEAD 2> /dev/null || rev="$rev-dirty"
log=$(mktemp)
trap 'rm "$log"' EXIT
cyrius bench > "$log" 2>&1 || { tail -12 "$log"; echo "$0: the benches failed; nothing is recorded"; exit 1; }

# `  NAME: MEAN avg (min=LEAST max=...) ...`, and after some of them a line in brackets with what cyrius says about it.
rows=$(awk '
    function put() { if (name != "") print name "," least "," mean }
    / avg \(min=/ { put(); name = $1; sub(/:$/, "", name); mean = $2; least = substr($4, 6) }
    /min UNRESOLVED/ { least = "-" }
    END { put() }' "$log")
[ -n "$rows" ] || { echo "$0: no line of cyrius bench reads as a bench; nothing is recorded"; exit 1; }
printf '# %s\n%s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ) $rev ${1:-}" "$rows" >> bench-history.csv
echo "$rows"
