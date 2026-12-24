"""What every numerical function of khanij should return: the exact result of its documented model, on reals of 800 bits.

Written from the documentation of Rust 1.1.1 and the sources it and ADR 003 cite, never from an implementation's output. Each
case is (name, call, inputs, truth):
- call: Cyrius statements that read the inputs a[0], a[1], ... and set the outputs o[0], o[1], ...
- inputs: a sampler for each input, below
- truth: a function of the inputs, as reals, that returns the outputs. NAN for an input the function must refuse.
"""
import math
import random
import struct
from fractions import Fraction

from mp import EULER, INF, M, NAN, PI, asin, atan2, bits, cbrt, cos, e1, erf, erfc, exp, exponent, expm1, floor, fmod, ln, log1p, log10, pi, sin, sqrt, tan
from mp import _as as real

LN2 = ln(2)
R = M("8.31446261815324")               # J/(mol K): SI 2019, exact
G0 = M("9.80665")                       # m/s2: CGPM 1901, exact
YEAR = M(31557600)                      # s: 365.25 d
RAD = PI / 180
ZERO_C = M("273.15")
HALF, ONE = M("0.5"), M(1)


# -- inputs ----------------------------------------------------------------------------------------------------------------
def log(lo, hi, *extra):
    """10^u for u uniform over [log10 lo, log10 hi], then the values listed."""
    return ("log", math.log10(lo), math.log10(hi), extra)


def lin(lo, hi, *extra):
    return ("lin", lo, hi, extra)


def dec(lo, hi, digits, *extra):
    """Decimals of that many places, the numbers people type."""
    return ("dec", lo, hi, digits, extra)


def signed(lo, hi, *extra):
    return ("signed", math.log10(lo), math.log10(hi), extra)


def pick(*values):
    """An integer or exact input, which has no spread."""
    return ("pick", values)


# The ends of binary64 beside each other: an infinite input has its limit whatever the size of the others
EXTREMES = pick(0.0, 5e-324, 1e-300, 0.05, 1.0, 1e10, 1e300, 1e307, 1.7976931348623157e308, math.inf, math.inf)
PARTS = pick(0.0, 5e-324, 1e-300, 0.05, 0.5, 1.0)


CASES = []


def case(name, call, inputs, truth):
    CASES.append((name, call, inputs, truth))


def one(fn, inputs, truth, name=None):
    """A function of plain f64 that returns one f64."""
    args = ", ".join("f64_to(a[%d])" % i if s[0] == "pick" and s[1] and isinstance(s[1][0], int) else "a[%d]" % i for i, s in enumerate(inputs))
    case(name or fn, "o[0] = khanij_%s(%s);" % (fn, args), inputs, truth)


def coded(fn, inputs, truth):
    """The same for one that returns (code, f64)."""
    args = ", ".join("f64_to(a[%d])" % i if s[0] == "pick" and s[1] and isinstance(s[1][0], int) else "a[%d]" % i for i, s in enumerate(inputs))
    case(fn, "var e, x = khanij_%s(%s); o[0] = ok(e, x);" % (fn, args), inputs, truth)


def kind(fn, inputs, truth):
    """The same for one that returns an integer: the truth is a Python int, and is compared exactly."""
    args = ", ".join("f64_to(a[%d])" % i if s[0] == "pick" and s[1] and isinstance(s[1][0], int) else "a[%d]" % i for i, s in enumerate(inputs))
    case(fn, "o[0] = f64_from(khanij_%s(%s));" % (fn, args), inputs, truth)


def listed(name, rows, body, truth):
    """A case of rows that no sampler would draw, such as those a step beside a border: its one input is the row's number, r[0], r[1], ... in the
    body are the row's doubles, and the truth takes them. They have no spread."""
    word = lambda v: struct.unpack("<Q", struct.pack("<d", v))[0]
    at = "".join("    if (k == %d) {%s }\n" % (k, "".join(" bits[%d] = 0x%016X;" % (i, word(v)) for i, v in enumerate(row))) for k, row in enumerate(rows))
    call = "var bits: i64[%d]; var r: *f64 = &bits; var k = f64_to(a[0]);\n%s    %s" % (len(rows[0]), at, body)
    case(name, call, [pick(*range(len(rows)))], lambda k: truth(*[M(v) for v in rows[int(k)]]))


def beside(t, steps):
    """The double nearest the real t, that many doubles on."""
    x = float(t)
    for _ in range(abs(steps)):
        x = math.nextafter(x, math.inf if steps > 0 else -math.inf)
    return x


def clamp(x, lo, hi):
    return real(lo) if x < lo else real(hi) if x > hi else x


def when(ok, f):
    return f() if ok else NAN


def erfinv(y):
    """erf^-1 on (0, 1): Newton on erf, or on erfc past 1/2, from a double's worth of Winitzki."""
    f = float(y)
    c = ONE - y
    lg = float(ln((ONE - y) * (ONE + y)))
    b = 2 / (math.pi * 0.147) + lg / 2
    x = M(math.sqrt(math.sqrt(b * b - lg / 0.147) - b)) if f > 1e-8 else y * sqrt(PI) / 2
    for _ in range(14):
        d = (erf(x) - y) if f < 0.5 else (c - erfc(x))
        s = d / (2 / sqrt(PI) * exp(-(x * x)))
        x = x - s
        if abs(s) < abs(x) * M(2.0 ** -600):
            break
    return x


# -- dating ----------------------------------------------------------------------------------------------------------------
# Steiger & Jaeger 1977 (U, K); Villa et al. 2015 (Rb) and 2020 (Sm), IUPAC-IUGS; Soderlund et al. 2004 (Lu); Kondev et al. 2021, NUBASE2020 (C-14, 5700 a)
LAMBDA = [M("1.55125e-10"), M("9.8485e-10"), M("5.543e-10"), M("1.3972e-11"), LN2 / 5700, M("6.524e-12"), M("1.867e-11")]
BRANCH = [ONE, ONE, M("0.581") / M("5.543"), ONE, ONE, ONE, ONE]
SYSTEMS = pick(0, 1, 2, 3, 4, 5, 6, 7, -1)              # the last two are none
positive = lambda *v: all(x > 0 and not x.inf() for x in v)
is_ratio = lambda r: r >= 0 and not r.inf()             # of two amounts that were measured


def of_system(table):
    return lambda s: table[int(s)] if 0 <= s <= 6 else NAN


def age_of_ratio(s, r):
    return when(0 <= s <= 6 and is_ratio(r), lambda: log1p(r / BRANCH[int(s)]) / LAMBDA[int(s)])


one("parent_remaining", [log(1e-13, 1e-3, 0.0), log(1, 1e11, 0.0)],
    lambda l, t: when(l >= 0 and t >= 0 and not (l * t).nan(), lambda: exp(-l * t)))
coded("age_from_ratio", [log(1e-13, 1e-3, 0.0, -1.0), log(1e-17, 1e6, 0.0, -0.5)], lambda l, r: when(positive(l) and is_ratio(r), lambda: log1p(r) / l))
one("half_life", [log(1e-13, 1e-3, 0.0, -0.0)], lambda l: when(l >= 0, lambda: LN2 / abs(l)))
one("decay_constant", [log(1, 1e12, 0.0, -0.0)], lambda t: when(t >= 0, lambda: LN2 / abs(t)))
one("isotope_decay_constant", [SYSTEMS], of_system(LAMBDA))
one("isotope_half_life_years", [SYSTEMS], of_system([LN2 / l for l in LAMBDA]))
one("isotope_branching_fraction", [SYSTEMS], of_system(BRANCH))
coded("isotope_age", [SYSTEMS, log(1e-17, 1e6, 0.0, -1.0, 1e300, 1.5e308)], age_of_ratio)
coded("c14_age", [lin(0.0001, 1, 1.0, 0.0, 1.5, -0.1, 0.5, 0.9999999)], lambda f: when(0 < f <= 1, lambda: -ln(f) * 5700 / LN2))
coded("c14_conventional_age", [lin(0.0001, 1, 1.0, 0.0, 1.5, -0.1, 0.5, 0.9999999)], lambda f: when(0 < f <= 1, lambda: -ln(f) * 8033))
one("c14_fraction_remaining", [log(1, 1e6, 0.0, 5700.0, 11400.0)], lambda t: when(t >= 0, lambda: exp(-t * LN2 / 5700)))


def isochron_line(s, x, y):
    """The age and the initial ratio of the least-squares line through the points, whose sums are exact: with r and q the spreads of the exponents,
    no term of any lies further than 2r + q + 3 significands below another."""
    if not 0 <= s <= 6 or not all(is_ratio(v) for v in x + y):
        return NAN, NAN
    e = [[exponent(v) for v in w if not v.zero()] or [0] for w in (x, y)]
    with bits(2 * (max(e[0]) - min(e[0])) + max(e[1]) - min(e[1]) + 300):
        n, sx, sy = len(x), sum(x, M(0)), sum(y, M(0))
        sxx, sxy = sum((p * p for p in x), M(0)), sum((p * q for p, q in zip(x, y)), M(0))
        d, up = n * sxx - sx * sx, n * sxy - sx * sy
        if not d > 0 or up < 0:         # one x for all; a negative slope is no age
            return NAN, NAN
        slope, initial = up / d, (sxx * sy - sx * sxy) / d
    return age_of_ratio(s, slope), initial


ISOCHRON = """var p: f64[10];
    for (var i = 0; i < %d; i = i + 1) { p[2 * i] = a[1 + i]; p[2 * i + 1] = a[%d + i]; }
    var e, t, b = khanij_isochron_age(f64_to(a[0]), &p, %d); o[0] = ok(e, t); o[1] = ok(e, b);"""


def isochron(name, systems, x, y):
    n = len(x)
    case("isochron_age" + name, ISOCHRON % (n, 1 + n, n), [systems] + x + y, lambda s, *v: isochron_line(s, list(v[:n]), list(v[n:])))


isochron("", SYSTEMS, [lin(0.01, 1), lin(0.5, 2), lin(1, 4), lin(3, 9)], [lin(0.70, 0.705), lin(0.705, 0.72), lin(0.71, 0.74), lin(0.74, 0.80)])
isochron("/argon", pick(2), [lin(0, 3000), lin(3000, 8000), lin(8000, 14000), lin(14000, 20000)],
         [lin(295.5, 300), lin(300, 330), lin(330, 370), lin(370, 420)])
for some in 2, 3, 5:            # half of these lines fall
    isochron("/%d points" % some, pick(0, 1, 2, 3, 5, 6), [dec(0, 30, 2)] * some, [dec(0.7, 0.8, 4)] * some)
isochron("/spread 1e-7", pick(2, 3, 5), [lin(1, 1 + 1e-7)] * 3, [lin(0.70, 0.71)] * 3)
isochron("/spread 1e-12", pick(2, 3, 5), [lin(1, 1 + 1e-12)] * 4, [lin(0.70, 0.71)] * 4)
isochron("/last bits", pick(3), [lin(1, 1 + 1e-15)] * 3, [lin(1, 1 + 1e-15)] * 3)        # 5 values each: many are level or upright
isochron("/upright", pick(2, 3), [pick(0.5, 0.1, 1e-300, 1e300)] * 3, [lin(0.70, 0.71)] * 3)
# three points with a slope of 0 to the last bit, whatever their x: y - c is k times the difference of the other two x
case("isochron_age/level", """var p: f64[6];
    var x1 = f64_to(a[1]); var x2 = f64_to(a[2]); var x3 = f64_to(a[3]); var k = f64_to(a[4]); var c = f64_to(a[5]);
    p[0] = a[1]; p[2] = a[2]; p[4] = a[3];
    p[1] = f64_from(c + k * (x2 - x3)) / 1024.0; p[3] = f64_from(c + k * (x3 - x1)) / 1024.0; p[5] = f64_from(c + k * (x1 - x2)) / 1024.0;
    var e, t, b = khanij_isochron_age(f64_to(a[0]), &p, 3); o[0] = ok(e, t); o[1] = ok(e, b);""",
     [pick(0, 1, 2, 3, 4, 5, 6), pick(*range(1, 4096, 5)), pick(*range(0, 4096, 7)), pick(*range(2, 4096, 11)), pick(-3, -1, 0, 1, 2, 5), pick(20480, 30001)],
     lambda s, p, q, r, k, c: isochron_line(s, [p, q, r], [(c + k * (q - r)) / 1024, (c + k * (r - p)) / 1024, (c + k * (p - q)) / 1024]))
# 12 points with 5 x and 7 y, since tests/numbers.fcyr has room for 16 inputs
case("isochron_age/12 points", """var p: f64[24];
    for (var i = 0; i < 12; i = i + 1) { p[2 * i] = a[1 + i % 5]; p[2 * i + 1] = a[6 + i % 7]; }
    var e, t, b = khanij_isochron_age(f64_to(a[0]), &p, 12); o[0] = ok(e, t); o[1] = ok(e, b);""",
     [pick(0, 1, 2, 3, 5, 6)] + [dec(0, 30, 2)] * 5 + [dec(0.7, 0.8, 4)] * 7,
     lambda s, *v: isochron_line(s, [v[i % 5] for i in range(12)], [v[5 + i % 7] for i in range(12)]))
# two samples and the same three analyses of each: the slope is 0, though the products summed have more digits than two doubles hold
case("isochron_age/same analyses", """var p: f64[12];
    for (var i = 0; i < 6; i = i + 1) { p[2 * i] = a[1 + i / 3]; p[2 * i + 1] = a[3 + i % 3]; }
    var e, t, b = khanij_isochron_age(f64_to(a[0]), &p, 6); o[0] = ok(e, t); o[1] = ok(e, b);""",
     [pick(0, 1, 2, 3, 4, 5, 6)] + [dec(0.1, 9, 2)] * 2 + [dec(0.7, 0.8, 3)] * 3, lambda s, p, q, *y: isochron_line(s, [p] * 3 + [q] * 3, list(y) * 2))

# -- time scale ------------------------------------------------------------------------------------------------------------
# the ICS International Chronostratigraphic Chart v2026/06, Ma; a boundary belongs to the younger unit
EONS = "4567 4031 2500 538.8 0"
ERAS = "538.8 251.902 66 0"
PERIODS = "538.8 486.85 443.1 419.62 358.86 298.9 251.902 201.4 143.1 66 23.04 2.58 0"
EPOCHS = "66 56 33.9 23.04 5.333 2.58 0.0117 0"


def unit_at(chart):
    ma = [M(x) for x in chart.split()]
    return lambda a: next((k for k in range(len(ma) - 1) if a > ma[k + 1]), len(ma) - 2) if 0 <= a <= ma[0] else -1


for rank, chart in (("eon", EONS), ("era", ERAS), ("period", PERIODS), ("epoch", EPOCHS)):
    top = float(chart.split()[0])
    kind(rank + "_at_age", [lin(0, 1.1 * top, *[float(x) for x in chart.split()])], unit_at(chart))
SPAN = 'var t: KhanijTimeInterval; t.name = "x"; t.start_ma = a[0]; t.end_ma = a[1];'
ENDS = [lin(0, 4600, 201.4, 4567.0), lin(0, 4600, 143.1, 0.0)]
is_span = lambda start, end: start >= end and is_ratio(end)    # it ends at a time, today or before, and not before it starts
case("interval_duration", SPAN + " o[0] = khanij_interval_duration(&t);", ENDS, lambda s, e: when(is_span(s, e), lambda: s - e))
case("interval_contains", SPAN + " o[0] = f64_from(khanij_interval_contains(&t, a[2]));", ENDS + [lin(0, 4600, 0.0)],
     lambda s, e, a: -1 if not is_span(s, e) or not a >= 0 else int(a <= s and (a > e or (e == 0 and a == 0))))

# -- crystallography -------------------------------------------------------------------------------------------------------
CELL = "var c: *KhanijUnitCell = khanij_unit_cell_new(a[0], a[1], a[2], a[3], a[4], a[5]);"
SIDES = [lin(1, 30), lin(1, 30), lin(1, 30)]
ANGLES = [dec(62, 118, 2, 90.0, 60.0), dec(62, 118, 2, 90.0, 90.0000001), dec(62, 118, 2, 90.0, 120.0)]
# Sides and angles that make a cell, a flat one (30, 60 and 90 degrees lie in a plane) or none.
ODD = [dec(1, 30, 1, 0.0, -5.0)] * 3 + [pick(30.0, 60.0, 90.0, 120.0, 150.0, 40.0, 100.0, 180.0, 270.0)] * 3
# Slender cells: a[6] = 0 makes all three angles small, a[3], a[4] and a[5] times 2^-a[7] degrees; 1, 2 or 3 makes that one a[3] times 2^-a[7] degrees and
# both others a[4]/32. The power is taken in two steps, for it may be below the range where the angle, a multiple of 2^-1074, is not.
SLENDER = """var half = f64_to(a[7]) / 2; var y: f64 = (1023 - half) << 52; var z: f64 = (1023 - f64_to(a[7]) + half) << 52;
    var t: f64[3];
    for (var i = 0; i < 3; i = i + 1) { if (a[6] == 0.0) { t[i] = a[3 + i] * y * z; } else { t[i] = a[4] / 32.0; } }
    if (a[6] > 0.0) { t[f64_to(a[6]) - 1] = a[3] * y * z; }
    var c: *KhanijUnitCell = khanij_unit_cell_new(a[0], a[1], a[2], t[0], t[1], t[2]);"""
WHOLE = pick(*range(1000, 3000))
SLIM = [pick(5.0, 5.0, 10.0, 7.3)] * 3 + [WHOLE] * 3 \
    + [pick(0, 1, 2, 3), pick(5, 6, 7, 8, 10, 13, 17, 20, 25, 30, 40, 50, 60, 80, 100, 200, 500, 700, 900, 1000)]
# Angles at the bottom of the range, where the sine of one in radians has lost digits or is 0, and sides so long that the answers are not.
TINY = [pick(1e200, 1e200, 3e199, 7.3e200, 5.0)] * 3 + [WHOLE] * 3 + [pick(0, 0, 0, 1, 2, 3), pick(1000, 1015, 1020, 1025, 1030, 1040, 1050, 1060, 1070, 1074)]


def cosd(t):
    return M(0) if t == 90 else cos(t * pi() / 180)


def in_space(f, outputs=1):
    """f of a cell. No cell, so NANs: a side that is not positive and finite, or angles whose axes lie in a plane or do not meet, where one of 360 less their
    sum and the sums of two less the third is not above 0. The bits make up for what the cosines' differences cancel."""
    def truth(a, b, c, al, be, ga, *rest):
        with bits(2300):                        # exact sums of doubles
            gaps = 360 - (al + be + ga), be + ga - al, al + ga - be, al + be - ga
        if not positive(a, b, c, *gaps):
            return (NAN,) * outputs if outputs > 1 else NAN
        with bits(900 + sum(max(0, 8 - exponent(g)) for g in gaps + (al + be + ga,))):
            return f(a, b, c, al, be, ga, *rest)
    return truth


def slender(f):
    def truth(a, b, c, x, y, w, shape, k, *rest):
        z = M(2) ** -k
        angles = [x * z, y * z, w * z] if shape == 0 else [x * z if shape == i + 1 else y / 32 for i in range(3)]
        return f(a, b, c, *angles, *rest)
    return truth


def metric(al, be, ga):
    x, y, z = cosd(al), cosd(be), cosd(ga)
    return ONE - x * x - y * y - z * z + 2 * x * y * z


def spacing(a, b, c, al, be, ga, h, k, l):
    if h == 0 and k == 0 and l == 0:
        return INF
    x, y, z = cosd(al), cosd(be), cosd(ga)
    p, r, s = h / a, k / b, l / c
    n = p * p * (1 - x * x) + r * r * (1 - y * y) + s * s * (1 - z * z) + 2 * p * r * (x * y - z) + 2 * r * s * (y * z - x) + 2 * p * s * (z * x - y)
    return sqrt(metric(al, be, ga) / n)


def lattice(a, b, c, al, be, ga):
    x, y, z = cosd(al), cosd(be), cosd(ga)
    s = sqrt(1 - z * z)
    return a, b * z, b * s, c * y, c * (x - y * z) / s, c * sqrt(metric(al, be, ga)) / s


def systems(a, b, c, al, be, ga):
    """Cubic, hexagonal, tetragonal, orthorhombic: 1 or 0, where 1e-6 A or degree is no difference; -1 for what is no cell."""
    same = lambda x, y: abs(x - y) < M("1e-6")
    right = same(al, 90) and same(be, 90) and same(ga, 90)
    return (int(same(a, b) and same(b, c) and right), int(same(a, b) and same(al, 90) and same(be, 90) and same(ga, 120)),
            int(same(a, b) and not same(a, c) and right), int(not same(a, b) and not same(b, c) and not same(a, c) and right))


volume = in_space(lambda a, b, c, al, be, ga: a * b * c * sqrt(metric(al, be, ga)))
spacing = in_space(spacing)
lattice = in_space(lattice, 6)
VOLUME = " o[0] = khanij_unit_cell_volume(c);"
SPACING = " o[0] = khanij_d_spacing(c, khanij_miller_index_new(f64_to(a[%d]), f64_to(a[%d]), f64_to(a[%d])));"
PLANE = [pick(1, 0, -1, 2, 3), pick(0, 1, -1, 2, -5), pick(1, 0, 2, -3, 7)]
VIEW = """ var v: KhanijCrystalView; var e = khanij_crystal_view(c, KHANIJ_TRICLINIC, &v);
    o[0] = v.lattice_vectors[0]; o[1] = v.lattice_vectors[3]; o[2] = v.lattice_vectors[4];
    o[3] = v.lattice_vectors[6]; o[4] = v.lattice_vectors[7]; o[5] = v.lattice_vectors[8];
    filled(e, o, 6);"""
case("unit_cell_volume", CELL + VOLUME, SIDES + ANGLES, volume)
case("unit_cell_volume/odd", CELL + VOLUME, ODD, volume)
case("unit_cell_volume/slender", SLENDER + VOLUME, SLIM, slender(volume))
case("unit_cell_volume/tiny", SLENDER + VOLUME, TINY, slender(volume))
case("d_spacing", CELL + SPACING % (6, 7, 8), SIDES + ANGLES + PLANE, spacing)
case("d_spacing/odd", CELL + SPACING % (6, 7, 8), ODD + PLANE, spacing)
case("d_spacing/slender", SLENDER + SPACING % (8, 9, 10), SLIM + [pick(1, 1, 2, -1, 0)] * 3, slender(spacing))
case("d_spacing/tiny", SLENDER + SPACING % (8, 9, 10), TINY + [pick(1, 1, 2, -1, 0)] * 3, slender(spacing))
case("crystal_view", CELL + VIEW, SIDES + ANGLES, lattice)
case("crystal_view/odd", CELL + VIEW, ODD, lattice)
case("crystal_view/slender", SLENDER + VIEW, SLIM, slender(lattice))
case("crystal_view/tiny", SLENDER + VIEW, TINY, slender(lattice))
NEARLY = [pick(5.0, 5.0, 6.0, 5.0000005, 5.000002, 4.0)] * 3 + [pick(90.0, 90.0, 90.0, 90.0000005, 90.000002, 100.0)] * 2 \
    + [pick(90.0, 90.0, 120.0, 120.0, 89.9999995, 120.000002)]
case("unit_cell_systems", CELL + """ o[0] = f64_from(khanij_unit_cell_is_cubic(c)); o[1] = f64_from(khanij_unit_cell_is_hexagonal(c));
    o[2] = f64_from(khanij_unit_cell_is_tetragonal(c)); o[3] = f64_from(khanij_unit_cell_is_orthorhombic(c));""", NEARLY,
     lambda *v: systems(*v) if not volume(*v).nan() else (-1,) * 4)
coded("bragg_angle", [log(0.1, 100, 0.0, 1.0), log(0.1, 100, 1.54, -1.0, 2.0)],
      lambda d, w: when(positive(d, w) and w <= 2 * d, lambda: asin(w / (2 * d)) / RAD))
# sines at the end of the range or below it, whose angle is within it
listed("bragg_angle/faint", [(1e153, 1e-160), (1e10, 1e-311), (3e200, 7e-110), (1.0, 5e-324), (1e300, 1e-20), (2.0 ** 1023, 2.0 ** -40)],
       "var e, x = khanij_bragg_angle(r[0], r[1]); o[0] = ok(e, x);", lambda d, w: asin(w / (2 * d)) / RAD)
one("bragg_wavelength", [log(0.1, 100, 0.0, -3.0), dec(0, 90, 2, 90.0, 30.0, 0.0, 120.0, 90.00000000000001)],
    lambda d, t: when(positive(d) and 0 <= t <= 90, lambda: 2 * d * sin(t * RAD)))

# -- mineral ---------------------------------------------------------------------------------------------------------------
# kgf/mm2. Vickers: Rust 1.1.1's documented table, with fluorite from the Handbook of Mineralogy (174-203) and Broz, Cook & Whitney 2004 (1.9 GPa)
HV = [27, 61, 157, 190, 535, 795, 1120, 1427, 2060, 10000]
# Knoop, gypsum to diamond: Knoop, Peters & Emerson 1939 as listed in Winchell 1945, Table 3, with the middles of 360-493 (apatite) and 710-790 (quartz)
# and the least of 8000-8500 (diamond); corundum's 2000 is Winchell's own, in his text (1700-2200 in his table)
HK = [32, 135, 163, 427, 560, 750, 1250, 2000, 8000]


def between(table, first):
    """Log-linear in the Mohs number between a table's minerals, the first of which has the number `first`; nothing outside them."""
    def truth(m):
        if not first <= m <= 10:
            return NAN
        i = min(int(float(floor(m))) - first, len(table) - 2)
        return table[i] * (M(table[i + 1]) / table[i]) ** (m - first - i)
    return truth


def mohs(hv):
    if not 27 <= hv <= 10000:
        return NAN
    i = next(k for k in range(1, 10) if hv <= HV[k])
    return i + ln(hv / HV[i - 1]) / ln(M(HV[i]) / HV[i - 1])


MOHS = lin(1, 10, *[float(k) for k in range(-1, 13)], 0.5, 0.9999999999999999, 1.9999999999999998, 2.0000000000000004, 9.999999999999998, 10.000000000000002)
one("mohs_to_vickers", [MOHS], between(HV, 1))
one("mohs_to_knoop", [MOHS], between(HK, 2))
coded("mohs_from_vickers", [log(27, 10000, *[float(v) for v in HV], 26.9, 10000.1)], mohs)
kind("mohs_scratches", [MOHS, MOHS], lambda a, b: int(a > b) if 1 <= a <= 10 and 1 <= b <= 10 else -1)

# -- rock ------------------------------------------------------------------------------------------------------------------
def bulk(g, p, f):
    return when(g > 0 and 0 <= p <= 1 and f >= 0, lambda: g * (1 - p) + f * p)


def mixture(a, s, b, t, c, miss, p, f):
    """The third share is what the other two leave, and `miss` too much."""
    u = 1 - s - t + miss
    known = a > 0 and b > 0 and c > 0 and s >= 0 and t >= 0 and u >= 0 and abs(miss) <= M("0.0100000000000003")
    return when(known, lambda: bulk(a * s + b * t + c * u, p, f))


PORES = dec(0, 1, 3, 0.0, 1.0, 1.1, -0.1)
one("bulk_density", [lin(2, 5), PORES, dec(0, 1.2, 3, 0.0)], bulk)
case("bulk_density_from_minerals", """var v: f64[6]; for (var i = 0; i < 5; i = i + 1) { v[i] = a[i]; }
    v[5] = (1.0 - a[1] - a[3]) + a[5]; o[0] = khanij_bulk_density_from_minerals(_khanij_ptr(&v), 3, a[6], a[7]);""",
     [dec(2, 5, 2), lin(0.02, 0.48), dec(2, 5, 2), lin(0.02, 0.48), dec(2, 5, 2), dec(-0.009, 0.009, 3, 0.0, 0.01, -0.01, 0.011, -0.02), PORES,
      dec(0, 1.2, 3)], mixture)
one("porosity_from_density", [dec(1, 5, 2, 0.0), dec(1, 5, 2, 0.0)], lambda b, g: when(g > 0 and 0 <= b <= g, lambda: 1 - b / g))

# -- ore -------------------------------------------------------------------------------------------------------------------
# A deposit filled by hand: its functions refuse what khanij_ore_deposit_init does
DEPOSIT = 'var d: KhanijOreDeposit; d.mineral = "Gold"; d.deposit_type = 0; d.grade = a[0]; d.depth_m = a[1]; d.tonnage = a[2];'
DEP = [dec(0, 1, 4, 0.0, 1.0), log(1, 5000, 50.0, 100.0), log(1, 1e9)]
finite = lambda *v: not any(x.nan() or x.inf() for x in v)
deposit = lambda f: lambda g, z, t, *v: when(0 <= g <= 1 and positive(z, t), lambda: f(g, z, t, *v))
case("ore_deposit_init", """var d: KhanijOreDeposit; d.grade = 0.0; d.depth_m = 0.0; d.tonnage = 0.0;
    var e = khanij_ore_deposit_init(&d, "Gold", f64_to(a[3]), a[0], a[1], a[2]);
    o[0] = d.grade; o[1] = d.depth_m; o[2] = d.tonnage; filled(e, o, 3);""", DEP + [pick(-1, 0, 1, 2, 3, 4, 5, 6)],
     lambda g, z, t, k: (g, z, t) if 0 <= g <= 1 and positive(z, t) and 0 <= k <= 5 else (NAN, NAN, NAN))
case("ore_contained_metal", DEPOSIT + " o[0] = khanij_ore_contained_metal(&d);", DEP, deposit(lambda g, z, t: g * t))
revenue = deposit(lambda g, z, t, p: when(p >= 0, lambda: g * t * p))
case("ore_gross_revenue", DEPOSIT + " o[0] = khanij_ore_gross_revenue(&d, a[3]);", DEP + [log(1, 1e8)], revenue)
case("ore_gross_revenue/ends", DEPOSIT + " o[0] = khanij_ore_gross_revenue(&d, a[3]);", [PARTS, pick(100.0), EXTREMES, EXTREMES], revenue)
case("ore_stripping_ratio", DEPOSIT + " o[0] = khanij_ore_stripping_ratio(&d);", DEP, deposit(lambda g, z, t: clamp(z / 50, 1, INF)))
cutoff = lambda p, c, r: when(p > 0 and c >= 0 and not c.inf() and 0 < r <= 1 and c <= p * r, lambda: c / (p * r))
coded("cutoff_grade", [log(1, 1e8, 0.0), log(0.1, 1e5, 0.0, -1.0), dec(0, 1, 2, 0.0, 1.0, 1.1)], cutoff)
# decimals whose cost is often price x recovery, on one side of it or the other as doubles
case("cutoff_grade/decimals", "var e, x = khanij_cutoff_grade(a[0], a[1], a[2]); o[0] = ok(e, x);",
     [pick(5.0, 10.0, 20.0), dec(1, 9, 0), dec(0.1, 0.9, 1)], cutoff)


def viable(g, t, p, c):
    """Whether g p T (1 - e^-k)/k, k = 1e-4, is above the cost; -1 without an answer."""
    if not (0 <= g <= 1 and t >= 0 and p >= 0 and c >= 0):
        return -1
    x = g * p * t * -expm1(M("-1e-4")) / M("1e-4")
    return -1 if x.nan() or x.inf() and c.inf() else int(x > c)


kind("is_economically_viable", [dec(0, 1, 4), log(1, 1e9, 0.0), log(1, 1e8), log(1, 1e15)], viable)
case("is_economically_viable/ends", "o[0] = f64_from(khanij_is_economically_viable(a[0], a[1], a[2], a[3]));", [PARTS, EXTREMES, EXTREMES, EXTREMES], viable)
# costs of 0.9998 to 1 times the metal's price in place: a power of two times a[3], which a double holds
case("is_economically_viable/break-even", "o[0] = f64_from(khanij_is_economically_viable(a[0] / 16.0, a[1], a[2], a[0] / 16.0 * a[1] * a[2] * a[3]));",
     [pick(1, 8, 16), pick(1024, 65536), pick(1, 4096), dec(0.9998, 1, 6, 0.99995, 0.9999500016666249, 0.9999500016666251, 1.0)],
     lambda g, t, p, k: viable(g / 16, t, p, g / 16 * t * p * k))


def npv(r, c, i, t):
    if not (r >= 0 and c >= 0 and i >= 0 and t > 0) or (i == 0 and t.inf()):
        return NAN
    return (r - c) * t if i == 0 else (r - c) / i if t.inf() else (r - c) * -expm1(-i * t) / i


coded("net_present_value", [log(1, 1e9), log(1, 1e9), dec(0, 0.3, 3, 0.0, 1e-300, -0.01), dec(1, 60, 1, 0.0, math.inf, 1e-10)], npv)


def curve(*v):
    t, g, n, i = v[0:5], v[5:10], v[10], v[11]
    if not (finite(*v[:10]) and all(x >= 0 for x in v[:10])):
        return NAN, NAN, NAN
    lo, hi = min(g, key=float), max(g, key=float)
    if lo == hi and i > 0:                                                     # one grade is one point
        return NAN, NAN, NAN
    cut = lo + (hi - lo) * i / n if i < n else hi
    above = [k for k in range(5) if g[k] >= M(float(cut))]                     # a block counts at the cutoff as the point gives it
    w = sum((t[k] for k in above), M(0))
    return cut, w, sum((t[k] * g[k] for k in above), M(0)) / w                 # no ore has no mean grade: 0/0


CURVE = """var b: f64[10];
    var i = 0;
    while (i < 5) { b[2 * i] = a[i]; b[2 * i + 1] = a[5 + i]; i = i + 1; }
    var e, q, n = khanij_tonnage_grade_curve(&b, 5, f64_to(a[10]));
    if (e != 0 || f64_to(a[11]) >= n) { o[0] = F64_NAN; o[1] = F64_NAN; o[2] = F64_NAN; return 0; }
    var t: *KhanijTonnageGradePoint = _khanij_ptr(q + 24 * f64_to(a[11]));
    o[0] = t.cutoff_grade; o[1] = t.tonnage_above_cutoff; o[2] = t.average_grade_above_cutoff;"""
case("tonnage_grade_curve", CURVE, [log(1, 1e7, 0.0)] * 5 + [lin(0.001, 0.2)] * 5 + [pick(10, 7, 100), pick(0, 1, 2, 3, 4, 5, 6, 7)], curve)
case("tonnage_grade_curve/decimals", CURVE, [log(1, 1e7, 0.0)] * 5 + [dec(0.01, 0.12, 2)] * 5 + [pick(4, 5, 6, 8, 10), pick(1, 2, 3, 4)], curve)

# -- geochemistry ----------------------------------------------------------------------------------------------------------
# CIAAW 2024, as IUPAC's standard or abridged weights
AW = {k: M(v) for k, v in {"Na": "22.98976928", "Mg": "24.305", "Al": "26.9815384", "Si": "28.085", "K": "39.0983", "Ca": "40.078",
                           "Fe": "55.845", "O": "15.999"}.items()}
AL2O3, CAO, NA2O, K2O = 2 * AW["Al"] + 3 * AW["O"], AW["Ca"] + AW["O"], 2 * AW["Na"] + AW["O"], 2 * AW["K"] + AW["O"]
MGO, FEO, FE2O3, SIO2 = AW["Mg"] + AW["O"], AW["Fe"] + AW["O"], 2 * AW["Fe"] + 3 * AW["O"], AW["Si"] + 2 * AW["O"]
PCT = dec(0, 20, 2, 0.0)
OXIDES = [dec(35, 78, 2), dec(0, 3, 2), dec(8, 22, 2), dec(0, 8, 2, 0.0), dec(0, 12, 2, 0.0), dec(0, 1, 2), dec(0, 45, 2, 0.0), PCT,
          dec(0, 8, 2), dec(0, 8, 2), dec(0, 1, 2), dec(0, 4, 2, 102.0, 102.00000000000001)]
OX = "var w: KhanijMajorOxides; " + " ".join("w.%s = a[%d];" % (f, i) for i, f in enumerate("sio2 tio2 al2o3 fe2o3 feo mno mgo cao na2o k2o p2o5 h2o".split()))
amounts = lambda *v: all(x >= 0 for x in v)         # and no NaN
measured = lambda *v: all(0 <= x <= 102 for x in v)         # wt%: no oxide is more than a whole analysis may be with its error
analysis = lambda f: lambda *v: when(measured(*v), lambda: f(*v))


def mg(feo, mgo, fe2o3=M(0)):
    """Molar MgO/(MgO + FeO); 0/0 and inf/inf have no value."""
    m, f = mgo / MGO, feo / FEO + 2 * fe2o3 / FE2O3
    return when(amounts(feo, mgo, fe2o3), lambda: ONE if m.inf() and not f.inf() else m / (m + f))


def asi(al, ca, na, k):
    """Molar Al2O3/(CaO + Na2O + K2O): infinite for alumina without bases, and no value for 0/0."""
    a, d = al / AL2O3, ca / CAO + na / NA2O + k / K2O
    return when(amounts(al, ca, na, k), lambda: INF if a > 0 and d.zero() else a / d)


def shand(al, ca, na, k):
    """Shand 1943: A > CNK peraluminous, A < NK peralkaline, else metaluminous."""
    a, cnk, nk = al / AL2O3, ca / CAO + na / NA2O + k / K2O, na / NA2O + k / K2O
    if not amounts(al, ca, na, k) or a.zero() and cnk.zero() or a.inf() and cnk.inf():
        return -1
    return 0 if a > cnk else 2 if a < nk else 1


# The TAS diagram: Le Maitre et al. 2002, Igneous Rocks, 2nd ed., Figs. 2.14 and 2.15, after Le Bas et al. 1986. Its lines as broken lines
# through the intersections printed in Fig. 2.15, the first and the last piece of each carried on straight. Two points are no printed ones but
# are read from the drawn lines: (61, 13.5), where one ends, and (77, 0), to which the one from (69, 8) to (76.5, 0.5) points. A point on a line
# is taken a hair to the right of it, and on a level line a hair above.
def over(s, a, *points):
    """The sign of a less the height of the broken line at s, exactly: the points are in tenths."""
    k = sum(s >= M(x) / 10 for x, _ in points[1:-1])
    (x0, y0), (x1, y1) = points[k], points[k + 1]
    d = (10 * a - y0) * (x1 - x0) - (10 * s - x0) * (y1 - y0)
    return (d > 0) - (d < 0)


def field(s, a):
    """The field of s % SiO2 and a % alkalis, from 20 % SiO2 on: below that the book sorts carbonatites."""
    if not (s >= 20 and a >= 0):
        return -1
    if s >= 69 if a > 8 else s + a >= 77:
        return 6                                                                                    # rhyolite
    if 45 <= s < 52 and a < 5:
        return 2                                                                                    # basalt
    if s >= 52 and over(s, a, (520, 50), (570, 59), (630, 70), (690, 80)) <= 0:
        return 3 if s < 57 else 4 if s < 63 else 5                                                  # basaltic andesite, andesite, dacite
    if 41 <= s < 45 and a < 3:
        return 1                                                                                    # picrobasalt
    above = over(s, a, (450, 50), (494, 73), (530, 93), (576, 117), (610, 135)) > 0                 # trachybasalt to trachyte are below
    if over(s, a, (525, 140), (576, 117), (630, 70)) >= 0:
        return 11 if above else 10                                                                  # phonolite, trachyte
    if s < 41 or over(s, a, (410, 70), (450, 94), (484, 115), (525, 140)) > 0:
        return 15                                                                                   # foidite
    if s < 45:
        return 12                                                                                   # tephrite
    if over(s, a, (484, 115), (530, 93), (570, 59)) >= 0:
        return 14 if above else 9                                                                   # tephriphonolite, trachyandesite
    if over(s, a, (450, 94), (494, 73), (520, 50)) >= 0:
        return 13 if above else 8                                                                   # phonotephrite, basaltic trachyandesite
    return 12 if above else 7                                                                       # tephrite, trachybasalt


def tas(s, a):
    return field(s, a) if s + a <= 100 else -1


def rock(*v):
    """An analysis without its water, recalculated to 100 %. The high-Mg rocks come first (Le Maitre et al. 2002, section 2.12.2): boninite,
    komatiite and meimechite have no class here, picrite has."""
    d = sum(v[1:11], v[0])
    if not (measured(*v) and positive(d)):
        return -1
    s, ti, mgo, a = (100 * x / d for x in (v[0], v[1], v[6], v[8] + v[9]))
    if s > 52 and mgo > 8 and ti < HALF:
        return -1
    if 30 < s < 52 and mgo > 18 and a < 2 and not ti == 1:
        return -1
    return 0 if 30 < s < 52 and mgo > 12 and a < 3 else field(s, a)


def is_analysis(*v):
    """Yes for twelve amounts that sum to 98 to 102 %, and no for a NaN."""
    return int(measured(*v) and 98 <= sum(v[1:], v[0]) <= 102)


is_analysis.answers_nan = True


def faint(x):
    """x times 2^-1000, as the case's call hands it to the library: exact, but rounded where the product is subnormal."""
    y = x * M(2.0 ** -1000)
    return M(float(y)) if abs(y) < M(2.0 ** -1022) else y


case("oxides_total", OX + " o[0] = khanij_oxides_total(&w);", OXIDES, analysis(lambda *v: sum(v[1:], v[0])))
case("oxides_is_valid", OX + " o[0] = f64_from(khanij_oxides_is_valid(&w));", OXIDES, is_analysis)
case("oxides_is_valid/limits", OX + " o[0] = f64_from(khanij_oxides_is_valid(&w));",        # the other eleven sum to 56
     [dec(41, 47, 2, 42.0, 46.0, 41.99, 46.01, 41.99999999999999, 46.00000000000001)]
     + [pick(float(x)) for x in (1, 15, 3, 8, 1, 8, 11, 3, 2, 1, 3)], is_analysis)
case("oxides_total_alkali", OX + " o[0] = khanij_oxides_total_alkali(&w);", OXIDES, analysis(lambda *v: v[8] + v[9]))
case("oxides_mg_number", OX + " o[0] = khanij_oxides_mg_number(&w);", OXIDES, analysis(lambda *v: mg(v[4], v[6])))
case("oxides_mg_number_total_iron", OX + " o[0] = khanij_oxides_mg_number_total_iron(&w);", OXIDES, analysis(lambda *v: mg(v[4], v[6], v[3])))
case("oxides_mg_number_total_iron/alone", """var w: f64[12]; for (var i = 0; i < 12; i = i + 1) { w[i] = 0.0; }
    w[3] = a[0]; w[4] = a[1]; w[6] = a[2]; o[0] = khanij_oxides_mg_number_total_iron(_khanij_ptr(&w));""",
     [dec(0, 8, 2, 0.0), dec(0, 12, 2, 0.0), dec(0, 45, 2, 0.0)], analysis(lambda f3, f, m: mg(f, m, f3)))
case("oxides_asi", OX + " o[0] = khanij_oxides_asi(&w);", OXIDES, analysis(lambda *v: asi(v[2], v[7], v[8], v[9])))
case("oxides_shand", OX + " o[0] = f64_from(khanij_oxides_shand(&w));", OXIDES, lambda *v: shand(v[2], v[7], v[8], v[9]) if measured(*v) else -1)
case("oxides_tas", OX + " o[0] = f64_from(khanij_oxides_tas(&w));", OXIDES, rock)
case("oxides_tas/magnesia", OX + " o[0] = f64_from(khanij_oxides_tas(&w));",
     [dec(28, 58, 1), dec(0, 1.5, 1), dec(2, 15, 0), dec(0, 3, 0), dec(5, 11, 0), pick(0.0), dec(5, 32, 0),
      dec(5, 11, 0), dec(0, 3, 1), dec(0, 1, 1), pick(0.0), dec(0, 9, 1)], rock)
# the same times 2^-1000: two in five of its rows from all of binary64 have no oxide over 102 %, and without the factor one in a hundred
case("oxides_tas/faint", OX.replace("];", "] * s;").replace("Oxides;", "Oxides; var s: f64 = 0x0170000000000000;") + " o[0] = f64_from(khanij_oxides_tas(&w));",
     OXIDES[:11] + [dec(0, 4, 2)], lambda *v: rock(*map(faint, v)))
one("mg_number", [dec(0, 15, 2, 0.0), dec(0, 45, 2, 0.0)], mg)
one("mg_number", [EXTREMES, EXTREMES], mg, "mg_number/ends")
one("alumina_saturation_index", [dec(8, 22, 2, 0.0), PCT, dec(0, 8, 2, 0.0), dec(0, 8, 2, 0.0)], asi)
one("alumina_saturation_index", [EXTREMES] * 4, asi, "alumina_saturation_index/ends")
one("alkalinity_index", [dec(8, 22, 2, 0.0), dec(0, 8, 2, 0.0), dec(0, 8, 2, 0.0)], lambda al, na, k: asi(al, M(0), na, k))
kind("classify_asi", [dec(0, 2, 2, 1.0, 1.0000000000000002, 0.0, 5e-324)], lambda x: -1 if not x >= 0 else int(x <= 1))
kind("classify_shand", [dec(2, 22, 2, 0.0), dec(0, 20, 2, 0.0), dec(0, 8, 2, 0.0), dec(0, 8, 2, 0.0)], shand)
case("classify_shand/ends", "o[0] = f64_from(khanij_classify_shand(a[0], a[1], a[2], a[3]));", [EXTREMES] * 4, shand)
TAS = [dec(18, 101, 1, 20.0, 41.0, 45.0, 48.4, 49.4, 52.0, 52.5, 53.0, 57.0, 57.6, 61.0, 63.0, 69.0, 77.0, 100.0),
       dec(0, 20, 1, 0.0, 3.0, 5.0, 5.9, 7.0, 7.3, 8.0, 9.3, 9.4, 11.5, 11.7, 13.5, 14.0)]
kind("classify_tas", TAS, tas)
kind("try_classify_tas", [dec(40, 78, 1), dec(0, 18, 1)], tas)
case("classify_tas/open", "o[0] = f64_from(khanij_classify_tas(a[0], a[1]));", [lin(19, 101), lin(0, 85)], tas)


def rayleigh(c, f, d):
    """C0 F^(D - 1). The power is above 0 for a finite D, however small, and so an infinite C0 stays."""
    return when(0 < f <= 1 and c >= 0 and d >= 0, lambda: c if c.inf() and not d.inf() else c * f ** (d - 1))


coded("fractional_crystallization", [log(1e-3, 1e4), lin(0, 1, 1.0, 1e-9), log(1e-4, 100, 0.0, 1.0)], rayleigh)
case("fractional_crystallization/ends", "var e, x = khanij_fractional_crystallization(a[0], a[1], a[2]); o[0] = ok(e, x);", [EXTREMES, PARTS, EXTREMES], rayleigh)

# -- soil ------------------------------------------------------------------------------------------------------------------
soil_shares = lambda *v: all(0 <= x <= 1 for x in v)
one("cation_exchange_capacity", [dec(0, 1, 2, -0.1, 1.1), dec(0, 1, 3, -0.01, 1.5)], lambda c, o: when(soil_shares(c, o), lambda: 50 * c + 200 * o))
# Rawls, Brakensiek & Saxton 1982, mm/h, in the enum's order (no silt class: silt loam's)
KSAT = "210 61.1 25.9 13.2 6.8 6.8 4.3 2.3 1.5 1.2 0.9 0.6".split()
# USDA-NRCS, National Engineering Handbook 652 (1997), Table 2-1: the middle of each range, mm of water per m of soil
AWC = "20 70 120 170 200 170 150 200 200 160 160 150".split()
TEXTURES = pick(*range(12), 12, -1)
texture_column = lambda v: lambda t: when(0 <= t < 12, lambda: M(v[int(float(t))]))
one("hydraulic_conductivity", [TEXTURES], texture_column(KSAT))
one("available_water_capacity", [TEXTURES], texture_column(AWC))
# depths in cm down from the surface: one above it, a bottom above its top and a top without end are none
soil_layer = lambda t, b: 0 <= t <= b and not t.inf()
case("soil_horizon_thickness", "var h: KhanijSoilHorizon; h.depth_top_cm = a[0]; h.depth_bottom_cm = a[1]; o[0] = khanij_soil_horizon_thickness(&h);",
     [dec(0, 100, 1, 0.0), dec(0, 300, 1)], lambda t, b: when(soil_layer(t, b), lambda: b - t))
case("soil_profile_depth", """var h: f64[21];
    var p: KhanijSoilProfile; p.horizons = vec_new();
    var i = 0;
    while (i < 3) { h[7 * i + 1] = a[i]; h[7 * i + 2] = a[3 + i]; vec_push(p.horizons, &h + 56 * i); i = i + 1; }
    o[0] = khanij_soil_profile_depth(&p);""",
     [dec(0, 30, 1, 0.0), dec(20, 60, 1), dec(40, 100, 1), dec(10, 60, 1), dec(40, 100, 1), dec(90, 300, 1)],
     lambda *v: when(all(soil_layer(v[i], v[3 + i]) for i in range(3)), lambda: max(v[3:])))
# Soil Survey Manual 2017, Table 3-15, to 0.1 unit: the limits lie halfway between
PH_LIMITS = [M(v) for v in "3.45 4.45 5.05 5.55 6.05 6.55 7.35 7.85 8.45 9.05".split()]
limits_passed = lambda limits, x: sum(int(x >= v) for v in limits)
kind("classify_ph", [dec(-1, 12, 2, 5.0, 5.1, 7.3)], lambda p: limits_passed(PH_LIMITS, p))

# -- glaciology ------------------------------------------------------------------------------------------------------------
possible = lambda *c: all(t >= -ZERO_C for t in c)         # degrees Celsius at or above absolute zero
TEMP_ICE = dec(-60, 0, 2, -10.0, -9.99, 0.0, -10.000000000000002, 0.01, 20.0, -273.15, -273.16)


def glen(t, more=M(0)):
    """The rate factor times e^more. Ice is no warmer than its melting point, from which t is measured.

    One exponential, not a product: the factor is e^(-3e17) at -273.15, which is 0 to MPFR, and a stress makes up for any size."""
    if not (possible(t) and t <= 0):
        return NAN
    return M("3.5e-25") * exp(more - (M(60000) if t <= -10 else M(115000)) / R * (1 / (t + ZERO_C) - 1 / M("263.15")))


def creep(s, t, n):
    """The flow law for one component of the stress: A |s|^(n-1) s."""
    if not n > 0:
        return NAN
    rate = glen(t, n * ln(abs(s)) if abs(s) != 1 else M(0))                 # 1 to any power is 1
    return rate if s >= 0 else -rate


def surface(s, h, t):
    """Half the rate factor times (rho g sin s)^3 h^4: the slope's sign, and no answer for endless ice on level ground."""
    if not (h >= 0 and abs(s) <= M(UPRIGHT)):
        return NAN
    speed = YEAR / 2 * glen(t, 3 * ln(917 * G0 * sin(abs(s))) + 4 * ln(h))
    return speed if s >= 0 else -speed


one("glen_rate_factor", [TEMP_ICE], glen)
one("glen_flow_law", [signed(1e3, 1e6, 0.0), TEMP_ICE, dec(1, 5, 1, 3.0)], creep)
# At absolute zero, where a factor of e^(-3e17) and a power as large the other way decide it between them.
one("glen_flow_law", [signed(1e200, 1e308), pick(-273.15), log(1e14, 1e17)], creep, "glen_flow_law/cold")
one("basal_sliding_velocity", [signed(1e3, 1e6, 0.0), log(1e3, 1e7, 0.0, -5.0)],
    lambda s, n: when(n >= 0, lambda: M("1e-15") * s * s * s / (n + 0)))    # n + 0, since a pressure of 0 has no sign
one("mass_balance", [dec(0, 5, 2), dec(0, 5, 2)], lambda a, b: when(a >= 0 and b >= 0, lambda: a - b))
one("equilibrium_line_altitude", [dec(0, 8000, 1), dec(0, 8000, 1)], lambda a, b: (a + b) / 2)
one("isostatic_depression", [log(1, 5000)], lambda h: when(h >= 0, lambda: h * 917 / 3300))
RELAX = 4 * PI / (3300 * G0) / YEAR
one("isostatic_relaxation_time", [log(1e18, 1e24), log(1e3, 1e7, 0.0, -1.0)], lambda v, w: when(v >= 0 and w > 0, lambda: RELAX * v / w))
one("isostatic_rebound_time", [log(1e18, 1e24)], lambda v: when(v >= 0, lambda: RELAX * v / 3000000))
UPRIGHT = 1.5707963267948966            # the double at pi/2
one("ice_surface_velocity", [lin(-0.6, 0.6, UPRIGHT, 1.5707963267948968, 2.5, -2.5), log(1, 5000, 0.0), TEMP_ICE],
    surface)

# -- volcanic --------------------------------------------------------------------------------------------------------------
def melt(s, t):
    return when(0 <= s <= 100 and possible(t), lambda: exp(M("-6.4") + M("0.05") * s + 26000 / (t + ZERO_C)))


def runout(h, s):
    if not (h >= 0 and 0 <= s <= 90):
        return NAN
    return h / (tan(s * RAD) + 0) if s < 90 else h * 0


one("magma_viscosity", [dec(35, 80, 1, 0.0, 100.0, 100.1), dec(600, 1400, 0, 1200.0, -273.15, -273.16)], melt)
one("eruption_column_height", [log(1, 1e10, 0.0, -1.0)], lambda q: when(q >= 0, lambda: M("0.236") * q ** M("0.25")))
one("pyroclastic_flow_runout", [log(0.01, 60, 0.0), dec(0, 90, 1, 0.0, 0.01, 0.2, 89.8, 89.99, 90.0, 95.0)], runout)
one("lava_flow_velocity", [dec(0, 90, 1, 90.0, 0.0, 90.1, 200.0), log(1, 1e10, 0.0), log(0.01, 100, 0.0), lin(2000, 3000)],
    lambda s, v, h, d: when(0 <= s <= 90 and v >= 0 and h >= 0 and d >= 0, lambda: d * G0 * h * h * sin(s * RAD) / (3 * v + 0)))

# -- hydrothermal ----------------------------------------------------------------------------------------------------------
TC = dec(0, 900, 1, 300.0, -273.15, -273.16)
TP = dec(150, 500, 0, 300.0, -273.15, -273.16)


def solubility(t, p):
    if not possible(t, p) or (t.inf() and p.inf()):
        return NAN
    return -expm1(-(t - p) / 200) if t > p else M(0)


def near(t, p):
    return when(possible(t, p), lambda: exp(-(t - p) * (t - p) / 1800))


def grade(f, t, p, n, b):
    """The flux counts up to 10 and the grade up to 1: the model's own limits."""
    if not (f >= 0 and 0 <= n <= 1 and 0 <= b <= 1):
        return NAN
    return clamp(b * (1 + near(t, p) * clamp(f * 1000000, 0, 10) * 5 * n), 0, 1)


one("metal_solubility", [lin(100, 900, 300.0, 300.00000000000006, -273.15, -273.16), TP], solubility)
one("precipitation_rate", [TC, TP], near)
one("estimated_ore_grade", [log(1e-12, 1e-3, 0.0, -1e-6), TC, TP, dec(0, 1, 2, 0.0, 1.0, 1.01, -0.1), log(1e-6, 1, 0.0, 1.0, 1.5, -0.1)], grade)

# -- geothermal ------------------------------------------------------------------------------------------------------------
KELVIN = dec(270, 1700, 1)


def geotherm(t, g, z):
    """A line; where it falls below absolute zero there is no temperature."""
    if not (t >= 0 and z >= 0):
        return NAN
    x = t + g * z
    return x if x >= 0 else NAN


one("temperature_at_depth", [dec(250, 320, 2), dec(-0.05, 0.1, 3), log(1, 1e5, 0.0)], geotherm)
coded("heat_flux", [log(0.1, 100, 0.0, -1.0), log(1e-3, 1e12, 0.0, -1.0), KELVIN, KELVIN, log(1, 1e5, 0.0, -10.0)],
      lambda k, a, d, s, z: when(k >= 0 and a >= 0 and d >= 0 and s >= 0 and z > 0, lambda: k * a * (d - s) / z))
coded("rock_thermal_diffusivity", [log(0.1, 100, -1.0), log(100, 1e4, 0.0), log(100, 1e4, -1.0)],
      lambda k, r, c: when(k >= 0 and r > 0 and c > 0, lambda: k / r / c))
one("heat_stored", [log(1, 1e15), log(100, 1e4), dec(-500, 1500, 1)], lambda m, c, t: when(m >= 0 and c >= 0, lambda: m * c * t))
one("lithostatic_pressure", [log(1000, 1e4), lin(1, 25, 9.81, 9.80665, 1.62), log(1, 1e6)],
    lambda r, g, z: when(r >= 0 and g >= 0 and z >= 0, lambda: r * g * z))
one("gibbs_energy", [dec(-1e6, 1e6, 1), KELVIN, dec(-500, 500, 2)], lambda h, t, s: when(t >= 0, lambda: h - t * s))
kind("is_spontaneous", [dec(-1e5, 1e5, 0), dec(270, 1700, 1, 300.0, 1000.0, 298.0), dec(-100, 100, 1)],
     lambda h, t, s: -1 if not t >= 0 or (h - t * s).nan() else int(h < t * s))
coded("volatile_pressure", [log(1e-3, 1e9, 0.0), KELVIN, log(1e-6, 1e6, 0.0)], lambda n, t, v: when(n >= 0 and t >= 0 and v > 0, lambda: n * R * t / v))


def cooling(m, c, a, k, t):
    if not (m >= 0 and c >= 0 and a > 0 and k > 0 and t >= 0):
        return NAN
    if t == 0:
        return m
    z = a / (2 * sqrt(k * t))
    if c.inf():                             # some of the country rock's heat is at the centre at any time after the start
        return c if not (z.inf() or z.nan()) else NAN
    return m * erf(z) + c * erfc(z)


def cooling_time(m, c, x, a, k):
    if not (0 <= c < x < m and a > 0 and k > 0):
        return NAN
    u = erfinv((x - c) / (m - c))
    return a * a / (4 * k * u * u)


def aureole(d, a, m, c):
    """The sheet is -2a < d < 0; past it, d is the distance -d - 2a from the other contact."""
    if not (a >= 0 and m >= 0 and c >= 0) or (a == 0 and d == 0):
        return NAN
    if a == 0 or m < c:                     # a sheet that is colder than the country only cools: no point is ever warmer than the country
        return c
    if -2 * a < d < 0:
        return m
    if d < 0:
        d = -d - 2 * a
    if d.nan() or (d.inf() and a.inf()):
        return NAN
    if d == 0 or a.inf():
        return (m + c) / 2
    if d.inf():
        return m * 0 + c
    with bits(exponent(d) - exponent(a) + 300):                             # the two erfs differ by 1 part in d/a
        u = sqrt(log1p(2 * a / d) / (4 * a * (a + d)))
        f = (erf((2 * a + d) * u) - erf(d * u)) / 2
        return m * f + c * (1 - f)


one("intrusion_cooling", [dec(900, 1600, 1), dec(270, 800, 1), log(0.1, 1e4, 0.0), log(1e-7, 1e-5, 1e-6, -1.0), log(1, 1e15, 0.0, -5.0)], cooling)
coded("intrusion_cooling_time", [dec(900, 1600, 1), dec(270, 500, 1), lin(480, 1000, 1500.0, 300.0), log(0.1, 1e4), log(1e-7, 1e-5, 1e-6)], cooling_time)
AUREOLE = [signed(1e-9, 1e7, 0.0), log(0.1, 1e4, 0.0), dec(900, 1600, 1), dec(270, 800, 1)]
one("contact_aureole_temperature", AUREOLE, aureole)
one("contact_aureole_temperature", [log(1e19, 1e60), log(0.1, 1e4), dec(900, 1600, 1), pick(0.0)], aureole, "contact_aureole_temperature/far")


def facies(t, p):
    if not (possible(t) and p >= 0):
        return -1
    if p > M("1.2") and t > 450:
        return 5
    if p > M("0.6") and t < 500:
        return 4
    if t > 500 and p < M("0.3"):
        return 6
    return 3 if t > 700 else 2 if t > 450 else 1 if t > 200 else 0


kind("classify_facies", [dec(0, 1000, 0, 450.0, 500.0, 700.0, 200.0, -273.15, -273.16), dec(0, 3, 1, 0.3, 0.6, 1.2, -0.1)], facies)
kind("facies_at_depth", [dec(0, 80, 1), dec(5, 60, 0, 25.0, -10.0), dec(-10, 40, 0, -273.15, -273.16), dec(2500, 3300, 0)],
     lambda z, g, s, r: facies(s + g * z, r * G0 * z / 1000000) if z >= 0 and r >= 0 and possible(s) else -1)

# -- weathering ------------------------------------------------------------------------------------------------------------
physical = lambda t, m: when(t >= 0 and 0 <= m <= 1, lambda: clamp(t * m / 50, 0, 1))
chemical = lambda t, r: when(t >= -ZERO_C and r >= 0, lambda: expm1(M("0.07") * clamp(t + 10, 0, 50)) / expm1(M("3.5")) * clamp(r / 2000, 0, 1))
erosion = lambda r, s, v: when(r >= 0 and 0 <= s <= 90 and 0 <= v <= 1, lambda: r * sin(s * RAD) * (1 + v * expm1(-3 * v)))
# a e^x. An a of 0 or without an end stays itself beside every finite x, also where e^x leaves the range of these reals
grown = lambda a, x: a * exp(x) if x.nan() or x.inf() or 0 < a < INF else a
rate_at = lambda p, e, t: when(p >= 0 and t > 0, lambda: grown(p, -e / (R * t)))
decayed = lambda c, k, t: when(c >= 0 and k >= 0 and t >= 0, lambda: grown(c, -(k * t)))
one("physical_weathering_rate", [dec(0, 60, 1, 0.0, -5.0), dec(0, 1, 2, 1.0, 1.5, -0.5)], physical)
one("chemical_weathering_rate", [dec(-30, 50, 1, -10.0, 40.0, -273.15, -273.16), dec(0, 4000, 0, 2000.0, -1.0)], chemical)
one("erosion_rate", [dec(0, 100, 1, 0.0, -1.0), dec(0, 90, 1, 0.0, 90.0, 120.0, -30.0), dec(0, 1, 2, 1.0, 1.5, -0.5)], erosion)
KINETICS = [log(1, 1e15, 0.0, -1e6), log(1e3, 2e5, 0.0, -2e5), dec(20, 400, 2, 0.0, -1.0)]
coded("arrhenius_weathering_rate", KINETICS, rate_at)
coded("dissolution_rate", KINETICS, rate_at)
# where e^(-E/RT) and e^(-kt) are below the normal doubles and what they multiply brings the product back
case("arrhenius_weathering_rate/cold", "var e, x = khanij_arrhenius_weathering_rate(a[0], a[1], a[2]); o[0] = ok(e, x);",
     [log(1e10, 1e15), lin(1.5e5, 2.5e5), lin(28, 40)], rate_at)
coded("dissolution_half_life", [log(1e-20, 1, 0.0, -1.0)], lambda k: when(k > 0, lambda: LN2 / k))
one("remaining_mineral_fraction", [log(1e-3, 1e15, 0.0, 1.0), log(1e-18, 1e-3, 0.0), log(1, 1e15, 0.0)], decayed)
one("remaining_mineral_fraction", [log(1, 1e15), lin(0.65, 0.8, 0.735), lin(950, 1050, 1000.0)], decayed, "remaining_mineral_fraction/spent")
# Palandri & Kharaka 2004, neutral mechanism: log10 of the rate at 25 C and the activation energy, J/mol. Of gypsum they say that the data
# do not give an energy, so its rate is known at 25 C alone.
RATES = {"Feldspar": ("-12.41", 38000), "Calcite": ("-5.81", 23500), "Pyrite": ("-4.55", 56900), "Olivine": ("-10.64", 79000),
         "Halite": ("-0.21", 7400), "Gypsum": ("-2.79", None)}


def dissolving(lk, ea):
    k25, warm = M(10) ** M(lk), M("298.15")
    if ea is None:
        return lambda t: k25 if t == M(298.15) else NAN
    return lambda t: when(t > 0, lambda: k25 * exp(-M(ea) / R * (1 / t - 1 / warm)))


for mineral, (lk, ea) in RATES.items():
    case("mineral_weathering_rate/" + mineral, 'var e, x = khanij_mineral_weathering_rate("%s", a[0]); o[0] = ok(e, x);' % mineral,
         [dec(200, 400, 2, 298.15, 0.0)], dissolving(lk, ea))
# A refused state leaves the struct as it was, NaNs, and what reads it gives one.
AIR = """var s: KhanijAtmosphere; s.temperature_k = F64_NAN; s.pressure_pa = F64_NAN; s.humidity_percent = F64_NAN; s.altitude_m = F64_NAN;
    var e = khanij_atmosphere_init(&s, a[0], 101325.0, a[1], 0.0);
   """
SKY = [dec(220, 330, 2, 273.15, 263.15, 313.15, 0.0), dec(0, 100, 0, 0.0, 100.0, 101.0, -1.0)]
swing = lambda h: 20 * (1 - h / 100) + 5
in_air = lambda f: lambda t, h, *v: when(positive(t) and 0 <= h <= 100, lambda: f(t, h, *v))
from_air = {"physical_weathering_from_climate": lambda t, h: physical(swing(h), h / 100),
            "chemical_weathering_from_climate": lambda t, h: chemical(t - ZERO_C, h * 25),
            "freeze_thaw_cycles": lambda t, h: 2 * exp(-(t - ZERO_C) * (t - ZERO_C) / 50) * h / 100,
            "weathering_intensity": lambda t, h: sqrt(physical(swing(h), h / 100) * chemical(t - ZERO_C, h * 25))}
for fn, truth in from_air.items():
    case(fn, AIR + " o[0] = ok(e, khanij_%s(&s));" % fn, SKY, in_air(truth))
case("erosion_from_climate", AIR + " o[0] = khanij_erosion_from_climate(&s, a[2], a[3]);", SKY + [dec(0, 90, 1, 90.0, 120.0), dec(0, 1, 2, 1.0, 1.5)],
     in_air(lambda t, h, s, v: erosion(h * 3 / 5, s, v)))

# -- hydrology -------------------------------------------------------------------------------------------------------------
# Water at 20 C and 0.1 MPa: IAPWS SR6-08(2011) gives 998.2065 kg/m3, 1001.57 uPa s and 1482.3 m/s, IAPWS R1-76(2014) 72.74 mN/m. The presets have
# four or five digits of them.
FRESH = M("998.2"), M("0.0010016"), M("0.07274"), M(1482)
FLUID = """var f: KhanijFluid; f.density = F64_NAN; f.viscosity = F64_NAN; f.surface_tension = F64_NAN; f.speed_of_sound = F64_NAN;
    var e = khanij_fluid_%s(a[0], &f);
    o[0] = ok(e, f.density); o[1] = ok(e, f.viscosity); o[2] = ok(e, f.surface_tension); o[3] = ok(e, f.speed_of_sound);"""
REFUSED = (NAN,) * 4
case("fluid_brine", FLUID % "brine", [dec(0, 0.35, 3, 0.35, 0.0, 0.351, -0.001)],
     lambda s: (FRESH[0] + 700 * s, FRESH[1] * (1 + M("1.5") * s), FRESH[2], FRESH[3]) if 0 <= s <= M(0.35) else REFUSED)
case("fluid_sediment_laden", FLUID % "sediment_laden", [dec(0, 0.6, 3, 0.6, 0.0, 0.601, -0.001)],
     lambda s: (FRESH[0] * (1 - s) + 2650 * s, FRESH[1] * (1 - s / M("0.64")) ** M("-1.6"), FRESH[2], FRESH[3]) if 0 <= s <= M(0.6) else REFUSED)
GRAVITY = lin(1, 25, 9.81, 9.80665, 1.62)
at_least_0 = lambda *v: all(x >= 0 for x in v)               # what cannot be negative
no_infinity = lambda *v: not any(x.inf() for x in v)
one("stokes_settling_velocity", [lin(500, 5000), lin(900, 1100), log(1e-7, 1e-2, 0.0), log(1e-4, 1, 0.0), GRAVITY],
    lambda s, f, d, v, g: when(at_least_0(s, f, d, v, g), lambda: (s - f) * g * d * d / (18 * v)))
reynolds = lambda r, u, d, v: when(at_least_0(r, d) and v > 0, lambda: r * abs(u) * d / v)
coded("grain_reynolds_number", [lin(900, 1100), signed(1e-4, 10, 0.0), log(1e-7, 1), log(1e-4, 1)], reynolds)
kind("flow_regime", [dec(900, 1100, 0), signed(1e-4, 10, 0.0), log(1e-3, 10), pick(0.001, 0.01)],
     lambda r, u, d, v: (lambda n: -1 if n.nan() else 0 if n < 500 else 1 if n < 2000 else 2)(reynolds(r, u, d, v)))
one("buoyancy_force", [lin(900, 1100), GRAVITY, log(1e-15, 1e3)], lambda r, g, v: when(at_least_0(r, g, v), lambda: r * g * v))
one("sediment_drag_force", [lin(900, 1100), signed(1e-4, 100), lin(0.1, 2), log(1e-14, 1)],
    lambda r, v, c, a: when(at_least_0(r, c, a), lambda: r * v * v * c * a / 2))
coded("terminal_velocity", [log(1e-12, 1e3, 0.0), GRAVITY, log(1, 1100), lin(0.1, 2), log(1e-14, 1)],
      lambda m, g, r, c, a: when(at_least_0(m, g) and r > 0 and c > 0 and a > 0, lambda: sqrt(2 * m * g / (r * c * a))))
one("darcy_flow", [log(1e-12, 1), signed(1e-6, 1, 0.0), log(1e-2, 1e8)], lambda k, i, a: when(at_least_0(k, a), lambda: k * i * a))
one("well_function", [log(1e-30, 760, 1.0, 0.0, 1.5, 2.0, 3.0, 5e-324, -1.0, 701.0, 720.0, 740.0, 751.0)], lambda u: e1(u) if u > 0 else INF if u == 0 else NAN)
WELL = [signed(1e-6, 10, 0.0), log(1e-7, 1), log(1e-6, 0.4), log(0.01, 1e5, 0.0, -1.0, 1e-151, 1e-160, 1e-200), log(1, 1e10, 0.0)]


def well(f, limits):
    """Q/(4 pi T) f(u), and `limits` for an argument without an end."""
    def truth(q, t, s, r, z):
        if not (t > 0 and s > 0 and r >= 0):
            return NAN
        if z <= 0 or q == 0:            # no pumping, no drawdown
            return M(0)
        if r == 0:
            return NAN if t.inf() or s.inf() else INF if q > 0 else -INF
        if not no_infinity(q, t, s, r, z):
            return limits(q, t, s, r, z)
        return q / (4 * PI * t) * f(r * r * s / (4 * t * z))
    return truth


def theis_limit(q, t, s, r, z):
    """ln(T)/T goes to 0, W(u) to 0 with a growing u and without end with a falling one."""
    far, late = r.inf() or s.inf(), z.inf()
    if t.inf():
        return NAN if q.inf() or late else M(0)
    if far:
        return NAN if q.inf() or late else M(0)
    return INF if q > 0 else -INF


def jacob_limit(q, t, s, r, z):
    if r.inf() or s.inf():              # past the radius, or as far as it
        return NAN
    if t.inf():
        return NAN if q.inf() or z.inf() else M(0)
    return INF * jacob(r * r * s / (4 * t * z)) * (1 if q > 0 else -1)


jacob = lambda u: when(-EULER - ln(u) >= 0, lambda: -EULER - ln(u))         # W(u)'s first terms: DLMF 6.6.2
one("theis_drawdown", WELL, well(e1, theis_limit))
# where W(u) is below the normal doubles, for a u from 484 to 900, and the pumping rate brings the drawdown back
one("theis_drawdown", [log(1e100, 1e300), pick(0.25), pick(1.0), lin(22, 30), pick(1.0)], well(e1, theis_limit), "theis_drawdown/far")
one("cooper_jacob_drawdown", WELL, well(jacob, jacob_limit))
one("radius_of_influence", [log(1e-7, 1, 0.0), log(1e-6, 0.4), log(1, 1e10, 0.0)],
    lambda t, s, z: when(t > 0 and s > 0, lambda: 2 * exp(-EULER / 2) * sqrt(t * z / s) if z > 0 else M(0)))
GRAIN = log(1e-7, 1, 0.0, 4e-4, 1e-6, -1.0)


def erode(d):
    if not d >= 0:
        return NAN
    d = clamp(d, M("1e-6"), INF)
    m = M("4e-4")
    return 10 * sqrt(d) if d >= m else 10 * sqrt(m) * (m / d) ** M("0.4")


def settle(d):
    rg = M("1.65") * G0
    return INF if d == INF else when(d >= 0, lambda: rg * d * d / (M("1.8e-5") + sqrt(M("0.75") * rg * d * d * d)))


one("hjulstrom_erosion_velocity", [GRAIN], erode)
one("hjulstrom_deposition_velocity", [GRAIN], settle)
kind("transport_regime", [log(1e-7, 1, 0.0, -1.0), log(1e-6, 10, 0.0, -5.0)],
     lambda d, v: -1 if not at_least_0(d, v) or d.inf() and v.inf() else 2 if v >= erode(d) else 1 if v >= settle(d) else 0)
SHEAR = [log(1e-3, 1e3), lin(500, 5000), lin(900, 1100), log(1e-6, 1), GRAVITY]
lies = lambda s, f, d, g: s > f >= 0 and d > 0 and g >= 0         # a grain that lies on the bed
shields = lambda t, s, f, d, g: when(lies(s, f, d, g), lambda: t / ((s - f) * g * d))
soulsby = lambda x: M("0.3") / (1 + M("1.2") * x) - M("0.055") * expm1(M("-0.02") * x)


def mobile(t, s, f, d, g):
    """The critical value for a viscosity of 0.001 Pa s, so that g(s/f - 1)/v^2 is g(s - f)f/0.001^2."""
    a, b = shields(t, s, f, d, g), when(lies(s, f, d, g), lambda: soulsby(d * cbrt(g * (s - f) * f * 1000000)))
    return -1 if t < 0 or a.nan() or b.nan() else int(a > b)


one("shields_parameter", SHEAR, shields)
one("critical_shields_parameter", [log(1e-6, 1), lin(500, 5000), lin(900, 1100), log(1e-7, 1e-4, 1e-6), GRAVITY],
    lambda d, s, f, v, g: when(lies(s, f, d, g) and v > 0, lambda: soulsby(d * cbrt(g * (s / f - 1) / (v * v)))))
kind("is_grain_mobile", SHEAR, mobile)

# -- sediment --------------------------------------------------------------------------------------------------------------
sediment_sizes = lambda *v: all(x >= 0 for x in v)
one("sediment_production", [lin(0, 1, 0.0, 1.0, 1.5), lin(1500, 3300), log(1, 1e12), log(1e-9, 1e-2)],
    lambda w, r, a, d: when(soil_shares(w) and sediment_sizes(r, a, d), lambda: w * r * a * d / 1000))
power_log = lambda x, y: M(0) if y == 0 or x == 1 else y * ln(x)         # of x^y for x >= 0, though the power be past what an M holds
one("transport_capacity", [log(1e-3, 1e5), log(1e-6, 1), log(1e-4, 1), dec(0.5, 3, 1, 1.5, 2.0), dec(0.5, 3, 1, 1.0, 2.0)],
    lambda q, s, k, a, b: when(sediment_sizes(q, s, k), lambda: exp(ln(k) + power_log(q, a) + power_log(s, b)) * YEAR / 1000))


def budget(a, b, c, t, x, y):
    p, s = a + b + c, x + y
    if not sediment_sizes(a, b, c, t, x, y) or p.inf() and t.inf():       # endless sediment on an endless river: no telling what waits
        return (NAN,) * 4
    m = p if p < t else t
    d = m if m < s else s
    return p, d, m - d, p - m


case("compute_budget", """var s: f64[21];
    var k: f64[6];
    s[1] = a[0]; s[8] = a[1]; s[15] = a[2]; k[1] = a[4]; k[4] = a[5];
    var r: KhanijBudget;
    var e = khanij_compute_budget(&s, 3, a[3], &k, 2, &r);
    o[0] = r.total_production; o[1] = r.total_deposition; o[2] = r.total_export; o[3] = r.net_change; filled(e, o, 4);""",
     [dec(0, 1000, 1)] * 3 + [dec(0, 3000, 1, -5.0), dec(0, 1000, 1, -5.0), dec(0, 1000, 1)], budget)
# Vanoni 1975: 0.42 A^-0.125 for square miles, and a mile is 1.609344 km
SQUARE_MILE = M("1.609344") * M("1.609344")
one("sediment_delivery_ratio", [log(1e-6, 1e7, 0.0, -1.0, 2.589988110336, 0.0025)],
    lambda a: when(a >= 0, lambda: clamp(M("0.42") * (a / SQUARE_MILE) ** M("-0.125"), 0, 1) if a > 0 else ONE))
one("denudation_rate", [log(1, 1e10, 0.0, -1.0), log(1, 1e13, 0.0), log(1000, 4000, 0.0)],
    lambda x, a, r: when(x >= 0 and a > 0 and r > 0, lambda: x * 1000000 / (r * a)))

# -- stratigraphy ----------------------------------------------------------------------------------------------------------
SEA = "var c: KhanijSeaLevelCycle; c.amplitude_m = a[0]; c.period_years = a[1];"


def tract(p):
    if p.nan() or p.inf():
        return -1
    p = p - floor(p)
    return 3 if M("0.25") <= p < M("0.75") else 0 if M("0.75") <= p < M("0.875") else 2 if M("0.125") <= p < M("0.25") else 1


# half a range and a length: neither is negative, and what has no range has no tracts
SEAS = [dec(1, 200, 0, 0.0, -50.0), log(1e3, 1e8, 100000.0, 41000.0, -100000.0), signed(1, 1e9, 0.0, 25000.0, -25000.0, 50000.0, 1e8)]
case("sea_level_at", SEA + " o[0] = khanij_sea_level_at(&c, a[2]);", SEAS, lambda a, p, t: when(a >= 0 and p > 0, lambda: a * sin(2 * PI * fmod(t, p) / p)))
kind("classify_systems_tract", [lin(-3, 3, 0.0, 0.125, 0.25, 0.75, 0.875, 1.0, -0.25, -1e-20)], tract)
case("systems_tract_at", SEA + " o[0] = f64_from(khanij_systems_tract_at(&c, a[2]));", SEAS, lambda a, p, t: tract(t / p) if a > 0 and p > 0 else -1)
one("accommodation_space", [dec(-200, 200, 1, math.inf), dec(-500, 500, 1, -math.inf)], lambda a, b: a + b)
one("sediment_supply_ratio", [dec(-500, 500, 1, 0.0), dec(0, 500, 1, 0.0, -5.0)], lambda a, s: when(s >= 0, lambda: a / abs(s)))

# -- texture ---------------------------------------------------------------------------------------------------------------
GRAIN_ENDS = [M(2) ** M(k) for k in (-8, -4, -3, -2, -1, 0, 1, 2, 6, 8)]      # where Udden and Wentworth's classes end, mm
# Folk 1980, p. 42: 4.00 is the last of its class, "over 4.00" the next
SORTING_ENDS = [M(v) for v in "0.35 0.50 0.71 1.00 2.00".split()]
one("phi_to_mm", [dec(-14, 14, 2, 0.0)], lambda p: exp(-p * LN2))
one("mm_to_phi", [log(1e-6, 1e4, 1.0, 1.0000000000000002, 0.0, -1.0)], lambda d: when(d >= 0, lambda: -ln(d) / LN2 if d > 0 else INF))
one("grain_size_phi", [pick(*range(11), 11, -1)], lambda k: when(0 <= k < 11, lambda: M("8 4 3 2 1 0 -1 -2 -6 -8 -inf".split()[int(float(k))])))
kind("classify_grain_size", [log(1e-5, 1e4, 0.0625, 0.5, 2.0, 256.0)], lambda d: limits_passed(GRAIN_ENDS, d) if d >= 0 else -1)
kind("classify_sorting", [dec(0, 6, 2, 0.35, 4.0)], lambda s: limits_passed(SORTING_ENDS, s) + int(s > 4) if s >= 0 else -1)
kind("classify_igneous_texture", [log(1e-3, 100, 1.0, 30.0), pick(0, 1), pick(0, 1)],
     lambda d, p, g: -1 if not d >= 0 else 3 if g > 0 else 2 if p > 0 else 6 if d > 30 else 0 if d > 1 else 1)

# -- tectonics -------------------------------------------------------------------------------------------------------------
POLE = "var p: KhanijEulerPole; p.latitude_deg = 0.0; p.longitude_deg = 0.0; p.omega_deg_per_myr = a[0];"
RADIUS = M("6371.0087714")              # km: GRS 80's mean radius R1 (Moritz 1980)
case("plate_velocity", POLE + " o[0] = khanij_plate_velocity(&p, a[1]);", [signed(1e-3, 10), dec(0, 180, 1, 0.0, 180.0, 90.0, 30.0, 360.0, 200.0)],
     lambda w, d: when(0 <= d <= 180, lambda: w * (RAD * RADIUS) * (M(0) if d == 180 else sin(d * RAD))))
case("plate_max_velocity", POLE + " o[0] = khanij_plate_max_velocity(&p);", [signed(1e-3, 10)], lambda w: w * RAD * RADIUS)
one("full_spreading_rate", [log(0.1, 200, 0.0, -1.0)], lambda h: when(h >= 0, lambda: 2 * h))
# Seton et al. 2020: ultraslow, slow, intermediate, fast and superfast ridges, mm/yr of the full rate
kind("classify_ridge", [dec(0, 250, 1, 0.0, 20.0, 55.0, 75.0, 150.0, 180.0, -1.0)], lambda v: sum(v >= k for k in (20, 55, 75, 180)) if v >= 0 else -1)
case("slab_depth", "var z: KhanijSubductionZone; z.dip_deg = a[0]; z.convergence_rate_mm_yr = 0.0; z.plate_age_ma = 0.0; o[0] = khanij_slab_depth(&z, a[1]);",
     [dec(0, 90, 1, 0.0, 45.0, 90.0, 89.99, 100.0, 200.0, -30.0), log(1, 1000, 0.0, -100.0)],
     lambda d, x: when(0 <= d <= 90 and x >= 0, lambda: M(0) if x == 0 else x * tan(d * RAD) if d < 90 else INF))
one("estimated_slab_dip", [dec(0, 250, 1, 0.0, -10.0)], lambda t: when(t >= 0, lambda: clamp(30 + M("0.3") * t, 0, 80)))
one("ocean_floor_age", [log(1, 1e4, 0.0, -100.0), log(1, 200, 0.0, -1.0)], lambda d, h: when(d >= 0 and h >= 0, lambda: d / h))
one("lithosphere_thickness", [dec(0, 200, 1, 0.0, -1.0)], lambda t: when(t >= 0, lambda: 10 * sqrt(t)))
one("ocean_depth", [dec(0, 200, 1, 0.0, -1.0, 70.0, 70.00000000000001)],
    lambda t: when(t >= 0, lambda: 2500 + 350 * sqrt(t) if t <= 70 else 6400 - 3200 * exp(-t / M("62.8"))))

# -- rock mechanics --------------------------------------------------------------------------------------------------------
# An impossible value of what a function reads is refused: E >= 0, rho > 0, -1 < nu <= 0.5, strengths, gravity, weight, depth and cohesion >= 0, a
# friction angle in 0 to pi/2 and no temperature below absolute zero.
MAT = "var m: KhanijMaterial; m.name = \"x\"; m.youngs_modulus = a[0]; m.poisson_ratio = a[1]; m.density = a[2];"
SOLID = [log(1e8, 1e12, 0.0), dec(0, 0.49, 2, -0.2, 0.499, 0.5, 0.7, 1.5, -1.0), lin(1000, 6000)]
GRAVITY = lin(1, 25, 9.81, 9.80665, 1.62)
TOP = M(1.5707963267948966)             # the double below pi/2
solid = lambda e, n, r: e >= 0 and -1 < n <= HALF and r > 0
vp = lambda e, n, r: when(solid(e, n, r), lambda: sqrt(e * (1 - n) / ((1 + n) * (1 - 2 * n) * r)))
vs = lambda e, n, r: when(solid(e, n, r), lambda: sqrt(e / (2 * (1 + n) * r)))
warm = lambda t: t + ZERO_C >= 0
softer = lambda a, dt: clamp(1 - M(a) * dt, HALF, INF)                         # the model's floor of 1/2 begins at 7692 and 6250 K
case("p_wave_velocity", MAT + " o[0] = khanij_p_wave_velocity(&m);", SOLID, vp)
case("s_wave_velocity", MAT + " o[0] = khanij_s_wave_velocity(&m);", SOLID, vs)
case("vp_vs_ratio", "var m: KhanijMaterial; m.youngs_modulus = F64_NAN; m.density = F64_NAN; m.poisson_ratio = a[0]; o[0] = khanij_vp_vs_ratio(&m);",
     [SOLID[1]], lambda n: when(-1 < n <= HALF, lambda: sqrt(2 * (1 - n) / (1 - 2 * n))))
WARM = [dec(-20, 1500, 1, 6000.0, 7000.0, 8000.0, 12000.0, -273.15, -273.2), dec(-20, 40, 1, -300.0)]
case("p_wave_at_temperature", MAT + " o[0] = khanij_p_wave_at_temperature(&m, a[3], a[4]);", SOLID + WARM,
     lambda e, n, r, t, z: when(warm(t) and warm(z), lambda: vp(e, n, r) * softer("6.5e-5", t - z)))
case("s_wave_at_temperature", MAT + " o[0] = khanij_s_wave_at_temperature(&m, a[3], a[4]);", SOLID + WARM,
     lambda e, n, r, t, z: when(warm(t) and warm(z), lambda: vs(e, n, r) * softer("8e-5", t - z)))
# velocities past the ends of the range at the reference, and within it at the temperature
STIFF = [(1.6e308, 0.0, 2.5e-309, 10000.0, 0.0), (1.7e308, 0.25, 5e-324, 9000.0, 20.0), (1.2e308, 0.0, 1e-309, 9000.0, 0.0),
         (1.7e308, -0.5, 1.3e-309, 8000.0, 0.0), (5e-324, 0.2, 1.7e308, 1e9, -273.15), (5e-324, 0.4, 1.7e308, -273.15, 1e12)]
MADE = "var m: KhanijMaterial; m.name = \"x\"; m.youngs_modulus = r[0]; m.poisson_ratio = r[1]; m.density = r[2];"
listed("p_wave_at_temperature/range", STIFF, MADE + " o[0] = khanij_p_wave_at_temperature(&m, r[3], r[4]);",
       lambda e, n, r, t, z: vp(e, n, r) * softer("6.5e-5", t - z))
listed("s_wave_at_temperature/range", STIFF, MADE + " o[0] = khanij_s_wave_at_temperature(&m, r[3], r[4]);",
       lambda e, n, r, t, z: vs(e, n, r) * softer("8e-5", t - z))


def profile(e, n, r, t, g, z, s, i):
    """Point i of s steps to the depth z, on a geotherm that must not pass below absolute zero anywhere."""
    p, q = vp(e, n, r), vs(e, n, r)
    if p.nan() or q.nan() or t.inf() or g.inf() or z.inf() or z < 0 or not warm(t) or not warm(t + g * z):
        return NAN, NAN, NAN
    x = z * i / s
    return x, p * softer("6.5e-5", g * x), q * softer("8e-5", g * x)


case("velocity_depth_profile", MAT + """ var e, q, n = khanij_velocity_depth_profile(&m, a[3], a[4], a[5], f64_to(a[6]));
    if (e == 0 && n != f64_to(a[6]) + 1) { o[0] = 0.5; return 0; }
    if (e != 0) { e = filled(e, o, 3); return 0; }
    var t: *KhanijVelocityPoint = _khanij_ptr(q + 24 * f64_to(a[7]));
    o[0] = t.depth_km; o[1] = t.vp; o[2] = t.vs;
    e = filled(e, o, 3);""",
     SOLID + [dec(-20, 40, 1, -273.15, -300.0), dec(5, 60, 1, 200.0, 150.0, -30.0, -2.0), dec(1, 100, 1, 100.0, 90.0, 0.0),
              pick(10, 7, 30), pick(0, 1, 2, 3, 5, 7)], profile)


listed("velocity_depth_profile/range", [(e, n, r, 0.0, 100.0, 100.0, 1.0, 1.0) for e, n, r, _, _ in STIFF],
       MADE + """ var e, q, n = khanij_velocity_depth_profile(&m, r[3], r[4], r[5], 1);
    var t: *KhanijVelocityPoint = _khanij_ptr(q + 24);
    o[0] = t.depth_km; o[1] = t.vp; o[2] = t.vs;
    if (n != 2) { o[0] = 0.5; }""", profile)


def poisson(p, s):
    """nu = (R^2 - 2)/(2(R^2 - 1)), above -1 when R^2 > 4/3; 1/2 in the limit of an infinite Vp."""
    return when(p > 0 and s > 0 and not s.inf() and 3 * p * p > 4 * s * s, lambda: HALF if p.inf() else (p * p - 2 * s * s) / (2 * (p * p - s * s)))


coded("poisson_from_velocities", [lin(1000, 9000), lin(500, 5000, 0.0)], poisson)


def speeds():
    """Pairs on the border R^2 = 4/3: Vp the double nearest 2 Vs/sqrt(3), and those beside it."""
    rng = random.Random("poisson")
    rows = [(598606402.0, 518408351.0), (799821658665135.0, 692665874901013.0), (5158.88338531481, 4467.72406684409)]
    for k in range(29):
        s = rng.uniform(500, 5000) if k < 24 else 10.0 ** rng.uniform(-300, 300)
        rows.append((beside(2 * M(s) / sqrt(3), k % 5 - 2), s))
    return rows


listed("poisson_from_velocities/border", speeds(), "var e, x = khanij_poisson_from_velocities(r[0], r[1]); o[0] = ok(e, x);", poisson)
one("elastic_to_p_wave_velocity", [log(1e8, 1e12, 0.0), lin(1000, 6000, 0.0)], lambda e, r: when(e >= 0 and r > 0, lambda: sqrt(M("1.2") * e / r)))
STRESS = "var s: KhanijStress; s.xx = a[0]; s.yy = a[1]; s.zz = a[2]; s.xy = a[3]; s.yz = a[4]; s.zx = a[5];"
TENSOR = [signed(1e4, 1e9, 0.0)] * 6
PHI, COH = lin(0.01, 1.4, 0.5235987755982988, 0.0, 1.5707963267948966, 2.0, 30.0), log(1e3, 1e8, 0.0)
firm = lambda c, f: c >= 0 and 0 <= f <= TOP


def digits(*v):
    """How many bits below the greatest eigenvalue of a tensor of these entries another can lie, if it is not 0: with W bits from the greatest
    entry's first to the last one of any (a half ulp's), the determinant is a whole number of 2^-3W of the greatest cubed."""
    e = [exponent(x) for x in v if not (x.nan() or x.inf() or x.zero())]
    return 3 * (max(e) - min(e) + 56) + 8 if e else 8


def eigen(*v):
    if any(x.nan() or x.inf() for x in v):
        return NAN, NAN, NAN
    d = digits(*v)
    with bits(2 * d + 100):
        return _eigen(d, *v)


def _eigen(room, xx, yy, zz, xy, yz, zx):
    m = (xx + yy + zz) / 3
    a, b, c = xx - m, yy - m, zz - m
    q = (a * a + b * b + c * c) / 6 + (xy * xy + yz * yz + zx * zx) / 3
    if not q > 0:
        return m, m, m
    d = (a * b * c + 2 * xy * yz * zx - a * yz * yz - b * zx * zx - c * xy * xy) / 2
    x = q * q * q - d * d
    t = atan2(sqrt(x) if x > 0 else M(0), d) / 3
    k = 2 * sqrt(q)
    turn = 2 * pi() / 3
    p = m + k * cos(t), m + k * cos(t - turn), m + k * cos(t + turn)
    least = (abs(p[0]) + abs(p[2])) * M(2) ** M(-room - 2)      # one that is not 0 is above this: see digits
    return tuple(M(0) if abs(x) < least else x for x in p)


def safety(*v):
    if not firm(*v[6:]):
        return NAN
    room = digits(*v[:6]) if not any(x.nan() or x.inf() for x in v[:6]) else 0
    with bits(2 * room + 100):
        return _safety(room, *v)


def _safety(room, *v):
    p = eigen(*v[:6])
    c, f = v[6], v[7]
    s1, s3 = -p[2], -p[0]
    m, d = (s1 + s3) / 2, (s1 - s3) / 2
    if abs(m) < d * M(2) ** M(-room - 2):       # exactly 0: 2m is an eigenvalue sum, tr·M − det over products of that size
        m = M(0)
    n = c * cos(f) + m * sin(f)
    return M(0) if n < 0 else n / d if d > 0 else INF if n > 0 else NAN


def wider(xx, yy, zz, xy, yz, zx, c):
    """Whether the greatest less the least principal stress is above 2c, in whole numbers: X = 3S - tr S has the characteristic polynomial x^3 + px + q,
    and the squares of its roots' differences are the roots of y(y + 3p)^2 + 4p^3 + 27q^2, which grows above -3p, where its greatest root lies."""
    with bits(2 * digits(xx, yy, zz, xy, yz, zx, c) + 60):          # exact: of the sixth degree
        tr = xx + yy + zz
        a, b, d, e, f, g = 3 * xx - tr, 3 * yy - tr, 3 * zz - tr, 3 * xy, 3 * yz, 3 * zx
        p = a * b + b * d + d * a - e * e - f * f - g * g
        q = -(a * b * d + 2 * e * f * g - a * f * f - b * g * g - d * e * e)
        y = 36 * c * c
        return y < -3 * p or y * (y + 3 * p) * (y + 3 * p) + 4 * p * p * p + 27 * q * q < 0


def failure(*v):
    """1 below a factor of safety of 1. Only at phi = 0, where sin and cos are whole, can a state lie on the envelope itself: it holds. An angle that is
    nearly 0 moves it off by as little, which takes more bits to see."""
    with bits(5000 if 0 < v[7] < 1e-20 else 0):
        f = safety(*v)
        if f.nan() or f.inf() or not v[7].zero():
            return -1 if f.nan() else int(f < 1)
    return int(wider(*v[:7]))


case("principal_stresses", STRESS + " var e = khanij_principal_stresses(&s, o); e = filled(e, o, 3);", TENSOR, eigen)
case("mohr_coulomb_safety_factor", STRESS + " o[0] = khanij_mohr_coulomb_safety_factor(&s, a[6], a[7]);", TENSOR + [COH, PHI], safety)
PLAIN = [pick(0.0, 0.0, 1e8, -3e6, 123456.789, 2e7)] * 6
case("principal_stresses/exact", STRESS + " var e = khanij_principal_stresses(&s, o); e = filled(e, o, 3);", PLAIN, eigen)
case("mohr_coulomb_safety_factor/exact", STRESS + " o[0] = khanij_mohr_coulomb_safety_factor(&s, a[6], a[7]);", PLAIN + [pick(0.0, 1e6), pick(0.5, 0.6)], safety)
case("mohr_coulomb_failure", STRESS + " o[0] = f64_from(khanij_mohr_coulomb_failure(&s, a[6], a[7]));", TENSOR + [COH, PHI], failure)
HELD = "var s: KhanijStress; s.xx = r[0]; s.yy = r[1]; s.zz = r[2]; s.xy = r[3]; s.yz = r[4]; s.zx = r[5];"


def balanced():
    """States whose greatest and least principal stresses cancel although no shear is 0: Q diag(p, q, -p) Q^T in whole numbers, for two rotations Q
    of rational entries, at several sizes. Every other one has an entry a double on, so that the two no longer cancel to 0."""
    rows = []
    for size, q in ((3, ((1, 2, 2), (2, 1, -2), (2, -2, 1))), (7, ((2, 3, 6), (3, -6, 2), (6, 2, -3)))):
        for k, (p, m) in enumerate(((3, 1), (5, -2), (1000000, 250000), (7, 6.5), (4, 0), (2, 2))):
            e = [sum(q[i][n] * q[j][n] * x for n, x in enumerate((p, m, -p))) for i, j in ((0, 0), (1, 1), (2, 2), (0, 1), (1, 2), (2, 0))]
            for step in (0, 1):
                t = [float(x) for x in e]
                t[(k + size) % 6] = beside(M(t[(k + size) % 6]), step)
                rows.append(tuple(t) + ((float(p * size * size), 0.5) if k % 3 else (0.0, 0.6)))
    # the greatest stress nearly balances both others, or the least one does, and at every scale
    rows += [(-7.409596925949725e-41, 4.028184821279818e-118, 1e8, 1e8, 3.8215e-154, 5e-324, 1.0265e-95, 0.5),
             (2.6333891324301615e54, 1.3122342149390045e-288, -1.7976931348623157e308, -1.7976931348623157e308, -67102256.351596884, 5.1116953102072766e-294,
              8035521.369411507, 1.2878643197645467),
             (1.8917834014389586e160, 1.7976931348623157e308, 4.4895915534274456e275, 9.877701112359812e-193, -3000000.0, 1.7976931348623157e308,
              12932039386.666763, 0.6),
             (0.0, 0.0, 5e-324, 1e8, 0.0, 0.0, 5e7, 0.5), (3.0, 3.0, 3.0 + 2.0 ** -51, 0.0, 1e300, -1e300, 5e299, 0.5)]
    rng = random.Random("both balanced")
    for k in range(24):
        x = rng.choice((-1, 1)) * 10.0 ** rng.uniform(3, 9)
        small = [rng.choice((-1, 1)) * abs(x) * 10.0 ** rng.uniform(*((-9, -2) if k % 2 else (-60, -20))) for _ in range(5)]
        if k % 3:                               # x and -x in one plane, by the shear, and -x or so across it
            rows.append((small[0], small[1], -x + small[2], x, small[3], small[4], abs(x) / 3, 0.5))
        else:                                   # and along the axes
            rows.append((x, -x + small[0], -x + small[1], small[2], small[3], small[4], abs(x) / 3 if k % 2 else 0.0, 0.7))
    return rows


listed("mohr_coulomb_safety_factor/balanced", balanced(), HELD + " o[0] = khanij_mohr_coulomb_safety_factor(&s, r[6], r[7]);", safety)


def apexes():
    """Hydrostatic tension beside the envelope's apex, c = t tan(phi), where the strength changes its sign and the factor of safety goes from 0 to infinity;
    then states that are nearly hydrostatic, whose stresses differ by far less than they are: at the apex, some hundred doubles on, and away from it."""
    rng = random.Random("apex")
    rows = [(1e6, 1e6, 1e6, 0.0, 0.0, 0.0, 309336.2496096232, 0.3), (1e6, 1e6, 1e6, 0.0, 0.0, 0.0, 365028.49483042455, 0.35)]
    for k in range(38):
        t, f = 1e6 * rng.randint(1, 40), 0.05 * rng.randint(2, 29)
        rows.append((t, t, t, 0.0, 0.0, 0.0, beside(M(t) * tan(M(f)), k % 3 - 1), f))
    for k in range(40):
        t, f = 1e6 * rng.randint(1, 40), 0.05 * rng.randint(2, 29)
        s = [rng.choice((-1, 0, 1)) * 10.0 ** rng.uniform(-13, 0) for _ in range(3)]
        d = [rng.choice((-1, 0, 1)) * 2.0 ** -rng.randint(0, 27) if k % 2 else 0.0 for _ in range(2)]
        if k % 4 < 2:
            rows.append((t, t + d[0], t + d[1], s[0], s[1], s[2] or 1e-9, beside(M(t) * tan(M(f)), rng.choice((-300, 300))), f))
        else:
            rows.append((-t, -t + d[0], -t + d[1], s[0], s[1], s[2] or 1e-9, 0.0, 1e-9 * f))
    return rows


listed("mohr_coulomb_safety_factor/apex", apexes(), HELD + " o[0] = khanij_mohr_coulomb_safety_factor(&s, r[6], r[7]);", safety)


def turned(p, m, r, k):
    """The state of the principal stresses p, m, r, turned by one of two rotations of rational entries: in whole numbers, times 9 or 49."""
    q = (((1, 2, 2), (2, 1, -2), (2, -2, 1)), ((2, 3, 6), (3, -6, 2), (6, 2, -3)))[k]
    return tuple(float(sum(q[i][n] * q[j][n] * x for n, x in enumerate((p, m, r)))) for i, j in ((0, 0), (1, 1), (2, 2), (0, 1), (1, 2), (2, 0)))


def angle(v, c):
    """The friction angle at which the factor of safety of a state of pressure is 1: 2c cos(phi) - (s1 + s3) sin(phi) is a cosine of its own."""
    with bits(5000):
        p = eigen(*[M(x) for x in v])
        w, m, d = p[0] - p[2], -(p[0] + p[2]), 2 * M(c)
        return atan2(m, d) - atan2(sqrt(d * d + m * m - w * w), w) if w > d else M(0)


def envelopes():
    """States beside the envelope: the cohesion is the double nearest the one at which the factor of safety is 1, or one or two beside it."""
    rng = random.Random("envelope")
    rows = [(-159851165.38479543, -7116.244919716464, -7116.244919716464, 0.0, 0.0, 0.0, 35146251.510152906, 0.7420533562950515),
            (-1.1731764297501294e300, 1.1626891192365076e308, 1671994.1600053664, -13719.200130745197, -346738189.02125484, 3255283.9425714412,
             1.0260838490980037e308, 1.1316202693237782),
            (-4268070.0289596356, -1.1016879704702206e308, -1.9859151459058649e-291, 1.3252671675998511e308, 2740711.8692286662, 251269273.49725759,
             347453.02702683205, 1.1537733328211099),
            (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.5), (-1e8, -1e8, -1e8, 0.0, 0.0, 0.0, 0.0, 0.0), (0.0, 0.0, 0.0, 1e6, 0.0, 0.0, 1e6, 0.0)]
    while len(rows) < 48:
        k = len(rows)
        side = rng.uniform(1e5, 1e8)
        v = [rng.uniform(-3e8, 1e7) for _ in range(3)] + [rng.uniform(-1e8, 1e8) for _ in range(3)]
        if k % 2:
            v = [-rng.uniform(1e6, 3e8), -side, -side, 0.0, 0.0, 0.0]
        f = rng.uniform(0.05, 1.3)
        p = eigen(*[M(x) for x in v])
        c = ((p[0] - p[2]) + (p[0] + p[2]) * sin(M(f))) / (2 * cos(M(f)))
        if c > 0:
            rows.append(tuple(v) + (beside(c, k % 5 - 2), f))
    rows += apexes()[:40]
    # one stress and no cohesion: sin(phi) is the factor of safety, 1 - 1.9e-33 at the last angle. The same turned, and with a side stress of 0
    for k, f in enumerate((1.5, 1.57, 1.5707, 1.57079632679489, 1.5707963267948961, 1.5707963267948963, 1.5707963267948966)):
        rows += [(-1e8, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, f), (0.0, -5e7, -1e8, 0.0, 0.0, 0.0, 0.0, f), turned(-10.0 ** k, 0, 0, k % 2) + (0.0, f),
                 turned(-7 * 10 ** k, -(10 ** k), 0, k % 2) + (0.0, f), (-1e8, -5e-324, 0.0, 0.0, 0.0, 0.0, 0.0, f),
                 (-1e8, -1e-26, -1e-26, 0.0, 0.0, 0.0, 0.0, f)]
    # a pressure and two equal stresses across it, 1e-6 to 1e-13 of it, which bring the state to the border: beside it by 2^-73 to 2^-97 of the pressure
    rows.append((1.0458951463639368e-05, 1.0458951463639368e-05, -1204.5062655115828, 0.0, 0.0, 0.0, 39.35821177391873, 1.4402789668474316))
    for k in range(160):
        c, f = 10.0 ** rng.uniform(1, 9), rng.uniform(0.05, 1.5)
        x = float(2 * M(c) * cos(M(f)) / (1 - sin(M(f)))) * (1 + rng.choice((-1, 1)) * 10.0 ** -rng.uniform(6, 13))
        y = beside((2 * M(c) * cos(M(f)) - M(x) * (1 - sin(M(f)))) / (1 + sin(M(f))), k % 3 - 1)
        rows.append(((y, y, -x), (-x, y, y), (y, -x, y))[k // 3 % 3] + (0.0, 0.0, 0.0, c, f))
    # the two across it less than an ulp apart: a trace of shear with the pressure lifts the lesser one to the other
    rows += [(-0.018418095584458383, -0.018418095584458467, -21111567.844213646, 0.0, 4.228148106810985e-05, 0.0, 293151.3693447394, 1.515267268594952),
             (-8.441766976849054e-06, -11038.51582170383, -8.441766976848464e-06, -8.062932535714205e-08, 0.0, 0.0, 138.91070721825452,
              1.5204701570954915)]
    for k in range(120):
        c, f = 10.0 ** rng.uniform(1, 9), rng.uniform(0.05, 1.55)
        x = float(2 * M(c) * cos(M(f)) / (1 - sin(M(f)))) * (1 + 10.0 ** -rng.uniform(8.1, 11))
        y = beside((2 * M(c) * cos(M(f)) - M(x) * (1 - sin(M(f)))) / (1 + sin(M(f))), k % 3 - 1)
        z = y - rng.randint(1, 40) * math.ulp(y)
        s = math.sqrt((y - z) * x) * (1 - rng.choice((0, 1, -1)) * 2.0 ** -rng.randint(4, 40))
        rows.append(((y, z, -x, 0.0, s, 0.0), (-x, y, z, 0.0, 0.0, s), (y, -x, z, 0.0, s, 0.0), (z, -x, y, s, 0.0, 0.0))[k % 4] + (c, f))
    # on the envelope itself at phi = 0, turned; then beside it, by a double of c or a trace of shear, or at an angle that is nearly 0
    for k in range(60):
        size = 9 if k % 2 == 0 else 49
        p, m, r = sorted((rng.randint(-10 ** (1 + k % 8), 10 ** (1 + k % 8)) for _ in range(3)), reverse=True)
        c = (p - r) * size / 2
        if c > 0:
            c, f = (c, 0.0) if k < 40 else (beside(M(c), 1 - 2 * (k // 2 % 2)), 0.0) if k < 50 else (c, 10.0 ** -rng.randint(18, 320))
            rows.append(turned(p, m, r, k % 2) + (c, f))
    # the same with no mean stress, where cos(phi) alone is less than 1, by as little as 2^-2147
    for k, (p, m, f) in enumerate(((3, 1, 1e-200), (5, -2, 5e-324), (7, 7, 1e-170), (4, 0, 1e-30), (6, 1, 0.0))):
        rows.append(turned(p, m, -p, k % 2) + (float(p * (9, 49)[k % 2]), f))
    for k in range(12):
        x = 1e6 * rng.randint(1, 100)
        rows.append((-x, 0.0, 0.0, 0.0, 0.0, 0.0, x / 2, 0.0) if k == 0 else (-x, 0.0, 0.0, 0.0, 0.0, x * 10.0 ** -rng.uniform(8, 60), x / 2, 0.0))
    # angles that are nearly 0, where the double nearest the border is far nearer to it than 2^-100 of the stresses
    for k in range(72):
        c = 10.0 ** (rng.uniform(3, 9) if k % 8 else rng.uniform(-280, 300))
        small = 10.0 ** -(rng.uniform(8, 80) if k % 4 else rng.uniform(80, 320))
        if k % 3 == 0:                          # a tension of 2c, and across it the least one that brings the state to the border
            with bits(5000):
                f = M(small)
                y = float(2 * M(c) * (1 - cos(f) + sin(f)) / (1 - sin(f)))
            rows.append((2 * c, y, y, 0.0, 0.0, 0.0, c, small))
            continue
        if k % 3 == 1:                          # a pressure of 2c and a trace of shear
            v = (-2 * c, 0.0, 0.0, c * math.sqrt(small), 0.0, 0.0)
        else:                                   # a state turned, one of its entries a double too low
            v = turned(rng.randint(1, 9), 0, -rng.randint(10, 10 ** (2 + k % 6)), k % 2)
            c = float((eigen(*map(M, v))[0] - eigen(*map(M, v))[2]) / 2)
            v = (beside(M(v[0]), -1),) + v[1:]
        f = angle(v, c)
        if f > 0:
            rows.append(v + (c, beside(f, k // 3 % 3 - 1)))
    return rows


listed("mohr_coulomb_failure/border", envelopes(), HELD + " o[0] = f64_from(khanij_mohr_coulomb_failure(&s, r[6], r[7]));", failure)
one("mohr_coulomb_strength", [COH, PHI, signed(1e4, 1e9)], lambda c, f, n: when(firm(c, f), lambda: c + n * tan(f)))
case("mohr_coulomb_to_drucker_prager", "var x, y = khanij_mohr_coulomb_to_drucker_prager(a[0], a[1]); o[0] = x; o[1] = y;", [PHI, COH],
     lambda f, c: (2 * sin(f) / (sqrt(3) * (3 - sin(f))), 6 * c * cos(f) / (sqrt(3) * (3 - sin(f)))) if firm(c, f) else (NAN, NAN))


def brittle(p, c, f):
    return 2 * (c * cos(f) + p * sin(f)) / (1 - sin(f))


def failure_mode(p, d, c, f, y):
    if not (firm(c, f) and d >= 0 and y >= 0):
        return -1
    b = brittle(p, c, f)
    return -1 if b.nan() else 2 if d < (b if b < y else y) else 0 if b <= y else 1


kind("classify_failure_mode", [log(1e4, 1e9, 0.0, -1e6, -1e8), log(1e5, 1e10, 0.0), COH, PHI, log(1e6, 1e9, 0.0)], failure_mode)


def limits():
    """States at the brittle strength: the differential stress, or the yield strength, is the double nearest it, or one or two beside it."""
    rng = random.Random("limits")
    top = math.inf
    rows = [(0.0, 4985312.190420202, 1430629.2960865898, 0.5287251994965467, 19941248.761680808), (0.0, 10.0, 1.0, 0.0, 2.0), (0.0, 2.0, 1.0, 0.0, 2.0),
            (top, 1.0, 1.0, 0.0, 2.0), (-top, 1.0, 1.0, 0.0, 2.0), (-top, 1.0, top, 0.5, 2.0), (top, 1.0, 1.0, 0.5, 2.0), (top, 3.0, 1.0, 0.5, 2.0),
            (-top, 1.0, 1.0, 0.5, 2.0), (1.0, 1.0, top, 0.5, 2.0), (1.0, 3.0, top, 1.5707963267948966, 2.0), (top, top, 1.0, 0.5, top)]
    while len(rows) < 72:
        k = len(rows)
        c = 0.0 if k % 12 == 1 else 10.0 ** rng.uniform(3, 8)
        f = (10.0 ** rng.uniform(-9, -2), rng.uniform(1.5, 1.5707), rng.uniform(0.01, 1.4), 1.5707963267948966 if k % 4 == 3 else rng.uniform(0.1, 1.0))[k % 4]
        p = (0.0, 10.0 ** rng.uniform(4, 9), -float(rng.uniform(0.0, 0.999) * M(c) / tan(M(f))))[k % 3]
        b = brittle(M(p), M(c), M(f))
        if not b > 0:
            continue
        x = beside(b, k % 5 - 2)
        rows.append((p, x, c, f, 4 * x) if k % 2 else (p, 8 * x, c, f, x))
    return rows


listed("classify_failure_mode/border", limits(), "o[0] = f64_from(khanij_classify_failure_mode(r[0], r[1], r[2], r[3], r[4]));", failure_mode)


def transition(r, y, c, f, g):
    """0 where the rock yields from the surface on, and infinite where its strength does not grow with the depth."""
    if not (r > 0 and y >= 0 and g >= 0 and firm(c, f)):
        return NAN
    k, q = y * (1 - sin(f)) / 2 - c * cos(f), r * g * sin(f)
    return NAN if k.nan() or q.nan() else M(0) if k <= 0 else k / q if q > 0 else INF


DEEP = "var m: KhanijMaterial; m.density = %s; m.yield_strength = %s; o[0] = khanij_brittle_ductile_depth(&m, %s, %s, %s);"
case("brittle_ductile_depth", DEEP % ("a[0]", "a[1]", "a[2]", "a[3]", "a[4]"), [lin(1000, 6000), log(1e7, 1e9, 0.0), COH, PHI, GRAVITY], transition)


def surfaces():
    """Rocks beside the one that yields from the surface on, where the depth goes from 0 to infinity without gravity, and grows from 0 with it."""
    rng = random.Random("surface")
    rows = [(2700.0, 3e7, 14268143.925493836, 0.05, 0.0), (2700.0, 3e7, 9412565.120357234, 0.45, 0.0)]
    while len(rows) < 60:
        k = len(rows)
        y, f = 1e7 * rng.randint(1, 40), rng.uniform(1.5, 1.5707) if k % 7 == 0 else 0.05 * rng.randint(1, 29)
        c = M(y) * (1 - sin(M(f))) / (2 * cos(M(f)))
        rows.append((2700.0, y, beside(c, k % 3 - 1), f, 0.0) if k < 44 else (2700.0, y, beside(c, -300 if k % 4 else 1), f, 9.81))
    return rows


listed("brittle_ductile_depth/border", surfaces(), DEEP % ("r[0]", "r[1]", "r[2]", "r[3]", "r[4]"), transition)


def slope(c, f, w, z, s):
    """c/(w z sin s cos s) + tan f/tan s; the second alone without cohesion, at any weight."""
    if not (firm(c, f) and w >= 0 and z >= 0 and 0 <= s <= TOP):
        return NAN
    if s == 0:
        return INF if f > 0 or c > 0 and not w.inf() and not z.inf() else NAN
    friction = tan(f) / tan(s)
    return friction if c == 0 else c / (w * z * sin(s) * cos(s)) + friction


one("infinite_slope_safety_factor", [log(1, 1e6, 0.0), PHI, lin(1e4, 3e4, 0.0), log(0.01, 100, 0.0), lin(0.01, 1.5, 0.0, 1.5707963267948966, 1.7)], slope)


def weathered(e, n, r, y, u, x, w):
    if not (solid(e, n, r) and y >= 0 and u >= 0 and 0 <= w <= 1 and n * (1 + M("0.3") * w) > -1):
        return (NAN,) * 6
    most = n if n > M("0.49") else M("0.49")            # the growth of nu stops there, and lowers none
    left = 1 - M("0.95") * w
    return e * (1 - M("0.9") * w), clamp(n * (1 + M("0.3") * w), -INF, most), y * left, u * left, r * (1 - M("0.15") * w), x * (1 + HALF * w)


case("weathered_material", MAT + """ m.yield_strength = a[3]; m.ultimate_tensile_strength = a[4]; m.thermal_expansion = a[5];
    var w: KhanijMaterial; var e = khanij_weathered_material(&m, a[6], &w);
    o[0] = w.youngs_modulus; o[1] = w.poisson_ratio; o[2] = w.yield_strength; o[3] = w.ultimate_tensile_strength; o[4] = w.density; o[5] = w.thermal_expansion;
    e = filled(e, o, 6);""",
     SOLID + [log(1e6, 1e9, 0.0), log(1e5, 1e8, 0.0), log(1e-6, 1e-4, 0.0), dec(0, 1, 2, 0.0, 1.0, 1.5, -0.5)], weathered)


def crumble(r, y, z, g, k):
    """The years to the fraction (1 - load/y)/0.95 at which y falls to the load. It never falls below y/20."""
    load = r * g * z
    if not (r > 0 and y >= 0 and z >= 0 and g >= 0 and k > 0 and load > 0 and 20 * load >= y) or y.inf():
        return NAN
    return M(0) if load >= y else (1 - load / y) / M("0.95") / k


FALL = "var m: KhanijMaterial; m.density = %s; m.yield_strength = %s; var e, x = khanij_time_to_weathering_failure(&m, %s, %s, %s); o[0] = ok(e, x);"
case("time_to_weathering_failure", FALL % ("a[0]", "a[1]", "a[2]", "a[3]", "a[4]"),
     [lin(1000, 6000), log(1e6, 1e9, 0.0), log(1, 1e5, 0.0), GRAVITY, log(1e-9, 1, 0.0)], crumble)


def loads():
    """Rocks beside the load they bear fresh, and beside the one they bear fully weathered."""
    rng = random.Random("loads")
    rows = [(1000.0, 1e6, 5.0, 10.0, 0.001), (1000.0, 1e6, 100.0, 10.0, 0.001),
            (254.30747154892387, 1222325933.6128893, 24497.902573173098, 9.81, 2.3889325898870808e-11),
            (5082.6064154516962, 1.795821172194549e308, 1.2863675488081489e308, 9.81, 2.6609631024533718e-09),
            (1.2289967271003448e308, 22664285.137056146, 1.1535948724079802e-304, 9.81, 6.9571079308291932e-06)]
    while len(rows) < 40:
        k = len(rows)
        r, z, g = rng.uniform(1000, 6000), 10.0 ** rng.uniform(0, 5), rng.choice((9.81, 9.80665, 1.62))
        load = M(r) * M(g) * M(z)
        rows.append((r, beside(load if k % 2 else 20 * load, k % 5 - 2), z, g, 10.0 ** rng.uniform(-9, 0)))
    return rows


listed("time_to_weathering_failure/border", loads(), FALL % ("r[0]", "r[1]", "r[2]", "r[3]", "r[4]"), crumble)

# -- bridge ----------------------------------------------------------------------------------------------------------------
def kozeny(p, d):
    if not (0 <= p <= 1 and d >= 0):
        return NAN
    return d * d * p * p * p / (180 * (1 - p) * (1 - p)) if p < 1 else INF if d > 0 else NAN


def warmth(t, z, g):
    cold = -ZERO_C
    if not (t >= cold and z >= 0):
        return NAN
    r = t + g * z / 1000
    return when(r >= cold, lambda: r)


share = lambda x: 0 <= x <= 100
one("porosity_to_permeability", [dec(0, 1, 3, 0.0, 1.0, 0.99, 0.999, -0.1, 1.1), log(1e-6, 1e-2, 0.0, -0.0005)], kozeny)
one("depth_to_temperature", [dec(-20, 40, 1, -273.15, -273.16), dec(0, 1e4, 0, 0.0, -10.0), dec(-5, 60, 1, -40.0)], warmth)
one("conductivity_to_heat_flow", [log(0.1, 100, 0.0, -3.0), signed(1e-4, 1, 0.0)], lambda k, g: when(k >= 0, lambda: k * g))
WT = dec(0, 100, 2, 0.0, 100.0, 100.1, -0.1)
case("element_to_oxide", "var x, y = khanij_element_to_oxide(a[0], a[1]); o[0] = x; o[1] = y;", [WT, WT],
     lambda s, a: (when(share(s), lambda: s * SIO2 / AW["Si"]), when(share(a), lambda: a * AL2O3 / (2 * AW["Al"]))))
one("grade_to_yield", [dec(0, 100, 3, 0.0, 100.0, 100.1, -0.1), dec(0, 1, 2, 0.0, 1.0, 1.1, -0.1)],
    lambda g, r: when(share(g) and 0 <= r <= 1, lambda: 10 * g * r))

# -- grid ------------------------------------------------------------------------------------------------------------------
STRIKE = dec(-720, 720, 1, 270.0, 360.0, 1e6, 1e17, -90.0, -90.00000000000001, -90.00000000000003, 269.9, 269.99999999999994)
finite = lambda *v: not any(x.nan() or x.inf() for x in v)


def around(s):
    return s + 90 - 360 * floor((s + 90) / 360)


case("dip_direction", "var s: KhanijStrikeDip; s.strike_deg = a[0]; s.dip_deg = 30.0; o[0] = khanij_dip_direction(&s);", [STRIKE], around)
case("strike_dip_marker", """var s: KhanijStrikeDip; s.strike_deg = a[2]; s.dip_deg = a[3];
    var m: KhanijStrikeDipMarker; var e = khanij_strike_dip_marker(a[0], a[1], &s, &m);
    o[0] = m.x; o[1] = m.z; o[2] = m.strike_deg; o[3] = m.dip_deg; o[4] = m.dip_direction_deg;
    filled(e, o, 5);
    var d: f64 = khanij_dip_direction(&s);
    if (e == 0 && d != o[4]) { o[4] = -987654321.0; }""",
     [signed(0.1, 1e5, 0.0), signed(0.1, 1e5, 0.0), STRIKE, dec(0, 90, 1, 0.0, 90.0, 90.1, -0.1)],
     lambda x, z, s, d: (x, z, s, d, around(s)) if finite(x, z, s) and 0 <= d <= 90 else (NAN,) * 5)
THICK = dec(0, 100, 2, 0.0)
case("column", """var c: *KhanijStratigraphicColumn = khanij_column_new();
    var i = 0;
    while (i < 6) { khanij_column_add_layer(c, "x", a[i], "x"); i = i + 1; }
    if (vec_len(c.layers) != 6) { o[0] = F64_NAN; o[1] = F64_NAN; return 0; }
    var l: *KhanijGeologicLayer = _khanij_ptr(vec_get(c.layers, 5));
    o[0] = khanij_column_thickness(c); o[1] = l.depth_top_m;""", [THICK] * 6,
     lambda *v: (sum(v[1:], v[0]), sum(v[1:5], v[0])) if finite(*v) and all(x >= 0 for x in v) else (NAN, NAN))
case("column_view", """var list = vec_new();
    var i = 0;
    while (i < 3) {
        var y: *KhanijLayerView = _khanij_slots(5);
        y.name = "x"; y.rock_type = "x"; y.thickness = a[i]; y.age_base_ma = a[3 + i]; y.age_top_ma = a[6 + i];
        vec_push(list, y);
        i = i + 1;
    }
    var v: KhanijColumnView; v.total_height = F64_NAN;
    var e = khanij_column_view(list, &v); o[0] = ok(e, v.total_height);""", [THICK] * 3 + [log(1, 4000, 0.0)] * 6,
     lambda *v: sum(v[1:3], v[0]) if finite(*v) and all(x >= 0 for x in v) else NAN)

# -- formulas --------------------------------------------------------------------------------------------------------------
# CIAAW 2024, the abridged value where the standard weight is a range
ATOMIC_WEIGHTS = {
    1: "1.0080", 2: "4.002602", 3: "6.94", 4: "9.0121831", 5: "10.81", 6: "12.011", 7: "14.007", 8: "15.999", 9: "18.998403162", 10: "20.1797", 11:
    "22.98976928", 12: "24.305", 13: "26.9815384", 14: "28.085", 15: "30.973761998", 16: "32.06", 17: "35.45", 18: "39.95", 19: "39.0983", 20: "40.078",
    21: "44.955907", 22: "47.867", 23: "50.9415", 24: "51.9961", 25: "54.938043", 26: "55.845", 27: "58.933194", 28: "58.6934", 29: "63.546", 30: "65.38",
    31: "69.723", 32: "72.630", 33: "74.921595", 34: "78.971", 35: "79.904", 36: "83.798", 37: "85.4678", 38: "87.62", 39: "88.905838", 40: "91.222", 41:
    "92.90637", 42: "95.95", 44: "101.07", 45: "102.90549", 46: "106.42", 47: "107.8682", 48: "112.414", 49: "114.818", 50: "118.710", 51: "121.760", 52:
    "127.60", 53: "126.90447", 54: "131.293", 55: "132.90545196", 56: "137.327", 57: "138.90547", 58: "140.116", 59: "140.90766", 60: "144.242", 62:
    "150.36", 63: "151.964", 64: "157.249", 65: "158.925354", 66: "162.500", 67: "164.930329", 68: "167.259", 69: "168.934219", 70: "173.045", 71:
    "174.96669", 72: "178.486", 73: "180.94788", 74: "183.84", 75: "186.207", 76: "190.23", 77: "192.217", 78: "195.084", 79: "196.966570", 80: "200.592",
    81: "204.38", 82: "207.2", 83: "208.98040", 90: "232.0377", 91: "231.03588", 92: "238.02891"}


def molar_mass(*v):
    counts = {}
    for z, n in zip(v[::2], v[1::2]):
        counts[int(z)] = counts.get(int(z), 0) + int(n)
    if any(n < 0 or n > 0 and z not in ATOMIC_WEIGHTS for z, n in counts.items()):
        return NAN
    total = sum((n * M(ATOMIC_WEIGHTS[z]) for z, n in counts.items() if n), M(0))
    return total if total > 0 else NAN


one("atomic_weight", [pick(*range(-1, 121))], lambda z: M(ATOMIC_WEIGHTS[int(z)]) if int(z) in ATOMIC_WEIGHTS else NAN)
ATOMS = pick(*range(0, 30), 123456789, 4294967294, 4294967295, -1)
case("formula_molecular_weight", """var f: KhanijFormula;
    var c: *i64 = &f;
    for (var z = 0; z < 119; z = z + 1) { c[z] = 0; }
    for (var i = 0; i < 4; i = i + 1) { var z = f64_to(a[2 * i]); c[z] = c[z] + f64_to(a[2 * i + 1]); }
    var e, x = khanij_formula_molecular_weight(&f); o[0] = ok(e, x);""", [pick(*range(1, 119)), ATOMS] + [pick(*range(1, 93)), ATOMS] * 3, molar_mass)


# -- what no case here calls -------------------------------------------------------------------------------------------------
# Constructors, tables, texts and classes, and the suite that holds each: truth.py --cover checks both.
ELSEWHERE = {f: "tests/%s.tcyr" % suite for suite, functions in {
    "ages": """
        classify_age epoch_name era_name period_name""",
    "badal": """
        atmosphere_from_badal atmosphere_to_badal""",
    "chemistry": """
        formula_to_molecule mineral_molecule""",
    "classify": """
        classify_alteration classify_magma classify_vei soil_composition_init soil_texture""",
    "crystals": """
        grid_fill grid_get grid_new grid_set grid_view miller_index_write symmetry_order unit_cell_calcite
        unit_cell_cubic unit_cell_diamond unit_cell_halite unit_cell_hexagonal unit_cell_orthorhombic unit_cell_quartz
        unit_cell_rhombohedral""",
    "dravya": """
        material_from_dravya material_to_dravya stress_from_dravya stress_to_dravya""",
    "fluids": """
        fluid_material surface_water_config water_particle""",
    "json": """
        from_json to_json""",
    "logging": """
        log_init""",
    "mechanics": """
        rock_init""",
    "parsers": """
        error_text formula_count formula_parse formula_total_atoms mineral_molecular_weight mohs_check oxides_is_valid
        oxides_shand oxides_tas""",
    "refusals": """
        eon_name""",
    "soils_and_basins": """
        soil_profile_classify soil_profile_has_horizon soil_profile_horizon soil_profile_topsoil_organic_matter""",
    "structures": """
        column_layer_at_depth mineral_parsed_formula""",
    "tables": """
        closure_temperature eon_interval epoch_interval epoch_period era_eon era_interval grain_class_name
        grain_size_range isotope_useful_range material_basalt material_gneiss material_granite material_limestone
        material_marble material_quartzite material_sandstone material_shale mineral_apatite mineral_calcite
        mineral_corundum mineral_diamond mineral_feldspar mineral_fluorite mineral_gypsum mineral_halite
        mineral_magnetite mineral_muscovite mineral_olivine mineral_pyrite mineral_quartz mineral_talc mineral_topaz
        period_era period_interval rock_basalt rock_conglomerate rock_cycle_next rock_gneiss rock_granite
        rock_limestone rock_marble rock_obsidian rock_quartzite rock_rhyolite rock_sandstone rock_schist rock_shale
        rock_slate soil_order_environment soil_order_fertility vei_description vei_ejecta_volume_m3
        walther_lateral_equivalent""",
    "water_and_plates": """
        fluid_groundwater fluid_lava weathering_reaction weathering_reaction_at""",
}.items() for f in ["khanij_" + name for name in functions.split()]}
