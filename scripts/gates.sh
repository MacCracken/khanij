#!/usr/bin/env bash
# khanij — every check, one verdict. Nothing here repairs anything: a stale file fails and stays as it was.
#
#   bash scripts/gates.sh                # all of it; the logs are in build/gates/
#   bash scripts/gates.sh truth suites   # some parts
#
#   files     the lock, the tags that lib/ comes from, the generated files, the exact arithmetic's self-check, a truth
#             case or a suite for every public function, the bundles, format, lint, documentation, the documents' links,
#             code and versions
#   truth     every numerical function against exact arithmetic under one limit, on ordinary inputs and on all of
#             binary64, and bit for bit the same as an x86_64 ELF, an aarch64 ELF (qemu) and an x86_64 PE (wine)
#             (ADR 002); the values in the register of divergences (ADR 003)
#   suites    the suites on x86_64, plain and with KHANIJ_LOGGING, the logging suite under KHANIJ_LOG, and the examples
#   foreign   the suites and the examples on aarch64 and as PE, held to x86_64's output
#   last      the fuzzers, the benches and `cyrius audit`
#
# cyrius steps run one at a time, since builds share lib/ and build/. The Python steps read only what no other step
# writes, so they run beside each other and beside those, with at most JOBS processes in all. A bare `cyrius distlib`
# ends with 1, because a bridge's bundle does not compile without the core's and its library's; the examples build each
# bridge as a program does.
set -u
cd "$(dirname "$0")/.." || exit 2
ALL="files truth suites foreign last"
[ $# -gt 0 ] || set -- $ALL
for p in "$@"; do
    case " $ALL " in *" ${p:-?} "*) ;; *) echo "usage: bash scripts/gates.sh [$ALL]"; exit 2 ;; esac
done
PARTS=$*
want() { case " $PARTS " in *" $1 "*) return 0 ;; esac; return 1; }
OUT=build/gates
mkdir -p "$OUT"
export WINEDEBUG=-all
ulimit -c 0
PY="python3 -I -B"
TRUTH="$PY scripts/oracle/truth.py"
ROWS=${ROWS:-300}           # rows a case in the truth gate, from the case's own range
RANGE_ROWS=${RANGE_ROWS:-40}            # and from all of binary64
JOBS=${JOBS:-$(($(nproc) / 2 > 1 ? $(nproc) / 2 : 1))}
HALF=$((JOBS > 1 ? JOBS / 2 : 1))
SUITES=$(find tests -name '*.tcyr' | wc -l)
FUZZERS=$(find tests -name '*.fcyr' | wc -l)
BENCHES=$(find tests -name '*.bcyr' | wc -l)
RAN=0
FAILED=()
BESIDE=()                   # the steps under way: process, how many processes it may have, when it began, name, pattern
BUSY=0                      # how many they may have together

fail() { FAILED+=("$1"); echo "    FAILED: $1"; [ -z "${2:-}" ] || tail -12 "$2" | cut -c1-200 | sed 's/^/    | /'; }

verdict() { # verdict <name> <pattern its log must have> <exit status> <seconds>
    RAN=$((RAN + 1))
    printf '%-22s %4d s  %s\n' "$1" "$4" "$(grep -E "$2" "$OUT/$1.log" | tail -1 | cut -c1-120)"
    if [ "$3" -ne 0 ]; then fail "$1 (exit $3)" "$OUT/$1.log"; return 1; fi
    grep -qE "$2" "$OUT/$1.log" || fail "$1 (no verdict)" "$OUT/$1.log"
}

room() { # room <n>: waits for the steps beside, the oldest first, until n more processes fit into JOBS or none is left
    local pid n began name pattern
    while [ ${#BESIDE[@]} -gt 0 ] && [ $((BUSY + $1)) -gt "$JOBS" ]; do
        IFS=$'\t' read -r pid n began name pattern <<< "${BESIDE[0]}"
        wait "$pid"
        verdict "$name" "$pattern" $? $(($(stat -c %Y "$OUT/$name.log") - began))
        BESIDE=("${BESIDE[@]:1}")
        BUSY=$((BUSY - n))
    done
}

# beside <n> <name> <pattern> <command...>: a step of at most n processes that writes nothing but its log, at the same
# time as the next ones
beside() {
    local n=$1 name=$2 pattern=$3
    shift 3
    room "$n"
    timeout 1200 "$@" > "$OUT/$name.log" 2>&1 &         # in a process group of its own, all of which ends with timeout
    BESIDE+=("$!"$'\t'"$n"$'\t'"$(date +%s)"$'\t'"$name"$'\t'"$pattern")
    BUSY=$((BUSY + n))
}
settle() { room "$JOBS"; }      # waits for all of them
trap 'for b in "${BESIDE[@]}"; do kill "${b%%$'"'\t'"'*}" 2> /dev/null; done' EXIT

step() { # step <name> <pattern its log must have> <command...>
    local name=$1 pattern=$2 t rc
    shift 2
    room 1
    t=$SECONDS
    if declare -F "$1" > /dev/null; then "$@" > "$OUT/$name.log" 2>&1; else timeout --foreground 1200 "$@" > "$OUT/$name.log" 2>&1; fi
    rc=$?
    verdict "$name" "$pattern" $rc $((SECONDS - t))
}

# Format, lint and documentation of every source. Each tool ends with 0 only when it has read every file and has nothing
# to say.
sources() {
    local files=(src/*.cyr docs/examples/*.cyr tests/*.*cyr) bad=0 f
    cyrius fmt --check "${files[@]}" || { echo "fmt ends with $?"; bad=1; }
    cyrius lint --exit-with-count "${files[@]}" > "$OUT/lint.txt" 2>&1 || {
        echo "lint ends with $?"; bad=1
        awk '/^=== /{at = $3} !/^===|^0 |warnings/{print at ": " $0}' "$OUT/lint.txt"
    }
    cyrius doc --check "${files[@]}" > "$OUT/doc.txt" 2>&1 || {
        echo "doc ends with $?"; bad=1
        grep -vE '^[0-9]+ documented' "$OUT/doc.txt"
    }
    # a private function has its comment too, which `cyrius doc` does not ask for
    for f in src/*.cyr; do
        case $f in src/special*) continue ;; esac
        awk -v file="$f" '/^fn /{if (above !~ /^# /) {print file ":" NR ": no comment above " $2; bad = 1}}
            !/^#[a-z_]+$/{above = $0} END{exit bad}' "$f" || bad=1
    done
    [ $bad -eq 0 ] && echo "sources: ${#files[@]} files, clean"
}

# No global name of a bundle, khanij's or one that a bridge stands on, is another's. The compiler is silent about a second
# table of the same length, and the last one wins.
names() {
    awk '/^(fn|struct|enum|const|var) /{
            name = $2; sub(/[^A-Za-z_0-9].*/, "", name)
            if (name in at && at[name] != FILENAME) { print name ": in " at[name] " and in " FILENAME; bad = 1 }
            at[name] = FILENAME
        }
        END{n = length(at); if (!bad && n > 0) print "names: " n ", each in one bundle"; exit bad || n == 0}' \
        lib/{hisab,kimiya,pravash,dravya,badal}.cyr dist/khanij*.cyr
}

flags() { case $1 in aarch64) echo --aarch64 ;; pe) echo --win ;; esac; }
runner() { case $1 in aarch64) echo qemu-aarch64 ;; pe) echo wine ;; esac; }

examples() { # each example on one target ends with 0 and prints its .expected
    local e name out bad=0
    for e in docs/examples/*.cyr; do
        name=$(basename "$e" .cyr)
        out=$OUT/$name-$1
        # shellcheck disable=SC2046
        cyrius build $(flags "$1") "$e" "$out" > "$out.build" 2>&1 || {
            cat "$out.build"; echo "$name on $1 does not build"; bad=1; continue
        }
        # shellcheck disable=SC2046
        timeout --foreground 300 $(runner "$1") "$out" > "$out.txt" || {
            echo "$name on $1 ends with $?"; bad=1; continue
        }
        tr -d '\r' < "$out.txt" | diff - "docs/examples/$name.expected" || {
            echo "$name on $1 prints something else"; bad=1
        }
    done
    [ $bad -eq 0 ] && echo "examples on $1: as expected"
}

told() { tr -d '\r' < "$1" | grep -E '^===|^[0-9]+ passed|FAIL'; } # what a suite says, without the compiler's notes
suites() { # suites <target> <options...>
    local t=$1
    shift
    step "suites-$t" "^$SUITES passed, 0 failed" cyrius test "$@"
    ! grep -qE '^warning:.*(duplicate|redefined)' "$OUT/suites-$t.log" || fail "suites-$t (one name defined twice)"
    [ "$t" = x86_64 ] || diff <(told "$OUT/suites-x86_64.log") <(told "$OUT/suites-$t.log") > "$OUT/suites-$t.diff" \
        || fail "suites-$t (says something else than x86_64)" "$OUT/suites-$t.diff"
}

if want files; then
    beside 1 mpfr 'published values, ok$' $PY scripts/oracle/mp.py
    beside 1 vendored '2 files and [1-9][0-9]* kernels, 0 not as recorded' $PY scripts/vendor_pramana.py --check
    beside 1 cover ' 0 by neither' $TRUTH --cover dist/khanij*.cyr
    beside 1 probe-core 'is current' $TRUTH --probe tests/probe_core.cyr --check
    beside 1 probe-bridge 'is current' $TRUTH --cases cases_chemistry --probe tests/probe_chemistry.cyr --check
    beside "$HALF" golden-core 'is current' $TRUTH --golden tests/golden_core.cyr --check -j "$HALF"
    beside 1 golden-bridge 'is current' $TRUTH --cases cases_chemistry --golden tests/golden_chemistry.cyr --check -j 1
    step lock '^[1-9][0-9]* verified, 0 failed' cyrius deps --verify
    step tags 'exactly what the tags resolve' cyrius deps --locked --features chemistry,fluids,mechanics,weather
    step bundles 'current: dist/khanij.cyr' cyrius distlib --check
    step names 'names: .*, each in one bundle' names
    step sources 'sources: .*, clean' sources
    step documents 'documents: ' $PY scripts/check_docs.py
    settle
fi

if want truth; then
    for t in x86_64 aarch64 pe; do
        # shellcheck disable=SC2046
        step "probe-$t" 'OK' cyrius build $(flags $t) tests/probe.cyr "$OUT/probe-$t"
        # shellcheck disable=SC2046
        step "bridge-$t" 'OK' cyrius build $(flags $t) tests/probe_bridge.cyr "$OUT/bridge-$t"
    done
    CORE=(--run "$OUT/probe-x86_64" --same "qemu-aarch64 $OUT/probe-aarch64" --same "wine $OUT/probe-pe" -j "$HALF")
    BRIDGE=(--cases cases_chemistry --run "$OUT/bridge-x86_64" --same "qemu-aarch64 $OUT/bridge-aarch64" \
        --same "wine $OUT/bridge-pe" -j "$HALF")
    beside "$HALF" truth-core ', ok$' $TRUTH "${CORE[@]}" -n "$ROWS"
    beside "$HALF" truth-range ', ok$' $TRUTH "${CORE[@]}" --range -n "$RANGE_ROWS"
    beside 1 truth-register 'rows of the register, 0 wrong' $TRUTH --register docs/adr/003-divergences.md \
        --run "$OUT/probe-x86_64"
    beside 1 truth-register-bridge 'rows of the register, 0 wrong' $TRUTH --cases cases_chemistry \
        --register docs/adr/003-divergences.md --run "$OUT/bridge-x86_64"
    beside "$HALF" truth-bridge ', ok$' $TRUTH "${BRIDGE[@]}" -n "$ROWS"
    beside "$HALF" truth-bridge-range ', ok$' $TRUTH "${BRIDGE[@]}" --range -n "$RANGE_ROWS"
    settle
fi

if want suites || want foreign; then suites x86_64; fi
if want suites; then
    suites logging -D KHANIJ_LOGGING
    step log-variable '^[1-9][0-9]* passed, 0 failed' env KHANIJ_LOG=error cyrius test tests/logging.tcyr
    step examples-x86_64 'as expected' examples x86_64
fi
if want foreign; then
    suites aarch64 --aarch64
    suites pe --win
    step examples-aarch64 'as expected' examples aarch64
    step examples-pe 'as expected' examples pe
fi

if want last; then
    step fuzz "$FUZZERS passed, 0 failed" cyrius fuzz --poison --bounds
    step bench "$BENCHES passed, 0 failed" cyrius bench
    step audit 'ok: docs complete' cyrius audit
fi

if [ ${#FAILED[@]} -gt 0 ]; then
    printf 'FAILED: %s\n' "${FAILED[@]}"
    exit 1
fi
[ $RAN -gt 0 ] || { echo "no gate ran"; exit 1; }
echo "every gate of: $PARTS ($RAN steps)"
