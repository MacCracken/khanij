#!/bin/bash
# Run the criterion suite (all features, so the feature-gated benches run
# too) and append the results to bench-history.csv.
#
# Usage: ./scripts/bench-history.sh [label] [criterion args...]
#   e.g. ./scripts/bench-history.sh "post-review" --noplot
#
# Each run is preceded by a `# <date> <git rev> <label>` header line so runs
# can be told apart and compared (e.g. baseline vs post-review).
set -euo pipefail

LABEL="${1:-}"
shift || true
REV="$(git rev-parse --short HEAD 2>/dev/null || echo unknown)"
if ! git diff --quiet HEAD 2>/dev/null; then
    REV="${REV}-dirty"
fi

echo "# $(date -u +%Y-%m-%dT%H:%M:%SZ) ${REV} ${LABEL}" >> bench-history.csv
cargo bench --all-features --bench benchmarks -- --output-format bencher "$@" 2>/dev/null \
    | grep --line-buffered -E '^test .* bench:' \
    | tee -a bench-history.csv
