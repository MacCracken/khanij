"""What every numerical function of khanij should return: the exact result of its documented model, on reals of 800 bits.

Written from the documentation of Rust 1.1.1 and the sources it and ADR 003 cite, never from an implementation's output. Each
case is (name, call, inputs, truth):
- call: Cyrius statements that read the inputs a[0], a[1], ... and set the outputs o[0], o[1], ...
- inputs: a sampler for each input, below
- truth: a function of the inputs, as reals, that returns the outputs. NAN for an input the function must refuse.
"""
import math
from fractions import Fraction

from mp import INF, M, NAN, PI, asin, atan2, cbrt, cos, e1, erf, erfc, exp, expm1, floor, fmod, ln, log1p, log10, sin, sqrt, tan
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
# Steiger & Jaeger 1977 (U, K); Villa et al. 2015 (Rb); Godwin 1962 (C-14, 5730 a); Lugmair & Marti 1978 (Sm); Soderlund et al. 2004 (Lu)
LAMBDA = [M("1.55125e-10"), M("9.8485e-10"), M("5.543e-10"), M("1.3972e-11"), LN2 / 5730, M("6.54e-12"), M("1.867e-11")]
BRANCH = [ONE, ONE, M("0.581") / M("5.543"), ONE, ONE, ONE, ONE]
positive = lambda *v: all(x > 0 and not x.inf() for x in v)
one("parent_remaining", [log(1e-13, 1e-3), log(1, 1e11, 0.0)], lambda l, t: exp(-l * t))
coded("age_from_ratio", [log(1e-13, 1e-3, 0.0, -1.0), log(1e-17, 1e6, 0.0, -0.5)], lambda l, r: when(positive(l) and r >= 0, lambda: log1p(r) / l))
one("half_life", [log(1e-13, 1e-3)], lambda l: LN2 / l)
one("decay_constant", [log(1, 1e12)], lambda t: LN2 / t)
one("isotope_decay_constant", [pick(0, 1, 2, 3, 4, 5, 6)], lambda s: LAMBDA[int(float(s))])
one("isotope_half_life_years", [pick(0, 1, 2, 3, 4, 5, 6)], lambda s: LN2 / LAMBDA[int(float(s))])
one("isotope_branching_fraction", [pick(0, 1, 2, 3, 4, 5, 6)], lambda s: BRANCH[int(float(s))])
coded("isotope_age", [pick(0, 1, 2, 3, 4, 5, 6), log(1e-17, 1e6, 0.0, -1.0)],
      lambda s, r: when(r >= 0, lambda: log1p(r / BRANCH[int(float(s))]) / LAMBDA[int(float(s))]))
coded("c14_age", [lin(0.0001, 1, 1.0, 0.0, 1.5, -0.1, 0.5, 0.9999999)], lambda f: when(0 < f <= 1, lambda: -ln(f) * 5730 / LN2))
coded("c14_conventional_age", [lin(0.0001, 1, 1.0, 0.0, 1.5, -0.1, 0.5, 0.9999999)], lambda f: when(0 < f <= 1, lambda: -ln(f) * 8033))
one("c14_fraction_remaining", [log(1, 1e6, 0.0, 5730.0, 11460.0)], lambda t: exp(-t * LN2 / 5730))


def isochron(which):
    def truth(s, *v):
        x, y = v[:4], v[4:]
        mx, my = sum(x[1:], x[0]) / 4, sum(y[1:], y[0]) / 4
        sxx = sum(((p - mx) * (p - mx) for p in x), M(0))
        sxy = sum(((p - mx) * (q - my) for p, q in zip(x, y)), M(0))
        if not sxx > 0:
            return NAN, NAN
        m = sxy / sxx
        if not m >= 0:                  # a negative slope is no age
            return NAN, NAN
        return log1p(m) / LAMBDA[int(float(s))], my - m * mx
    return truth


case("isochron_age", """var p: f64[8];
    var i = 0;
    while (i < 4) { p[2 * i] = a[1 + i]; p[2 * i + 1] = a[5 + i]; i = i + 1; }
    var e, t, b = khanij_isochron_age(f64_to(a[0]), &p, 4); o[0] = ok(e, t); o[1] = ok(e, b);""",
     [pick(0, 1, 3, 5, 6), lin(0.01, 1), lin(0.5, 2), lin(1, 4), lin(3, 9), lin(0.70, 0.705), lin(0.705, 0.72), lin(0.71, 0.74), lin(0.74, 0.80)], isochron(4))

# -- crystallography -------------------------------------------------------------------------------------------------------
CELL = "var c: *KhanijUnitCell = khanij_unit_cell_new(a[0], a[1], a[2], a[3], a[4], a[5]);"
SIDES = [lin(1, 30), lin(1, 30), lin(1, 30)]
ANGLES = [dec(62, 118, 2, 90.0, 60.0), dec(62, 118, 2, 90.0, 90.0000001), dec(62, 118, 2, 90.0, 120.0)]


def cosd(t):
    return cos(t * RAD)


def metric(al, be, ga):
    x, y, z = cosd(al), cosd(be), cosd(ga)
    return ONE - x * x - y * y - z * z + 2 * x * y * z


def volume(a, b, c, al, be, ga):
    q = metric(al, be, ga)
    return when(q >= 0, lambda: a * b * c * sqrt(q))


def spacing(a, b, c, al, be, ga, h, k, l):
    if h == 0 and k == 0 and l == 0:
        return INF
    q = metric(al, be, ga)
    x, y, z = cosd(al), cosd(be), cosd(ga)
    p, r, s = h / a, k / b, l / c
    n = p * p * (1 - x * x) + r * r * (1 - y * y) + s * s * (1 - z * z) + 2 * p * r * (x * y - z) + 2 * r * s * (y * z - x) + 2 * p * s * (z * x - y)
    return when(q > 0, lambda: sqrt(q / n))


def lattice(a, b, c, al, be, ga):
    x, y, z, s = cosd(al), cosd(be), cosd(ga), sin(ga * RAD)
    return a, b * z, b * s, c * y, c * (x - y * z) / s, c * sqrt(metric(al, be, ga)) / s


case("unit_cell_volume", CELL + " o[0] = khanij_unit_cell_volume(c);", SIDES + ANGLES, volume)
case("d_spacing", CELL + " o[0] = khanij_d_spacing(c, khanij_miller_index_new(f64_to(a[6]), f64_to(a[7]), f64_to(a[8])));",
     SIDES + ANGLES + [pick(1, 0, -1, 2, 3), pick(0, 1, -1, 2, -5), pick(1, 0, 2, -3, 7)], spacing)
case("crystal_view", CELL + """ var v: KhanijCrystalView; var e = khanij_crystal_view(c, 0, &v);
    o[0] = v.lattice_vectors[0]; o[1] = v.lattice_vectors[3]; o[2] = v.lattice_vectors[4]; o[3] = v.lattice_vectors[6]; o[4] = v.lattice_vectors[7]; o[5] = v.lattice_vectors[8];""",
     SIDES + ANGLES, lattice)
coded("bragg_angle", [log(0.1, 100, 0.0), log(0.1, 100, 1.54, -1.0)], lambda d, w: when(positive(d, w) and w <= 2 * d, lambda: asin(w / (2 * d)) / RAD))
one("bragg_wavelength", [log(0.1, 100), dec(0, 90, 2, 90.0, 30.0)], lambda d, t: 2 * d * sin(t * RAD))

# -- mineral ---------------------------------------------------------------------------------------------------------------
HV = [27, 61, 157, 315, 535, 795, 1120, 1427, 2060, 10000]


def vickers(m):
    if m <= 0:
        return M(0)
    m = clamp(m, 1, 10)
    i = min(int(float(floor(m))), 9)
    return HV[i - 1] * (M(HV[i]) / HV[i - 1]) ** (m - i)


def mohs(hv):
    if not 27 <= hv <= 10000:
        return NAN
    i = next(k for k in range(1, 10) if hv <= HV[k])
    return i + ln(hv / HV[i - 1]) / ln(M(HV[i]) / HV[i - 1])


MOHS = lin(1, 10, *[float(k) for k in range(-1, 13)], 0.5, 2.0000000000000004, 9.999999999999998)
one("mohs_to_vickers", [MOHS], vickers)
one("mohs_to_knoop", [MOHS], lambda m: vickers(m) * M("1.05"))
coded("mohs_from_vickers", [log(27, 10000, *[float(v) for v in HV], 26.9, 10000.1)], mohs)

# -- rock ------------------------------------------------------------------------------------------------------------------
one("bulk_density", [lin(2, 5), dec(0, 1, 3, 0.0, 1.0), dec(0, 1.2, 3)], lambda g, p, f: g * (1 - p) + f * p)
case("bulk_density_from_minerals", "o[0] = khanij_bulk_density_from_minerals(_khanij_ptr(a), 3, a[6], a[7]);",
     [dec(2, 5, 2), dec(0, 1, 2), dec(2, 5, 2), dec(0, 1, 2), dec(2, 5, 2), dec(0, 1, 2), dec(0, 1, 3), dec(0, 1.2, 3)],
     lambda a, b, c, d, e, f, p, w: (a * b + c * d + e * f) * (1 - p) + w * p)
one("porosity_from_density", [dec(1, 5, 2), dec(1, 5, 2, 0.0)], lambda b, g: when(g > 0 and 0 <= b <= g, lambda: 1 - b / g))

# -- ore -------------------------------------------------------------------------------------------------------------------
DEPOSIT = 'var d: KhanijOreDeposit; var e = khanij_ore_deposit_init(&d, "Gold", 0, a[0], a[1], a[2]);'
DEP = [dec(0, 1, 4), log(1, 5000, 50.0, 100.0), log(1, 1e9)]
case("ore_contained_metal", DEPOSIT + " o[0] = khanij_ore_contained_metal(&d);", DEP, lambda g, z, t: g * t)
case("ore_gross_revenue", DEPOSIT + " o[0] = khanij_ore_gross_revenue(&d, a[3]);", DEP + [log(1, 1e8)], lambda g, z, t, p: g * t * p)
case("ore_stripping_ratio", DEPOSIT + " o[0] = khanij_ore_stripping_ratio(&d);", DEP, lambda g, z, t: clamp(z / 50, 1, INF))
coded("cutoff_grade", [log(1, 1e8, 0.0), log(0.1, 1e5, 0.0, -1.0), dec(0, 1, 2, 0.0, 1.0, 1.1)],
      lambda p, c, r: when(p > 0 and c >= 0 and 0 < r <= 1 and c <= p * r, lambda: c / (p * r)))
kind("is_economically_viable", [dec(0, 1, 4), log(1, 1e9, 0.0), log(1, 1e8), log(1, 1e15)],
     lambda g, t, p, c: int(t > 0 and g * p * t * -expm1(M("-1e-4")) / M("1e-4") > c))


def npv(r, c, i, t):
    if not (i >= 0 and t > 0) or (i == 0 and t.inf()):
        return NAN
    return (r - c) * t if i == 0 else (r - c) / i if t.inf() else (r - c) * -expm1(-i * t) / i


coded("net_present_value", [log(1, 1e9), log(1, 1e9), dec(0, 0.3, 3, 0.0, 1e-300, -0.01), dec(1, 60, 1, 0.0, math.inf, 1e-10)], npv)


def curve(*v):
    t, g, n, i = v[0:5], v[5:10], v[10], v[11]
    lo, hi = min(g, key=float), max(g, key=float)
    cut = lo + (hi - lo) * i / n if i < n else hi
    above = [k for k in range(5) if g[k] >= M(float(cut))]                     # a block counts at the cutoff as the point gives it
    w = sum((t[k] for k in above), M(0))
    return cut, w, sum((t[k] * g[k] for k in above), M(0)) / w


CURVE = """var b: f64[10];
    var i = 0;
    while (i < 5) { b[2 * i] = a[i]; b[2 * i + 1] = a[5 + i]; i = i + 1; }
    var e, q, n = khanij_tonnage_grade_curve(&b, 5, f64_to(a[10]));
    if (f64_to(a[11]) >= n) { o[0] = 0.0; o[1] = 0.0; o[2] = 0.0; return 0; }
    var t: *KhanijTonnageGradePoint = _khanij_ptr(q + 24 * f64_to(a[11]));
    o[0] = t.cutoff_grade; o[1] = t.tonnage_above_cutoff; o[2] = t.average_grade_above_cutoff;"""
case("tonnage_grade_curve", CURVE, [log(1, 1e7)] * 5 + [lin(0.001, 0.2)] * 5 + [pick(10, 7, 100), pick(0, 1, 2, 3, 4, 5, 6, 7)], curve)
case("tonnage_grade_curve/decimals", CURVE, [log(1, 1e7)] * 5 + [dec(0.01, 0.12, 2)] * 5 + [pick(4, 5, 6, 8, 10), pick(1, 2, 3, 4)], curve)

# -- geochemistry ----------------------------------------------------------------------------------------------------------
# CIAAW 2024, as IUPAC's standard or abridged weights
AW = {k: M(v) for k, v in {"Na": "22.98976928", "Mg": "24.305", "Al": "26.9815384", "Si": "28.085", "K": "39.0983", "Ca": "40.078",
                           "Fe": "55.845", "O": "15.999"}.items()}
AL2O3, CAO, NA2O, K2O = 2 * AW["Al"] + 3 * AW["O"], AW["Ca"] + AW["O"], 2 * AW["Na"] + AW["O"], 2 * AW["K"] + AW["O"]
MGO, FEO, FE2O3, SIO2 = AW["Mg"] + AW["O"], AW["Fe"] + AW["O"], 2 * AW["Fe"] + 3 * AW["O"], AW["Si"] + 2 * AW["O"]
PCT = dec(0, 20, 2, 0.0)
OXIDES = [dec(35, 78, 2), dec(0, 3, 2), dec(8, 22, 2), dec(0, 8, 2, 0.0), dec(0, 12, 2, 0.0), dec(0, 1, 2), dec(0, 45, 2, 0.0), PCT, dec(0, 8, 2), dec(0, 8, 2), dec(0, 1, 2), dec(0, 4, 2)]
OX = "var w: KhanijMajorOxides; " + " ".join("w.%s = a[%d];" % (f, i) for i, f in enumerate("sio2 tio2 al2o3 fe2o3 feo mno mgo cao na2o k2o p2o5 h2o".split()))


def mg(feo, mgo):
    m, f = mgo / MGO, feo / FEO
    return m / (m + f) if m + f > 0 else M(0)


def asi(al, ca, na, k):
    d = ca / CAO + na / NA2O + k / K2O
    return al / AL2O3 / d if d > 0 else INF


case("oxides_total", OX + " o[0] = khanij_oxides_total(&w);", OXIDES, lambda *v: sum(v[1:], v[0]))
case("oxides_total_alkali", OX + " o[0] = khanij_oxides_total_alkali(&w);", OXIDES, lambda *v: v[8] + v[9])
case("oxides_mg_number", OX + " o[0] = khanij_oxides_mg_number(&w);", OXIDES, lambda *v: mg(v[4], v[6]))
case("oxides_mg_number_total_iron", OX + " o[0] = khanij_oxides_mg_number_total_iron(&w);", OXIDES, lambda *v: mg(v[4] + v[3] * 2 * FEO / FE2O3, v[6]))
case("oxides_asi", OX + " o[0] = khanij_oxides_asi(&w);", OXIDES, lambda *v: asi(v[2], v[7], v[8], v[9]))
one("mg_number", [dec(0, 15, 2, 0.0), dec(0, 45, 2, 0.0)], mg)
one("alumina_saturation_index", [dec(8, 22, 2), PCT, dec(0, 8, 2, 0.0), dec(0, 8, 2, 0.0)], asi)
one("alkalinity_index", [dec(8, 22, 2), dec(0, 8, 2, 0.0), dec(0, 8, 2, 0.0)], lambda al, na, k: al / AL2O3 / (na / NA2O + k / K2O) if na + k > 0 else INF)
coded("fractional_crystallization", [log(1e-3, 1e4), lin(0, 1, 1.0, 1e-9), log(1e-4, 100, 0.0, 1.0)], lambda c, f, d: when(0 < f <= 1, lambda: c * f ** (d - 1)))

# -- soil ------------------------------------------------------------------------------------------------------------------
one("cation_exchange_capacity", [dec(0, 1, 2), dec(0, 1, 3)], lambda c, o: 50 * c + 200 * o)
# Rawls, Brakensiek & Saxton 1982, mm/h, in the enum's order (no silt class: silt loam's)
KSAT = "210 61.1 25.9 13.2 6.8 6.8 4.3 2.3 1.5 1.2 0.9 0.6".split()
one("hydraulic_conductivity", [pick(*range(12))], lambda t: M(KSAT[int(float(t))]))

# -- glaciology ------------------------------------------------------------------------------------------------------------
TEMP_ICE = dec(-60, 0, 2, -10.0, -9.99, 0.0, -10.000000000000002)


def glen(t):
    k = t + ZERO_C
    return when(k >= 0, lambda: M("3.5e-25") * exp(-(M(60000) if t <= -10 else M(115000)) / R * (1 / k - 1 / M("263.15"))))


one("glen_rate_factor", [TEMP_ICE], glen)
one("glen_flow_law", [log(1e3, 1e6), TEMP_ICE, dec(1, 5, 1, 3.0)], lambda s, t, n: glen(t) * s ** n)
one("basal_sliding_velocity", [log(1e3, 1e6), log(1e3, 1e7, 0.0, -5.0)], lambda s, n: when(n >= 0, lambda: M("1e-15") * s * s * s / n))
one("mass_balance", [dec(0, 5, 2), dec(0, 5, 2)], lambda a, b: a - b)
one("equilibrium_line_altitude", [dec(0, 8000, 1), dec(0, 8000, 1)], lambda a, b: (a + b) / 2)
one("isostatic_depression", [log(1, 5000)], lambda h: h * 917 / 3300)
RELAX = 4 * PI / (3300 * G0) / YEAR
one("isostatic_relaxation_time", [log(1e18, 1e24), log(1e3, 1e7, 0.0, -1.0)], lambda v, w: when(w > 0, lambda: RELAX * v / w))
one("isostatic_rebound_time", [log(1e18, 1e24)], lambda v: RELAX * v / 3000000)
one("ice_surface_velocity", [lin(0, 0.6), log(1, 5000), TEMP_ICE], lambda s, h, t: glen(t) / 2 * (917 * G0 * sin(s)) ** 3 * h ** 4 * YEAR)

# -- volcanic --------------------------------------------------------------------------------------------------------------
def melt(s, t):
    k = t + ZERO_C
    return exp(M("-6.4") + M("0.05") * s + 26000 / k) if k > 0 else INF


one("magma_viscosity", [dec(35, 80, 1), dec(600, 1400, 0, 1200.0)], melt)
one("eruption_column_height", [log(1, 1e10, 0.0, -1.0)], lambda q: M("0.236") * q ** M("0.25") if q > 0 else M(0))
one("pyroclastic_flow_runout", [log(0.01, 60, 0.0), dec(0, 95, 1, 0.5, 89.0, 90.0)], lambda h, s: h / tan(clamp(s, HALF, 89) * RAD) if h > 0 else M(0))
one("lava_flow_velocity", [dec(0, 90, 1, 90.0, 0.0), log(1, 1e10), log(0.01, 100), lin(2000, 3000)],
    lambda s, v, h, d: d * G0 * h * h * sin(s * RAD) / (3 * v))

# -- hydrothermal ----------------------------------------------------------------------------------------------------------
TC = dec(0, 900, 1, 300.0)
near = lambda t, p: exp(-(t - p) * (t - p) / 1800)
one("metal_solubility", [lin(100, 900, 300.0, 300.00000000000006), dec(150, 500, 0, 300.0)], lambda t, p: -expm1(-(t - p) / 200) if t > p else M(0))
one("precipitation_rate", [TC, dec(150, 500, 0)], near)
one("estimated_ore_grade", [log(1e-12, 1e-3, 0.0, -1e-6), TC, dec(150, 500, 0), dec(0, 1, 2, 1.5, -0.1), log(1e-6, 1, 0.0, -0.1)],
    lambda f, t, p, n, b: clamp(clamp(b, 0, INF) * (1 + near(t, p) * clamp(f * 1000000, 0, 10) * clamp(n, 0, 1) * 5), 0, 1))

# -- geothermal ------------------------------------------------------------------------------------------------------------
KELVIN = dec(270, 1700, 1)
one("temperature_at_depth", [dec(250, 320, 2), dec(0, 0.1, 3), log(1, 1e5)], lambda t, g, z: t + g * z)
coded("heat_flux", [log(0.1, 100, -1.0), log(1e-3, 1e12, -1.0), KELVIN, KELVIN, log(1, 1e5, 0.0, -10.0)],
      lambda k, a, d, s, z: when(k >= 0 and a >= 0 and z > 0, lambda: k * a * (d - s) / z))
coded("rock_thermal_diffusivity", [log(0.1, 100, -1.0), log(100, 1e4, 0.0), log(100, 1e4, -1.0)], lambda k, r, c: when(k >= 0 and r > 0 and c > 0, lambda: k / (r * c)))
one("heat_stored", [log(1, 1e15), log(100, 1e4), dec(-500, 1500, 1)], lambda m, c, t: m * c * t)
one("lithostatic_pressure", [log(1000, 1e4), pick(9.81, 9.80665, 1.62), log(1, 1e6)], lambda r, g, z: r * g * z)
one("gibbs_energy", [dec(-1e6, 1e6, 1), KELVIN, dec(-500, 500, 2)], lambda h, t, s: h - t * s)
kind("is_spontaneous", [dec(-1e5, 1e5, 0), pick(300.0, 1000.0, 298.0), dec(-100, 100, 1)], lambda h, t, s: int(h < t * s))
coded("volatile_pressure", [log(1e-3, 1e9), KELVIN, log(1e-6, 1e6, 0.0)], lambda n, t, v: when(v > 0, lambda: n * R * t / v))


def cooling(m, c, a, k, t):
    if not (a > 0 and k > 0):
        return NAN
    return c + (m - c) * erf(a / (2 * sqrt(k * t))) if t > 0 else m


def cooling_time(m, c, x, a, k):
    if not (c < x < m and a > 0 and k > 0):
        return NAN
    u = erfinv((x - c) / (m - c))
    return a * a / (4 * k * u * u)


def aureole(d, a, m, c):
    if a <= 0:
        return c
    if d < 0:
        return m
    if d == 0:
        return (m + c) / 2
    u = sqrt(log1p(2 * a / d) / (4 * a * (a + d)))
    return c + (m - c) / 2 * (erf((2 * a + d) * u) - erf(d * u))


one("intrusion_cooling", [dec(900, 1600, 1), dec(270, 800, 1), log(0.1, 1e4, 0.0), log(1e-7, 1e-5, 1e-6, -1.0), log(1, 1e15, 0.0, -5.0)], cooling)
coded("intrusion_cooling_time", [dec(900, 1600, 1), dec(270, 500, 1), lin(480, 1000, 1500.0, 300.0), log(0.1, 1e4), log(1e-7, 1e-5, 1e-6)], cooling_time)
one("contact_aureole_temperature", [log(1e-9, 1e7, 0.0, -1.0), log(0.1, 1e4, 0.0), dec(900, 1600, 1), dec(270, 800, 1)], aureole)


def facies(t, p):
    if p > M("1.2") and t > 450:
        return 5
    if p > M("0.6") and t < 500:
        return 4
    if t > 500 and p < M("0.3"):
        return 6
    return 3 if t > 700 else 2 if t > 450 else 1 if t > 200 else 0


kind("classify_facies", [dec(0, 1000, 0, 450.0, 500.0, 700.0, 200.0), dec(0, 3, 1, 0.3, 0.6, 1.2)], facies)
kind("facies_at_depth", [dec(0, 80, 1), dec(5, 60, 0, 25.0), dec(-10, 40, 0), dec(2500, 3300, 0)], lambda z, g, s, r: facies(s + g * z, r * G0 * z / 1000000))

# -- weathering ------------------------------------------------------------------------------------------------------------
physical = lambda t, m: clamp(t * m / 50, 0, 1) if t > 0 and m > 0 else M(0)
chemical = lambda t, r: expm1(M("0.07") * clamp(t + 10, 0, 50)) / expm1(M("3.5")) * clamp(r / 2000, 0, 1)


def erosion(r, s, v):
    v = clamp(v, 0, 1)
    return clamp(r, 0, INF) * clamp(sin(s * RAD), 0, 1) * (1 + v * expm1(-3 * v))


one("physical_weathering_rate", [dec(-5, 60, 1), dec(0, 1, 2)], physical)
one("chemical_weathering_rate", [dec(-30, 50, 1, -10.0, 40.0), dec(0, 4000, 0, 2000.0)], chemical)
one("erosion_rate", [dec(0, 100, 1, -1.0), dec(0, 90, 1), dec(0, 1, 2, 1.5)], erosion)
coded("arrhenius_weathering_rate", [log(1, 1e15), log(1e3, 2e5, 0.0), dec(200, 400, 2, 0.0, -1.0)], lambda p, e, t: when(t > 0, lambda: p * exp(-e / (R * t))))
coded("dissolution_half_life", [log(1e-20, 1, 0.0, -1.0)], lambda k: when(k > 0, lambda: LN2 / k))
one("remaining_mineral_fraction", [lin(0, 1), log(1e-18, 1e-3), log(1, 1e15)], lambda c, k, t: c * exp(-k * t))
# Palandri & Kharaka 2004, neutral mechanism: log10 of the rate at 25 C and the activation energy, J/mol
RATES = {"Feldspar": ("-12.41", 38000), "Calcite": ("-5.81", 23500), "Pyrite": ("-4.55", 56900), "Olivine": ("-10.64", 79000), "Halite": ("-0.21", 7400), "Gypsum": ("-2.79", 0)}
for mineral, (lk, ea) in RATES.items():
    case("mineral_weathering_rate/" + mineral, 'var e, x = khanij_mineral_weathering_rate("%s", a[0]); o[0] = ok(e, x);' % mineral, [dec(200, 400, 2, 298.15, 0.0)],
         lambda t, lk=lk, ea=ea: when(t > 0, lambda: M(10) ** M(lk) * exp(-M(ea) / R * (1 / t - 1 / M("298.15")))))
AIR = "var s: KhanijAtmosphere; var e = khanij_atmosphere_init(&s, a[0], 101325.0, a[1], 0.0);"
SKY = [dec(220, 330, 2, 273.15, 263.15, 313.15), dec(0, 100, 0, 0.0, 100.0)]
swing = lambda h: 20 * (1 - h / 100) + 5
from_air = {"physical_weathering_from_climate": lambda t, h: physical(swing(h), h / 100),
            "chemical_weathering_from_climate": lambda t, h: chemical(t - ZERO_C, h * 25),
            "freeze_thaw_cycles": lambda t, h: 2 * exp(-(t - ZERO_C) * (t - ZERO_C) / 50) * h / 100,
            "weathering_intensity": lambda t, h: sqrt(physical(swing(h), h / 100) * chemical(t - ZERO_C, h * 25))}
for fn, truth in from_air.items():
    case(fn, AIR + " o[0] = khanij_%s(&s);" % fn, SKY, truth)
case("erosion_from_climate", AIR + " o[0] = khanij_erosion_from_climate(&s, a[2], a[3]);", SKY + [dec(0, 90, 1), dec(0, 1, 2)], lambda t, h, s, v: erosion(h * 3 / 5, s, v))

# -- hydrology -------------------------------------------------------------------------------------------------------------
FLUID = "var f: KhanijFluid; f.density = F64_NAN; f.viscosity = F64_NAN; var e = khanij_fluid_%s(a[0], &f); o[0] = ok(e, f.density); o[1] = ok(e, f.viscosity);"
case("fluid_brine", FLUID % "brine", [dec(0, 0.35, 3, 0.35, 0.0, 0.351, -0.001)], lambda s: (1000 + 700 * s, M("0.001") * (1 + M("1.5") * s)) if 0 <= s <= M(0.35) else (NAN, NAN))
case("fluid_sediment_laden", FLUID % "sediment_laden", [dec(0, 0.6, 3, 0.6, 0.0, 0.601, -0.001)], lambda s: (1000 + 1650 * s, M("0.001") * (1 - s / M("0.64")) ** M("-1.6")) if 0 <= s <= M(0.6) else (NAN, NAN))
one("stokes_settling_velocity", [lin(1500, 5000), lin(900, 1100), log(1e-7, 1e-2), log(1e-4, 1), pick(9.81)], lambda s, f, d, v, g: (s - f) * g * d * d / (18 * v))
coded("grain_reynolds_number", [lin(900, 1100), log(1e-4, 10), log(1e-7, 1), log(1e-4, 1)], lambda r, u, d, v: r * u * d / v)
kind("flow_regime", [dec(900, 1100, 0), log(1e-4, 10), log(1e-3, 10), pick(0.001, 0.01)], lambda r, u, d, v: (lambda n: 0 if n < 500 else 1 if n < 2000 else 2)(r * u * d / v))
one("buoyancy_force", [lin(900, 1100), pick(9.81), log(1e-15, 1e3)], lambda r, g, v: r * g * v)
one("sediment_drag_force", [lin(900, 1100), log(1e-4, 100), lin(0.1, 2), log(1e-14, 1)], lambda r, v, c, a: r * v * v * c * a / 2)
coded("terminal_velocity", [log(1e-12, 1e3), pick(9.81), log(1, 1100), lin(0.1, 2), log(1e-14, 1)], lambda m, g, r, c, a: sqrt(2 * m * g / (r * c * a)))
one("darcy_flow", [log(1e-12, 1), log(1e-6, 1), log(1e-2, 1e8)], lambda k, i, a: k * i * a)
one("well_function", [log(1e-30, 700, 1.0, 0.0, 1.5, 2.0, 3.0, 5e-324)], lambda u: e1(u) if u > 0 else INF)
WELL = [signed(1e-6, 10, 0.0), log(1e-7, 1), log(1e-6, 0.4), log(0.01, 1e5, 0.0, -1.0), log(1, 1e10, 0.0)]


def well(f):
    def truth(q, t, s, r, z):
        if not (t > 0 and s > 0 and r >= 0):
            return NAN
        if z <= 0 or q == 0:
            return M(0)
        if r == 0:
            return INF if q > 0 else -INF
        return q / (4 * PI * t) * f(r * r * s / (4 * t * z))
    return truth


one("theis_drawdown", WELL, well(e1))
one("cooper_jacob_drawdown", WELL, well(lambda u: clamp(ln(M("0.5625") / u), 0, INF)))
one("radius_of_influence", [log(1e-7, 1, 0.0), log(1e-6, 0.4), log(1, 1e10, 0.0)], lambda t, s, z: when(t > 0 and s > 0, lambda: sqrt(M("2.25") * t * z / s)))
GRAIN = log(1e-7, 1, 0.0, 4e-4, 1e-6, -1.0)


def erode(d):
    if not d >= 0:
        return NAN
    d = clamp(d, M("1e-6"), INF)
    m = M("4e-4")
    return 10 * sqrt(d) if d >= m else 10 * sqrt(m) * (m / d) ** M("0.4")


def settle(d):
    rg = M("1.65") * G0
    return when(d >= 0, lambda: rg * d * d / (M("1.8e-5") + sqrt(M("0.75") * rg * d * d * d)))


one("hjulstrom_erosion_velocity", [GRAIN], erode)
one("hjulstrom_deposition_velocity", [GRAIN], settle)
kind("transport_regime", [log(1e-7, 1), log(1e-6, 10)], lambda d, v: 2 if v >= erode(d) else 1 if v >= settle(d) else 0)
SHEAR = [log(1e-3, 1e3), lin(1500, 5000), lin(900, 1100), log(1e-6, 1), pick(9.81)]
shields = lambda t, s, f, d, g: t / ((s - f) * g * d)


def critical(d, s, f, v, g):
    x = d * cbrt(g * (s / f - 1) / (v * v))
    return M("0.3") / (1 + M("1.2") * x) - M("0.055") * expm1(M("-0.02") * x)


one("shields_parameter", SHEAR, shields)
one("critical_shields_parameter", [log(1e-6, 1), lin(1500, 5000), lin(900, 1100), log(1e-7, 1e-4, 1e-6), pick(9.81)], critical)
kind("is_grain_mobile", SHEAR, lambda t, s, f, d, g: int(shields(t, s, f, d, g) > critical(d, s, f, M("0.001") / f, g)))

# -- sediment --------------------------------------------------------------------------------------------------------------
one("sediment_production", [lin(0, 1), lin(1500, 3300), log(1, 1e12), log(1e-9, 1e-2)], lambda w, r, a, d: w * r * a * d / 1000)
one("transport_capacity", [log(1e-3, 1e5), log(1e-6, 1), log(1e-4, 1), dec(0.5, 3, 1, 1.5), dec(0.5, 3, 1, 1.0)], lambda q, s, k, a, b: k * q ** a * s ** b * YEAR / 1000)


def budget(a, b, c, t, x, y):
    n = lambda v: clamp(v, 0, INF)
    p = a + b + c
    m = p if p < n(t) else n(t)
    s = n(x) + n(y)
    d = m if m < s else s
    return p, d, m - d, p - m


case("compute_budget", """var s: f64[21];
    var k: f64[6];
    s[1] = a[0]; s[8] = a[1]; s[15] = a[2]; k[1] = a[4]; k[4] = a[5];
    var r: KhanijBudget;
    var e = khanij_compute_budget(&s, 3, a[3], &k, 2, &r);
    o[0] = r.total_production; o[1] = r.total_deposition; o[2] = r.total_export; o[3] = r.net_change;""",
     [dec(0, 1000, 1)] * 3 + [dec(0, 3000, 1, -5.0), dec(0, 1000, 1, -5.0), dec(0, 1000, 1)], budget)
one("sediment_delivery_ratio", [log(1e-6, 1e7, 0.0, -1.0)], lambda a: when(a >= 0, lambda: clamp(M("0.4724") * a ** M("-0.125"), 0, 1) if a > 0 else ONE))
one("denudation_rate", [log(1, 1e10), log(1, 1e13, 0.0), log(1000, 4000, 0.0)], lambda x, a, r: when(a > 0 and r > 0, lambda: x * 1000000 / (r * a)))

# -- stratigraphy ----------------------------------------------------------------------------------------------------------
SEA = "var c: KhanijSeaLevelCycle; c.amplitude_m = a[0]; c.period_years = a[1];"


def tract(p):
    p = p - floor(p)
    return 3 if M("0.25") <= p < M("0.75") else 0 if M("0.75") <= p < M("0.875") else 2 if M("0.125") <= p < M("0.25") else 1


SEAS = [dec(1, 200, 0), log(1e3, 1e8, 100000.0, 41000.0), log(1, 1e9, 0.0, 25000.0, 50000.0, 1e8)]
case("sea_level_at", SEA + " o[0] = khanij_sea_level_at(&c, a[2]);", SEAS, lambda a, p, t: a * sin(2 * PI * fmod(t, p) / p))
kind("classify_systems_tract", [lin(-3, 3, 0.0, 0.125, 0.25, 0.75, 0.875, 1.0, -0.25, -1e-20)], tract)
case("systems_tract_at", SEA + " o[0] = f64_from(khanij_systems_tract_at(&c, a[2]));", SEAS, lambda a, p, t: tract(t / p))
one("accommodation_space", [dec(-200, 200, 1), dec(0, 500, 1)], lambda a, b: a + b)
one("sediment_supply_ratio", [dec(0, 500, 1), dec(0.1, 500, 1)], lambda a, b: a / b)

# -- tectonics -------------------------------------------------------------------------------------------------------------
POLE = "var p: KhanijEulerPole; p.latitude_deg = 0.0; p.longitude_deg = 0.0; p.omega_deg_per_myr = a[0];"
RADIUS = M("6371.0087714")              # km: GRS 80's mean radius R1 (Moritz 1980)
case("plate_velocity", POLE + " o[0] = khanij_plate_velocity(&p, a[1]);", [signed(1e-3, 10), dec(0, 180, 1, 180.0, 90.0, 30.0, 360.0)], lambda w, d: w * RAD * RADIUS * sin(d * RAD))
case("plate_max_velocity", POLE + " o[0] = khanij_plate_max_velocity(&p);", [signed(1e-3, 10)], lambda w: w * RAD * RADIUS)
one("full_spreading_rate", [log(0.1, 200)], lambda h: 2 * h)
case("slab_depth", "var z: KhanijSubductionZone; z.dip_deg = a[0]; z.convergence_rate_mm_yr = 0.0; z.plate_age_ma = 0.0; o[0] = khanij_slab_depth(&z, a[1]);",
     [dec(0, 90, 1, 45.0, 90.0, 89.99), log(1, 1000)], lambda d, x: x * tan(d * RAD) if d < 90 else INF)
one("estimated_slab_dip", [dec(-10, 250, 1, 0.0)], lambda t: clamp(30 + M("0.3") * clamp(t, 0, INF), 0, 80))
one("ocean_floor_age", [log(1, 1e4), log(1, 200, 0.0, -1.0)], lambda d, h: when(h >= 0, lambda: d / h))
one("lithosphere_thickness", [dec(0, 200, 1, 0.0, -1.0)], lambda t: when(t >= 0, lambda: 10 * sqrt(t)))
one("ocean_depth", [dec(0, 200, 1, 0.0, -1.0, 70.0, 70.00000000000001)],
    lambda t: when(t >= 0, lambda: 2500 + 350 * sqrt(t) if t <= 70 else 6400 - 3200 * exp(-t / M("62.8"))))

# -- rock mechanics --------------------------------------------------------------------------------------------------------
MAT = "var m: KhanijMaterial; m.name = \"x\"; m.youngs_modulus = a[0]; m.poisson_ratio = a[1]; m.density = a[2];"
SOLID = [log(1e8, 1e12), dec(0, 0.49, 2, -0.2, 0.499), lin(1000, 6000)]
vp = lambda e, n, r: sqrt(e * (1 - n) / ((1 + n) * (1 - 2 * n) * r))
vs = lambda e, n, r: sqrt(e / (2 * (1 + n) * r))
softer = lambda a, t, z: clamp(1 - M(a) * (t - z), HALF, INF)
case("p_wave_velocity", MAT + " o[0] = khanij_p_wave_velocity(&m);", SOLID, vp)
case("s_wave_velocity", MAT + " o[0] = khanij_s_wave_velocity(&m);", SOLID, vs)
case("vp_vs_ratio", MAT + " o[0] = khanij_vp_vs_ratio(&m);", SOLID, lambda e, n, r: sqrt(2 * (1 - n) / (1 - 2 * n)))
WARM = [dec(-20, 1500, 1), dec(-20, 40, 1)]
case("p_wave_at_temperature", MAT + " o[0] = khanij_p_wave_at_temperature(&m, a[3], a[4]);", SOLID + WARM, lambda e, n, r, t, z: vp(e, n, r) * softer("6.5e-5", t, z))
case("s_wave_at_temperature", MAT + " o[0] = khanij_s_wave_at_temperature(&m, a[3], a[4]);", SOLID + WARM, lambda e, n, r, t, z: vs(e, n, r) * softer("8e-5", t, z))
case("velocity_depth_profile", MAT + """ var e, q, n = khanij_velocity_depth_profile(&m, a[3], a[4], a[5], f64_to(a[6]));
    if (f64_to(a[7]) >= n) { o[0] = 0.0; o[1] = 0.0; o[2] = 0.0; return 0; }
    var t: *KhanijVelocityPoint = _khanij_ptr(q + 24 * f64_to(a[7]));
    o[0] = t.depth_km; o[1] = t.vp; o[2] = t.vs;""",
     SOLID + [dec(-20, 40, 1), dec(5, 60, 1), dec(1, 100, 1), pick(10, 7, 30), pick(0, 1, 2, 3, 5, 7)],
     lambda e, n, r, t, g, z, s, i: (z * i / s, vp(e, n, r) * softer("6.5e-5", g * z * i / s, 0), vs(e, n, r) * softer("8e-5", g * z * i / s, 0)))
coded("poisson_from_velocities", [lin(1000, 9000), lin(500, 5000, 0.0)], lambda p, s: when(s > 0 and p > s, lambda: (p * p - 2 * s * s) / (2 * (p * p - s * s))))
one("elastic_to_p_wave_velocity", [log(1e8, 1e12, 0.0), lin(1000, 6000, 0.0)], lambda e, r: when(e >= 0 and r > 0, lambda: sqrt(M("1.2") * e / r)))
STRESS = "var s: KhanijStress; s.xx = a[0]; s.yy = a[1]; s.zz = a[2]; s.xy = a[3]; s.yz = a[4]; s.zx = a[5];"
TENSOR = [signed(1e4, 1e9, 0.0)] * 6
PHI, COH = lin(0.01, 1.4, 0.5235987755982988), log(1e3, 1e8, 0.0)


def eigen(xx, yy, zz, xy, yz, zx):
    m = (xx + yy + zz) / 3
    a, b, c = xx - m, yy - m, zz - m
    q = (a * a + b * b + c * c) / 6 + (xy * xy + yz * yz + zx * zx) / 3
    if not q > 0:
        return m, m, m
    d = (a * b * c + 2 * xy * yz * zx - a * yz * yz - b * zx * zx - c * xy * xy) / 2
    x = q * q * q - d * d
    t = atan2(sqrt(x) if x > 0 else M(0), d) / 3
    k = 2 * sqrt(q)
    p = m + k * cos(t), m + k * cos(t - 2 * PI / 3), m + k * cos(t + 2 * PI / 3)
    least = (abs(p[0]) + abs(p[2])) * M(2.0 ** -350)        # one that is not 0 is far above this: det is a multiple of 2^-120
    return tuple(M(0) if abs(x) < least else x for x in p)


def safety(*v):
    p = eigen(*v[:6])
    c, f = v[6], v[7]
    s1, s3 = -p[2], -p[0]
    m, d = (s1 + s3) / 2, (s1 - s3) / 2
    if abs(m) < d * M(2.0 ** -350):     # exactly 0: see eigen
        m = M(0)
    n = c * cos(f) + m * sin(f)
    return M(0) if n < 0 else n / d if d > 0 else INF


case("principal_stresses", STRESS + " var e = khanij_principal_stresses(&s, o);", TENSOR, eigen)
case("mohr_coulomb_safety_factor", STRESS + " o[0] = khanij_mohr_coulomb_safety_factor(&s, a[6], a[7]);", TENSOR + [COH, PHI], safety)
PLAIN = [pick(0.0, 0.0, 1e8, -3e6, 123456.789, 2e7)] * 6
case("principal_stresses/exact", STRESS + " var e = khanij_principal_stresses(&s, o);", PLAIN, eigen)
case("mohr_coulomb_safety_factor/exact", STRESS + " o[0] = khanij_mohr_coulomb_safety_factor(&s, a[6], a[7]);", PLAIN + [pick(0.0, 1e6), pick(0.5, 0.6)], safety)
case("mohr_coulomb_failure", STRESS + " o[0] = f64_from(khanij_mohr_coulomb_failure(&s, a[6], a[7]));", TENSOR + [COH, PHI], lambda *v: int(safety(*v) < 1))
one("mohr_coulomb_strength", [COH, PHI, signed(1e4, 1e9)], lambda c, f, n: c + n * tan(f))
case("mohr_coulomb_to_drucker_prager", "var x, y = khanij_mohr_coulomb_to_drucker_prager(a[0], a[1]); o[0] = x; o[1] = y;", [PHI, COH],
     lambda f, c: (2 * sin(f) / (sqrt(3) * (3 - sin(f))), 6 * c * cos(f) / (sqrt(3) * (3 - sin(f)))))


def failure_mode(p, d, c, f, y):
    b = 2 * (c * cos(f) + p * sin(f)) / (1 - sin(f))
    return 2 if d < (b if b < y else y) else 0 if b <= y else 1


kind("classify_failure_mode", [log(1e4, 1e9), log(1e5, 1e10), COH, PHI, log(1e6, 1e9)], failure_mode)


def transition(e, n, r, y, c, f, g):
    k = y * (1 - sin(f)) / 2 - c * cos(f)
    return clamp(k / (r * g * sin(f)), 0, INF) if sin(f) > 0 else INF if k > 0 else M(0)


case("brittle_ductile_depth", MAT + " m.yield_strength = a[3]; o[0] = khanij_brittle_ductile_depth(&m, a[4], a[5], a[6]);",
     SOLID + [log(1e7, 1e9), COH, lin(0.01, 1.4, 0.0), pick(9.81)], transition)
one("infinite_slope_safety_factor", [log(1, 1e6, 0.0), PHI, lin(1e4, 3e4), log(0.01, 100), lin(0.01, 1.5)],
    lambda c, f, w, z, s: (c + w * z * cos(s) * cos(s) * tan(f)) / (w * z * sin(s) * cos(s)) if s <= M(1.5707963267948966) else NAN)
case("weathered_material", MAT + """ m.yield_strength = a[3]; m.ultimate_tensile_strength = a[4]; m.thermal_expansion = a[5];
    var w: KhanijMaterial; var e = khanij_weathered_material(&m, a[6], &w);
    o[0] = w.youngs_modulus; o[1] = w.poisson_ratio; o[2] = w.yield_strength; o[3] = w.ultimate_tensile_strength; o[4] = w.density; o[5] = w.thermal_expansion;""",
     SOLID + [log(1e6, 1e9), log(1e5, 1e8), log(1e-6, 1e-4), dec(0, 1, 2, 0.0, 1.0, 1.5)],
     lambda e, n, r, y, u, x, w: (lambda w: (e * (1 - M("0.9") * w), clamp(n * (1 + M("0.3") * w), -INF, M("0.49")), y * (1 - M("0.95") * w), u * (1 - M("0.95") * w),
                                             r * (1 - M("0.15") * w), x * (1 + HALF * w)))(clamp(w, 0, 1)))


def crumble(e, n, r, y, z, g, k):
    w = (1 - r * g * z / y) / M("0.95")
    return NAN if not k > 0 or w >= 1 else M(0) if w <= 0 else w / k


case("time_to_weathering_failure", MAT + " m.yield_strength = a[3]; var e, x = khanij_time_to_weathering_failure(&m, a[4], a[5], a[6]); o[0] = ok(e, x);",
     SOLID + [log(1e6, 1e9), log(1, 1e5), pick(9.81), log(1e-9, 1, 0.0)], crumble)

# -- bridge ----------------------------------------------------------------------------------------------------------------
one("porosity_to_permeability", [dec(0, 1, 3, 0.0, 1.0, 0.99, 0.999, -0.1, 1.1), log(1e-6, 1e-2)],
    lambda p, d: when(0 <= p <= 1, lambda: d * d * p * p * p / (180 * (1 - p) * (1 - p)) if p < 1 else INF))
one("depth_to_temperature", [dec(-20, 40, 1), dec(0, 1e4, 0), dec(5, 60, 1)], lambda t, z, g: t + g * z / 1000)
one("conductivity_to_heat_flow", [log(0.1, 100), log(1e-4, 1)], lambda k, g: k * g)
case("element_to_oxide", "var x, y = khanij_element_to_oxide(a[0], a[1]); o[0] = x; o[1] = y;", [dec(0, 50, 2), dec(0, 50, 2)], lambda s, a: (s * SIO2 / AW["Si"], a * AL2O3 / (2 * AW["Al"])))
one("grade_to_yield", [dec(0, 100, 3), dec(0, 1, 2, 1.1, -0.1)], lambda g, r: when(0 <= r <= 1, lambda: 10 * g * r))

# -- grid ------------------------------------------------------------------------------------------------------------------
case("dip_direction", "var s: KhanijStrikeDip; s.strike_deg = a[0]; s.dip_deg = 0.0; o[0] = khanij_dip_direction(&s);", [dec(-720, 720, 1, 270.0, 360.0, 1e6, -90.0, 269.9)],
     lambda s: (lambda x: x - 360 * floor(x / 360))(s + 90))
case("column", """var c: *KhanijStratigraphicColumn = khanij_column_new();
    var i = 0;
    while (i < 6) { khanij_column_add_layer(c, "x", a[i], "x"); i = i + 1; }
    if (vec_len(c.layers) != 6) { o[0] = F64_NAN; o[1] = F64_NAN; return 0; }
    var l: *KhanijGeologicLayer = _khanij_ptr(vec_get(c.layers, 5));
    o[0] = khanij_column_thickness(c); o[1] = l.depth_top_m;""", [dec(0, 100, 2)] * 6, lambda *v: (sum(v[1:], v[0]), sum(v[1:5], v[0])))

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
    total = M(0)
    for z, n in zip(v[::2], v[1::2]):
        if n > 0 and int(z) not in ATOMIC_WEIGHTS:
            return NAN
        total = total + (n * M(ATOMIC_WEIGHTS[int(z)]) if n > 0 else M(0))
    return total if total > 0 else NAN


case("formula_molecular_weight", """var f: KhanijFormula;
    var c: *i64 = &f;
    for (var z = 0; z < 119; z = z + 1) { c[z] = 0; }
    for (var i = 0; i < 4; i = i + 1) { var z = f64_to(a[2 * i]); c[z] = c[z] + f64_to(a[2 * i + 1]); }
    var e, x = khanij_formula_molecular_weight(&f); o[0] = ok(e, x);""", [pick(*range(1, 93)), pick(*range(0, 30))] * 4, molar_mass)
