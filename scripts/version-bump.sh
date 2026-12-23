#!/usr/bin/env bash
# Sets the version: VERSION, which cyrius.cyml reads, and the bundles, which carry it in their first lines.
#
#   ./scripts/version-bump.sh 2.0.0
#
# cyrius distlib ends with 1 because a bridge's bundle does not compile alone (ADR 004), so --check decides.
set -euo pipefail
cd "$(dirname "$0")/.."
[[ "${1:-}" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "usage: $0 X.Y.Z"; exit 2; }
echo "$1" > VERSION
cyrius distlib --all > /dev/null 2>&1 || true
cyrius distlib --check
grep -q "^## \[$1\]" CHANGELOG.md || echo "CHANGELOG.md has no section [$1] yet"
