#!/usr/bin/env bash
# Runs the benches and appends their least times to bench-history.csv (kept out of git: the figures are this computer's).
#
#   ./scripts/bench-history.sh "before the change"
#
# Each run starts with a line `# <date> <revision> <label>`; then `<bench>,<least>,<mean>`, as cyrius prints them.
set -euo pipefail
cd "$(dirname "$0")/.."
rev="$(git rev-parse --short HEAD 2> /dev/null || echo unknown)"
git diff --quiet HEAD 2> /dev/null || rev="$rev-dirty"
echo "# $(date -u +%Y-%m-%dT%H:%M:%SZ) $rev ${1:-}" >> bench-history.csv
cyrius bench 2>&1 | sed -nE 's/^ *([^ :]+): ([^ ]+) avg \(min=([^ ]+) .*/\1,\3,\2/p' | tee -a bench-history.csv
