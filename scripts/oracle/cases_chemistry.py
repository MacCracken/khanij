"""What the bridge to kimiya should return, in the form of cases.py.

kimiya's tables are the inputs of the reactions, so they are read from the vendored lib/kimiya.cyr as the decimals that its source writes: the
gate checks khanij's arithmetic on them, not the tables themselves. The rows that khanij replaces, the constants and the ionic radii are written
here from their sources.
"""
import collections
import pathlib
import re

from cases import M, NAN, PI, pick, dec, log, when

SOURCE = (pathlib.Path(__file__).resolve().parents[2] / "lib" / "kimiya.cyr").read_text()


def column(name):
    """The rows of one of kimiya's tables as (its decimal, what its comment names)."""
    body = re.search(r"^var %s: \w+\[\d+\] = \{\n(.*?)^\};" % name, SOURCE, re.S | re.M).group(1)
    return [re.match(r"\s*(-?[\d.]+),\s*# (\S+)", line).groups() for line in body.splitlines()]


# Rows that khanij has from another source than kimiya: Gibbs energy and enthalpy of formation, kJ/mol, and entropy, J/(mol K), at 298.15 K.
# Magnesite: Holland & Powell 1998, J. metamorphic Geol. 16, 309-343, table 5, p. 324; the enthalpy +- 0.7 at 95 % (table 3, p. 319)
OWN = {"MgCO3(s)": {"DELTA_GF_KJ": "-1027.74", "DELTA_HF_KJ": "-1111.59", "S_STANDARD_J": "65.10"}}


def thousandths(name):
    """A column of decimals of at most three places, in thousandths: whole numbers, so that the sums below are exact."""
    rows = [OWN[f][name] if f in OWN else x for x, f in column("KM_THERMOCHEM_" + name)]
    return [int(M(x) * 1000 + M("0.5") * (-1 if x[0] == "-" else 1)) for x in rows]


def atoms(formula):
    """The composition of a formula without its phase, as H2O of H2O(l)."""
    n = collections.Counter()
    for symbol, count in re.findall(r"([A-Z][a-z]?)(\d*)", formula[:formula.rindex("(")]):
        n[symbol] += int(count or 1)
    return n


GIBBS, ENTHALPY, ENTROPY = (thousandths(n) for n in ("DELTA_GF_KJ", "DELTA_HF_KJ", "S_STANDARD_J"))
FORMULAS = [f for _, f in column("KM_THERMOCHEM_DELTA_GF_KJ")]
AT = {f: i + 1 for i, f in enumerate(FORMULAS)}         # kimiya's handles
ROW = pick(*range(1, len(GIBBS) + 1))
AMOUNT = dec(0, 6, 1, 1.0, 2.0, 1e-13, -1.0)

CASES = []

for name, table in (("gibbs_formation", GIBBS), ("enthalpy_formation", ENTHALPY), ("standard_entropy", ENTROPY)):
    CASES.append((name, "var e, x = khanij_%s(thermochem_data_formula(f64_to(a[0]))); o[0] = ok(e, x);" % name, [ROW],
                  lambda h, t=table: M(t[int(h) - 1]) / 1000))


# -- reactions: two products, two reactants --------------------------------------------------------------------------------
def total(table, a, na, b, nb, c, nc, d, nd):
    """In thousandths; a NaN for an infinity against another, or times a tabulated 0."""
    at = lambda h: table[int(h) - 1]
    return na * at(a) + nb * at(b) - nc * at(c) - nd * at(d)


def crossing(h, s):
    return when(s != 0 and h / s > 0, lambda: 1000 * h / s)


def equilibrium(*v):
    far = [k for k in (1, 3, 5, 7) if v[k].inf()]
    if len(far) == 1:                       # the limit as one amount grows: that substance's own quotient
        at = int(v[far[0] - 1]) - 1
        return crossing(M(ENTHALPY[at]), M(ENTROPY[at]))
    return when(not far, lambda: crossing(total(ENTHALPY, *v), total(ENTROPY, *v)))


def spontaneous(*v):
    g = total(GIBBS, *v)
    return -1 if g.nan() else int(g < 0)


SIDES = """var p: f64[4];
    var r: f64[4];
    var q: *i64 = &p;
    var u: *i64 = &r;
    q[0] = thermochem_data_formula(f64_to(a[0])); p[1] = a[1]; q[2] = thermochem_data_formula(f64_to(a[2])); p[3] = a[3];
    u[0] = thermochem_data_formula(f64_to(a[4])); r[1] = a[5]; u[2] = thermochem_data_formula(f64_to(a[6])); r[3] = a[7];
    var e, x = khanij_%s(_khanij_ptr(&p), 2, _khanij_ptr(&r), 2); o[0] = %s(e, x);"""
SPECIES = [ROW, AMOUNT] * 4
for name, table in (("reaction_gibbs", GIBBS), ("reaction_enthalpy", ENTHALPY), ("reaction_entropy", ENTROPY)):
    CASES.append((name, SIDES % (name, "ok"), SPECIES, lambda *v, t=table: total(t, *v) / 1000))
CASES.append(("equilibrium_temperature", SIDES % ("equilibrium_temperature", "ok"), SPECIES, equilibrium))
CASES.append(("is_reaction_spontaneous", SIDES % ("is_reaction_spontaneous", "whole"), SPECIES, spontaneous))


def calcination(s, w, x):
    """CaCO3 -> CaO + CO2 for any amount s other than 0, whatever the amount w of a substance that is on both sides."""
    at = lambda t: t[AT["CaO(s)"] - 1] + t[AT["CO2(g)"] - 1] - t[AT["CaCO3(s)"] - 1]
    return when(s != 0 and not s.inf() and not w.inf(), lambda: M(1000 * at(ENTHALPY)) / at(ENTROPY))


CASES.append(("equilibrium_of_an_amount", """var p: f64[6];
    var r: f64[4];
    var q: *i64 = &p;
    var u: *i64 = &r;
    q[0] = "CaO(s)"; p[1] = a[0]; q[2] = thermochem_data_formula(f64_to(a[2])); p[3] = a[1]; q[4] = "CO2(g)"; p[5] = a[0];
    u[0] = thermochem_data_formula(f64_to(a[2])); r[1] = a[1]; u[2] = "CaCO3(s)"; r[3] = a[0];
    var e, x = khanij_equilibrium_temperature(_khanij_ptr(&p), 3, _khanij_ptr(&r), 2); o[0] = ok(e, x);""",
              [log(1e-20, 1e3, 1e-13, 1.0), log(1e-20, 1e20, 0.0), ROW], calcination))

# -- G = H - T S -----------------------------------------------------------------------------------------------------------
CASES.append(("gibbs_at_temperature", "o[0] = khanij_gibbs_at_temperature(a[0], a[1], a[2]);", [dec(-500, 500, 1), dec(-500, 500, 1), dec(0, 2000, 2, 298.15)],
              lambda h, s, t: when(t >= 0, lambda: h - t * s / 1000)))


def stabler(a, b, t):
    """0 for the first, 1 for the second; phases of one composition, at a temperature."""
    a, b = int(a) - 1, int(b) - 1
    if atoms(FORMULAS[a]) != atoms(FORMULAS[b]) or not t >= 0:
        return -1
    h, s = ENTHALPY[b] - ENTHALPY[a], ENTROPY[b] - ENTROPY[a]
    return int(1000 * h < t * s) if s else int(h < 0)


CASES.append(("stable_polymorph", """var x = thermochem_data_formula(f64_to(a[0]));
    var y = thermochem_data_formula(f64_to(a[1]));
    var e, s = khanij_stable_polymorph(x, y, a[2]);
    o[0] = whole(e, 0);
    if (e == KHANIJ_OK && streq(x, y) == 0) { o[0] = f64_from(streq(s, y)); }
    if (e != KHANIJ_OK && s != 0) { o[0] = -987654321.0; }""",
              [pick(*[AT[f] for f in ("H2O(l)", "H2O(g)", "H2O(l)", "CaO(s)")]), pick(*[AT[f] for f in ("H2O(g)", "H2O(l)", "H2O(g)", "CO2(g)")]),
               dec(0, 740, 2, 298.15, 370.08, 370.09, 0.0)], stabler))

# -- ions ------------------------------------------------------------------------------------------------------------------
# N_A and e: SI 2019, exact; the electric constant: CODATA 2022 (NIST, physics.nist.gov/cuu/Constants). J m/mol
COULOMB = M("6.02214076e23") * M("1.602176634e-19") * M("1.602176634e-19") / (4 * PI * M("8.8541878188e-12"))
CASES.append(("lattice_energy", "var e, x = khanij_lattice_energy(a[0], f64_to(a[1]), f64_to(a[2]), a[3], a[4]); o[0] = ok(e, x);",
              [dec(1, 6, 5, 1.74756, 0.0), pick(1, 2, 3, 4, 0), pick(1, 2, 3, 0), log(1e-10, 1e-9, 0.0), dec(5, 12, 1, 1.0)],
              lambda m, zc, za, r, n: when(m > 0 and zc > 0 and za > 0 and r > 0 and n > 1 and not (m.inf() or r.inf() or n.inf()),
                                           lambda: -COULOMB * m * zc * za / r * (n - 1) / n)))

# Shannon 1976, table 1: effective ionic radii for 6 neighbours, pm; high spin for Fe, Mn and Co. It has no Sn2+
SHANNON = {"Li+1": "76", "Na+1": "102", "K+1": "138", "Rb+1": "152", "Cs+1": "167", "Be+2": "45", "Mg+2": "72", "Ca+2": "100", "Sr+2": "118", "Ba+2": "135",
           "Al+3": "53.5", "Fe+2": "78", "Fe+3": "64.5", "Cu+1": "77", "Cu+2": "73", "Zn+2": "74", "Ag+1": "115", "F-1": "133", "Cl-1": "181", "Br-1": "196",
           "I-1": "220", "O-2": "140", "S-2": "184", "Mn+2": "83", "Ni+2": "69", "Co+2": "74.5", "Cr+3": "61.5", "Ti+4": "60.5", "Pb+2": "119"}
IONS = [ion for _, ion in column("KM_IONIC_RADII_CHARGE")]
CASES.append(("ionic_radius", """var h = f64_to(a[0]);
    var e, x = khanij_ionic_radius(ionic_radius_symbol(h), ionic_radius_charge(h)); o[0] = ok(e, x);""", [pick(*range(1, len(IONS) + 1))],
              lambda h: M(SHANNON[IONS[int(h) - 1]]) if IONS[int(h) - 1] in SHANNON else NAN))
