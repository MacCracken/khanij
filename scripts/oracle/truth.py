"""The truth gate (ADR 002): every numerical function of khanij against 800-bit arithmetic, under one limit.

    python3 -I -B scripts/oracle/truth.py --probe tests/probe_core.cyr       # write the probe that calls every case
    python3 -I -B scripts/oracle/truth.py --run build/probe [-n 400] [-k WORD]   # the gate; -v lists every case
    python3 -I -B scripts/oracle/truth.py --golden tests/golden_core.cyr     # write the rows of tests/golden.tcyr; --check compares

For exact result T, the error may be 16 (one ulp of T + S), where S is the spread that the inputs carry: the sum over the inputs of
how far T moves when that input moves half an ulp, to the side where it moves less. The factor is K below: one number for every
function, fixed before the first measurement, never raised. An integer result must be T, or T at an input moved half an ulp.
"""
import argparse
import importlib
import math
import multiprocessing
import os
import pathlib
import random
import re
import struct
import subprocess
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from mp import M, ulp

CASES = importlib.import_module(os.environ.get("KHANIJ_CASES", "cases")).CASES        # --cases sets it, for the workers too
K = 16
SEED = 20261222
WIDER = 0           # --wide's decades, past both ends of every logarithmic range


def draw(rng, spec):
    kind = spec[0]
    if kind == "pick":
        return float(rng.choice(spec[1]))
    if spec[-1] and rng.random() < 0.15:
        return float(rng.choice(spec[-1]))
    if kind == "log":
        return 10.0 ** rng.uniform(spec[1] - WIDER, spec[2] + WIDER)
    if kind == "signed":
        return math.copysign(10.0 ** rng.uniform(spec[1] - WIDER, spec[2] + WIDER), rng.random() - 0.5)
    if kind == "dec":
        return float("%.*f" % (spec[3], rng.uniform(spec[1], spec[2])))
    return rng.uniform(spec[1], spec[2])


def rows(index, n):
    name, _, specs, _ = CASES[index]
    rng = random.Random("%d %s" % (SEED, name))
    if all(s[0] == "pick" for s in specs) and len(specs) == 1:
        return [(float(v),) for v in specs[0][1]]
    return [tuple(draw(rng, s) for s in specs) for _ in range(n)]


def as_tuple(t):
    return t if isinstance(t, tuple) else (t,)


def half_ulp(x):
    """Half the gap from x to the next binary64, as a real."""
    return M(math.ulp(x)) / 2 if x else M(2.0 ** -1074) / 2


def truth(index, row):
    """[(T, S)] for each output, or [(class, {classes allowed})] for integers."""
    _, _, specs, f = CASES[index]
    x = [M(v) for v in row]
    t = as_tuple(f(*x))
    whole = isinstance(t[0], int)
    allowed = [{v} for v in t] if whole else None
    spread = [M(0)] * len(t)
    for i, s in enumerate(specs):
        if s[0] == "pick" or not math.isfinite(row[i]) or row[i] == 0:
            continue
        sides = []
        for d in (half_ulp(row[i]), -half_ulp(row[i])):
            y = list(x)
            y[i] = x[i] + d
            sides.append(as_tuple(f(*y)))
        for j in range(len(t)):
            if whole:
                allowed[j] |= {side[j] for side in sides}
                continue
            moved = [abs(side[j] - t[j]) for side in sides]
            moved = [m for m in moved if not m.nan() and not m.inf()]
            if moved:
                spread[j] = spread[j] + min(moved, key=float) if len(moved) == 1 or moved[0] < moved[1] else spread[j] + moved[1]
    return [(t[j], allowed[j]) for j in range(len(t))] if whole else [(t[j], spread[j]) for j in range(len(t))]


def judge(got, want, slack):
    """The error as a multiple of what the gate allows at K = 1: at most K passes; None for an answer of the wrong kind."""
    if isinstance(want, int):
        return 0.0 if got in slack else None
    if want.nan():
        return 0.0 if math.isnan(got) else None
    if math.isnan(got):
        return None
    if want.inf() or math.isinf(float(want)):
        return 0.0 if got == float(want) else None
    if math.isinf(got):
        return None
    return float(abs(M(got) - want) / (ulp(want) + slack))


def measure(job):
    index, data, got = job
    width = len(got) // len(data)
    worst, at, bad = 0.0, None, []
    for r, row in enumerate(data):
        want = truth(index, row)
        assert len(want) == width, (CASES[index][0], len(want), width)
        for j, (t, s) in enumerate(want):
            e = judge(got[r * width + j], t, s)
            if e is None or e > K:
                bad.append((row, j, got[r * width + j], t if isinstance(t, int) else float(t), e))
            if e is not None and e > worst:
                worst, at = e, (row, j)
    return index, len(data), worst, at, bad


def outputs(index):
    call = CASES[index][1]
    if "khanij_principal_stresses(&s, o)" in call:
        return 3
    return 1 + max(k for k in range(12) if "o[%d]" % k in call)


def call_probe(command, jobs):
    """One run of the probe over every (case, rows): its raw output."""
    feed = b"".join(struct.pack("<QQ", i, len(d)) + b"".join(struct.pack("<%dd" % len(r), *r) for r in d) for i, d in jobs)
    out = subprocess.run(command, input=feed, stdout=subprocess.PIPE, check=True).stdout
    want = 8 * sum(len(d) * outputs(i) for i, d in jobs)
    if len(out) != want:
        raise SystemExit("truth.py: the probe wrote %d bytes, not %d" % (len(out), want))
    return out


HEAD = '''# Generated by scripts/oracle/truth.py --probe from scripts/oracle/TABLE.py; do not edit.
#
# Reads records from standard input, (case, rows, rows x inputs) as 8-byte words, and writes every output as a binary64.

# The value beside a code: NaN and an error go together, or the answer is one that no test accepts.
fn ok(e, x: f64): f64 {
    if (e == 0 && x == x) { return x; }
    if (e != 0 && x != x) { return x; }
    return -987654321.0;
}

'''


def fold(line):
    """A line of Cyrius in pieces of at most 120 characters, cut after a comma, a semicolon or a brace outside strings."""
    pieces = []
    while len(line) > 120:
        cut = max(i for i in range(9, 121) if line[i - 1] == " " and line[i - 2] in ",;{}" and line[:i].count('"') % 2 == 0)
        pieces.append(line[:cut].rstrip())
        line = " " * (4 + 2 * (pieces[-1].count("(") - pieces[-1].count(")"))) + line[cut:]
    return "\n".join(pieces + [line])


def probe_text():
    text = [HEAD.replace("TABLE", os.environ["KHANIJ_CASES"])]
    for i, (name, call, specs, _) in enumerate(CASES):
        text.append("# %s\nfn _case_%d(a: *f64, o: *f64): i64 {\n    %s\n    return 0;\n}\n\n" % (name, i, call))
    text.append("const CASES = %d;\n\n# How many arguments case c has.\nfn case_inputs(c): i64 {\n" % len(CASES))
    text += ["    if (c == %d) { return %d; }\n" % (i, len(c[2])) for i, c in enumerate(CASES)]
    text.append("    return 0;\n}\n\n# How many numbers it gives.\nfn case_outputs(c): i64 {\n")
    text += ["    if (c == %d) { return %d; }\n" % (i, outputs(i)) for i in range(len(CASES))]
    text.append("    return 0;\n}\n\n# Its name.\nfn case_name(c): cstring {\n")
    text += ['    if (c == %d) { return "%s"; }\n' % (i, c[0]) for i, c in enumerate(CASES)]
    text.append("    return 0;\n}\n\n# The greatest value of an input that is a whole number, and -1 for the others.\nfn case_whole(c, input): i64 {\n")
    for i, c in enumerate(CASES):
        text += ["    if (c == %d && input == %d) { return %d; }\n" % (i, k, max(s[1])) for k, s in enumerate(c[2]) if s[0] == "pick" and all(isinstance(v, int) for v in s[1])]
    text.append("    return 0 - 1;\n}\n\n# Runs it on the arguments at a, with the answers to o.\nfn case_run(c, a: *f64, o: *f64): i64 {\n")
    text += ["    if (c == %d) { return _case_%d(a, o); }\n" % (i, i) for i in range(len(CASES))]
    text.append("    return 0;\n}\n")
    return "\n".join(fold(l) for l in "".join(text).split("\n"))


def bounds(t, s):
    """The least and the greatest binary64 within the limit of (T, S), or of an integer or a value that is not finite, itself twice."""
    if isinstance(t, int) or t.nan() or t.inf() or math.isinf(float(t)):
        return float(t), float(t)
    room = (ulp(t) + s) * K
    lo, hi = float(t - room), float(t + room)
    while M(lo) < t - room:
        lo = math.nextafter(lo, math.inf)
    while t + room < M(hi):
        hi = math.nextafter(hi, -math.inf)
    return lo, hi


GOLDEN_HEAD = """# Generated by scripts/oracle/truth.py --golden from scripts/oracle/TABLE.py; do not edit.
#
# Rows of the truth gate for the suites, as the bits of binary64s: the case, its inputs, then for each output the least
# and the greatest answer within the limit of the exact one (ADR 002). An answer that is no number has it twice.
"""


def golden_rows(index):
    """Up to 4 rows of a case, those whose class half an ulp of an input would change left out."""
    keep = []
    for row in rows(index, 40):
        want = truth(index, row)
        if isinstance(want[0][0], int) and any(len(a) > 1 for _, a in want):
            continue
        keep.append((index, row, [bounds(t, s) for t, s in want]))
        if len(keep) == (4 if len(CASES[index][2]) > 1 else 8):
            break
    return keep


def golden_text(workers):
    word = lambda x: "0x%016X" % struct.unpack("<Q", struct.pack("<d", x))[0]
    with multiprocessing.Pool(workers) as pool:
        table = [r for part in pool.map(golden_rows, range(len(CASES)), 1) for r in part]
    lines, words = [], 0
    for index, row, ends in table:
        w = ["%d" % index] + [word(x) for x in row] + [word(x) for e in ends for x in e]
        words += len(w)
        lines.append(",\n    ".join(", ".join(w[k:k + 5]) for k in range(0, len(w), 5)))
    return GOLDEN_HEAD.replace("TABLE", os.environ["KHANIJ_CASES"]) + "const GOLDEN_ROWS = %d;\nconst GOLDEN_WORDS = %d;\nvar golden: i64[%d] = {\n" % (len(table), words, words) + "".join("    " + l + ",\n" for l in lines)[:-2] + "};\n"


def write_or_check(path, text, check):
    path = pathlib.Path(path)
    if check:
        same = path.exists() and path.read_text() == text
        print("truth.py: %s is %s" % (path, "current" if same else "NOT current"))
        return 0 if same else 1
    path.write_text(text)
    print("truth.py: %d cases to %s" % (len(CASES), path))
    return 0


def register(path, command):
    """Holds each row of ADR 003 that names a case, `case` [output] | `arguments` | Rust's value | khanij's | why, to the probe's answer and to
    the exact one."""
    names = {c[0]: i for i, c in enumerate(CASES)}
    found = re.findall(r"(?m)^\| `([^`]+)`(?: \[(\d)\])? \| `([-+0-9., e]+)` \| [^|]+ \| ([^|]+) \| [^|]+ \|$", pathlib.Path(path).read_text())
    rows = [(n, int(k or 0), tuple(float(x) for x in a.split(",")), v) for n, k, a, v in found if n in names]
    wrong = 0
    for name, k, row, said in rows:
        i = names[name]
        got = struct.unpack("<%dd" % outputs(i), call_probe(command, [(i, [row])]))
        text = "NaN" if math.isnan(got[k]) else "∞" if got[k] == math.inf else repr(got[k]).removesuffix(".0")
        e = judge(got[k], *truth(i, row)[k])
        if text != said or e is None or e > K:
            print("truth.py: the register's %s %r says %s; the library gives %s, %s of %d from the exact value" % (name, row, said, text, e, K))
            wrong += 1
    print("truth.py: %d rows of the register, %d wrong" % (len(rows), wrong))
    return 1 if wrong or len(rows) < 50 else 0


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--cases", default="cases", help="the table: cases, the core's, or cases_chemistry, the bridge's")
    p.add_argument("--probe")
    p.add_argument("--golden")
    p.add_argument("--check", action="store_true", help="compare --probe's or --golden's file instead of writing it")
    p.add_argument("--run", nargs="+")
    p.add_argument("--register", help="ADR 003: hold its rows to --run's probe")
    p.add_argument("--same", action="append", default=[], help="another probe command, whose output must be --run's, bit for bit")
    p.add_argument("-n", type=int, default=300)
    p.add_argument("-k", default="")
    p.add_argument("-v", action="store_true")
    p.add_argument("-j", type=int, default=max(1, (os.cpu_count() or 2) // 2))
    p.add_argument("--wide", type=int, default=0, help="decades to add to both ends of the logarithmic ranges")
    a = p.parse_args()
    global WIDER, CASES
    WIDER = a.wide
    os.environ["KHANIJ_CASES"] = a.cases
    CASES = importlib.import_module(a.cases).CASES
    if a.probe:
        return write_or_check(a.probe, probe_text(), a.check)
    if a.golden:
        return write_or_check(a.golden, golden_text(a.j), a.check)
    if a.register:
        return register(a.register, a.run)
    jobs = [(i, rows(i, a.n)) for i, c in enumerate(CASES) if a.k in c[0]]
    out = call_probe(a.run, jobs)
    for other in a.same:
        if call_probe(other.split(), jobs) != out:
            print("truth.py: %s differs from %s" % (other, " ".join(a.run)))
            return 1
    work, at = [], 0
    for i, d in jobs:
        n = len(d) * outputs(i)
        got = struct.unpack_from("<%dd" % n, out, at)
        at += 8 * n
        step = max(1, min(100, len(d)))
        w = outputs(i)
        work += [(i, d[s:s + step], got[s * w:(s + step) * w]) for s in range(0, len(d), step)]
    work.sort(key=lambda w: "intrusion_cooling_time" not in CASES[w[0]][0])         # the dearest first
    done = {}
    with multiprocessing.Pool(a.j) as pool:
        for i, n, worst, where, bad in pool.imap_unordered(measure, work):
            o = done.setdefault(i, [0, 0.0, None, []])
            o[0] += n
            o[3] += bad
            if worst >= o[1]:
                o[1], o[2] = worst, where
    failed = 0
    for i, (n, worst, where, bad) in sorted(done.items()):
        if a.v or bad:
            print("%-34s %6d rows  worst %8.3f of %d%s" % (CASES[i][0], n, worst, K, "  %d FAILED" % len(bad) if bad else ""))
        for row, j, got, want, e in bad[:3]:
            print("    %r -> [%d] %r, not %r%s" % (row, j, got, want, "" if e is None else " (%.3g)" % e))
        failed += bool(bad)
    total = sum(v[0] for v in done.values())
    print("truth.py: %d cases, %d rows, worst %.3f of %d, %s" % (len(done), total, max(v[1] for v in done.values()), K, "%d cases FAILED" % failed if failed else "ok"))
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
