#!/usr/bin/env bash
# khanij — every check, one verdict. Nothing here repairs anything: a stale file fails and stays as it was.
#
#   bash scripts/gates.sh                # all of it; the logs are in build/gates/
#   bash scripts/gates.sh truth suites   # some parts
#
#   files     the lock, the generated files, the bundles, format, lint, documentation, the documents' links and code
#   truth     every numerical function against 800-bit arithmetic under one limit, and bit for bit the same as an x86_64 ELF, an
#             aarch64 ELF (qemu) and an x86_64 PE (wine) (ADR 002); the values in the register of divergences (ADR 003)
#   suites    the suites on x86_64, plain and with KHANIJ_LOGGING, and the examples
#   foreign   the suites and the examples on aarch64 and as PE, held to x86_64's output
#   last      the fuzzers, the benches and `cyrius audit`
#
# cyrius steps run one at a time, since builds share lib/ and build/. A bare `cyrius distlib` ends with 1, because a bridge's
# bundle does not compile without the core's and its library's; the examples build both bridges as a program does.
set -u
cd "$(dirname "$0")/.." || exit 2
ALL="files truth suites foreign last"
PARTS=${*:-$ALL}
for p in $PARTS; do
    case " $ALL " in *" $p "*) ;; *) echo "usage: bash scripts/gates.sh [$ALL]"; exit 2 ;; esac
done
want() { case " $PARTS " in *" $1 "*) return 0 ;; esac; return 1; }
OUT=build/gates
mkdir -p "$OUT"
export WINEDEBUG=-all
ulimit -c 0
PY="python3 -I -B"
ROWS=${ROWS:-300}           # rows a case in the truth gate
JOBS=${JOBS:-$(($(nproc) / 2 > 1 ? $(nproc) / 2 : 1))}
SUITES=$(find tests -name '*.tcyr' | wc -l)
FAILED=()

fail() { FAILED+=("$1"); echo "    FAILED: $1"; [ -z "${2:-}" ] || tail -12 "$2" | cut -c1-200 | sed 's/^/    | /'; }

# step <name> <pattern its log must have> <command...>
step() {
    local name=$1 pattern=$2 rc t=$SECONDS
    shift 2
    if declare -F "$1" > /dev/null; then "$@" > "$OUT/$name.log" 2>&1; else timeout --foreground 1200 "$@" > "$OUT/$name.log" 2>&1; fi
    rc=$?
    printf '%-22s %4d s  %s\n' "$name" $((SECONDS - t)) "$(grep -E "$pattern" "$OUT/$name.log" | tail -1 | cut -c1-120)"
    if [ $rc -ne 0 ]; then fail "$name (exit $rc)" "$OUT/$name.log"; return 1; fi
    grep -qE "$pattern" "$OUT/$name.log" || fail "$name (no verdict)" "$OUT/$name.log"
}

source_rules() { # format, lint and documentation of every source
    local f bad=0
    for f in src/*.cyr docs/examples/*.cyr tests/*.*cyr; do
        cyrius fmt --check "$f" > /dev/null 2>&1 || { echo "not formatted: $f"; bad=1; }
        if cyrius lint "$f" 2>&1 | grep -E 'warn line|error:'; then echo "^ lint: $f"; bad=1; fi
        if cyrius doc --check "$f" 2>&1 | grep -E ' [1-9][0-9]* undocumented'; then echo "^ undocumented: $f"; bad=1; fi
    done
    [ $bad -eq 0 ] && echo "sources: clean"
}

flags() { case $1 in aarch64) echo --aarch64 ;; pe) echo --win ;; esac; }
runner() { case $1 in aarch64) echo qemu-aarch64 ;; pe) echo wine ;; esac; }

examples() { # each example on one target prints its .expected
    local e name
    for e in docs/examples/*.cyr; do
        name=$(basename "$e" .cyr)
        # shellcheck disable=SC2046
        cyrius build $(flags "$1") "$e" "$OUT/$name-$1" > "$OUT/$name-$1.build" 2>&1 || { cat "$OUT/$name-$1.build"; return 1; }
        # shellcheck disable=SC2046
        $(runner "$1") "$OUT/$name-$1" | tr -d '\r' | diff - "docs/examples/$name.expected" || { echo "$name on $1"; return 1; }
    done
    echo "examples on $1: as expected"
}

told() { tr -d '\r' < "$1" | grep -E '^===|^[0-9]+ passed|FAIL'; } # what a suite says, without the compiler's notes
suites() { # suites <target> <options...>
    local t=$1
    shift
    step "suites-$t" "^$SUITES passed, 0 failed" cyrius test "$@"
    [ "$t" = x86_64 ] || diff <(told "$OUT/suites-x86_64.log") <(told "$OUT/suites-$t.log") > "$OUT/suites-$t.diff" \
        || fail "suites-$t (says something else than x86_64)" "$OUT/suites-$t.diff"
}

if want files; then
    step lock 'verified|ok|match' cyrius deps --verify
    step vendored '2 files, 0 not as recorded' $PY scripts/vendor_pramana.py --check
    step probe-core 'is current' $PY scripts/oracle/truth.py --probe tests/probe_core.cyr --check
    step probe-bridge 'is current' $PY scripts/oracle/truth.py --cases cases_chemistry --probe tests/probe_chemistry.cyr --check
    step golden-core 'is current' $PY scripts/oracle/truth.py --golden tests/golden_core.cyr --check -j "$JOBS"
    step golden-bridge 'is current' $PY scripts/oracle/truth.py --cases cases_chemistry --golden tests/golden_chemistry.cyr --check
    step bundles 'current: dist/khanij.cyr' cyrius distlib --check
    step sources 'sources: clean' source_rules
    step documents 'documents: ' $PY scripts/check_docs.py
fi

if want truth; then
    for t in x86_64 aarch64 pe; do
        # shellcheck disable=SC2046
        step "probe-$t" 'OK' cyrius build $(flags $t) tests/probe.cyr "$OUT/probe-$t"
        # shellcheck disable=SC2046
        step "bridge-$t" 'OK' cyrius build $(flags $t) tests/probe_bridge.cyr "$OUT/bridge-$t"
    done
    step truth-core ', ok$' $PY scripts/oracle/truth.py --run "$OUT/probe-x86_64" -n "$ROWS" -j "$JOBS" \
        --same "qemu-aarch64 $OUT/probe-aarch64" --same "wine $OUT/probe-pe"
    step truth-register 'rows of the register, 0 wrong' $PY scripts/oracle/truth.py --register docs/adr/003-divergences.md \
        --run "$OUT/probe-x86_64"
    step truth-bridge ', ok$' $PY scripts/oracle/truth.py --cases cases_chemistry --run "$OUT/bridge-x86_64" -n "$ROWS" -j "$JOBS" \
        --same "qemu-aarch64 $OUT/bridge-aarch64" --same "wine $OUT/bridge-pe"
fi

if want suites || want foreign; then suites x86_64; fi
if want suites; then
    suites logging -D KHANIJ_LOGGING
    step examples-x86_64 'as expected' examples x86_64
fi
if want foreign; then
    suites aarch64 --aarch64
    suites pe --win
    step examples-aarch64 'as expected' examples aarch64
    step examples-pe 'as expected' examples pe
fi

if want last; then
    step fuzz '2 passed, 0 failed' cyrius fuzz --poison --bounds
    step bench '2 passed, 0 failed' cyrius bench
    step audit 'audit|clean|ok' cyrius audit
fi

if [ ${#FAILED[@]} -gt 0 ]; then
    printf 'FAILED: %s\n' "${FAILED[@]}"
    exit 1
fi
echo "every gate of: $PARTS"
