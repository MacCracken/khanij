"""What the bridge to kimiya should return, in the form of cases.py.

kimiya's tables are the inputs of the reactions, so they are read from the vendored lib/kimiya.cyr as the decimals that its source writes: the
gate checks khanij's arithmetic on them, not the tables themselves. The rows that khanij replaces, the constants and the ionic radii are written
here from their sources.
"""
import collections
import pathlib
import re
from decimal import Decimal

from cases import M, NAN, PI, pick, dec, log, when

SOURCE = (pathlib.Path(__file__).resolve().parents[2] / "lib" / "kimiya.cyr").read_text()


def column(name):
    """The rows of one of kimiya's tables as (its decimal, what its comment names)."""
    body = re.search(r"^var %s: \w+\[\d+\] = \{\n(.*?)^\};" % name, SOURCE, re.S | re.M).group(1)
    return [re.match(r"\s*(-?[\d.]+),\s*# (\S+)", line).groups() for line in body.splitlines()]


# -- the rows that khanij has from other sources than kimiya ----------------------------------------------------------------
# In the order Gibbs energy and enthalpy of formation, kJ/mol, and entropy, J/(mol K), at 298.15 K and 1 bar, with the source's decimals.
# What no source prints is worked out here from what they do print.
COLUMNS = ("DELTA_GF_KJ", "DELTA_HF_KJ", "S_STANDARD_J")
T0, GAS, CALORIE = Decimal("298.15"), Decimal("8.314462618"), Decimal("4.184")
# Cox, Wagman & Medvedev 1989, CODATA Key Values for Thermodynamics: S of the elements, C as graphite, S rhombic and Br2 liquid; sulfate's H
# and S
CARBON, H2, O2, SULFUR = (Decimal(x) for x in ("5.74", "130.680", "205.152", "32.054"))
N2, F2, CL2, BR2, ZINC = (Decimal(x) for x in ("191.609", "202.791", "223.081", "152.21", "41.63"))
SULFATE = Decimal("-909.34") - T0 * (Decimal("18.50") - SULFUR - 2 * O2 - H2) / 1000


def formed(enthalpy, entropy, elements):
    """A row whose source prints no Gibbs energy: dG = dH - T (S - the elements' S), to the decimals of its enthalpy."""
    h, s = Decimal(enthalpy), Decimal(entropy)
    return str((h - T0 * (s - elements) / 1000).quantize(h)), enthalpy, entropy


def one_bar(calories):
    """An entropy printed in cal/(mol K) for a gas at 1 atm, in J/(mol K) at 1 bar."""
    return "%.2f" % (Decimal(calories) * CALORIE + GAS * Decimal("1.01325").ln())


# Barite. Gibbs energy: Ba2+ of Parker 1995, table 11, p. 1033, and sulfate, less the solubility, log K = -9.98 at 25 C (Blount 1977, Am.
# Mineral. 62, 942-957, table 6, p. 950). Entropy: USGS Bulletin 2131, p. 28. Enthalpy: from these two, with Parker's S of barium, 62.47
BARITE = Decimal("%.2f" % (Decimal("-557.60") + SULFATE - GAS * T0 * Decimal(10).ln() * Decimal("9.98") / 1000))
# Ethane's and propane's entropies: Chao, Wilhoit & Zwolinski 1973, J. Phys. Chem. Ref. Data 2, 427, tables 6 and 15, pp. 433 and 436. n-Butane's,
# for its equilibrium mixture of trans and gauche: Chen, Wilhoit & Zwolinski 1975, J. Phys. Chem. Ref. Data 4, 859, table 8, p. 863
ETHANE, PROPANE, BUTANE = one_bar("54.76"), one_bar("64.58"), one_bar("74.07")
# Nitric acid: CODATA's nitrate ion (as printed in Chemical Thermodynamics 15, p. 58) less the heat of solution, -7954 cal (Parker 1965, NSRDS-NBS 2,
# table XXI, p. 66). Ammonium chloride: the ions of the Active Thermochemical Tables 1.228 less the heat of solution, 3.542 kcal (Vanderzee 1972, as those
# tables list it)
NITRIC = "%.2f" % (Decimal("-206.850") + Decimal("7.954") * CALORIE)
SALMIAC = "%.2f" % (Decimal("-133.059") + Decimal("-166.989") - Decimal("3.542") * CALORIE)
OWN = {
    # Rand, Palmer, Fuger & Gajda 2024, Chemical Thermodynamics 15, OECD Nuclear Energy Agency No. 7626, table III-1, pp. 46 and 47
    "MgCO3(s)": ("-1028.409", "-1112.200", "65.100"),
    "Na2CO3(s)": ("-1045.450", "-1129.250", "135.000"),
    "NaHCO3(s)": ("-851.175", "-949.000", "102.000"),
    # Grenthe et al. 2020, Chemical Thermodynamics 14, OECD Nuclear Energy Agency No. 7500, table 14-3, p. 612
    "K2O(s)": ("-321.171", "-361.700", "96.000"),
    # The same table, pp. 610 and 611
    "KCl(s)": ("-408.539", "-436.461", "82.570"),
    "KNO3(s)": ("-394.027", "-494.000", "132.900"),
    "Na2O(s)": ("-375.770", "-414.570", "75.040"),
    # Gurvich et al. 1996, J. Phys. Chem. Ref. Data 25, 1211, table 3-15, p. 1260, where the minus sign of the Gibbs energy is missing
    "NaOH(s)": ("-379.651", "-425.800", "64.430"),
    # CODATA, as printed in Chemical Thermodynamics 15, table IV-1, pp. 70 and 56
    "K(s)": ("0", "0", "64.680"),
    "S(rhombic)": ("0", "0", "32.054"),
    # Robie & Hemingway 1995, U.S. Geological Survey Bulletin 2131, pp. 25, 15 and 6
    "CaCO3(s)": ("-1128.5", "-1207.4", "91.7"),
    "CaO(s)": ("-603.1", "-635.1", "38.1"),
    "Ca(s)": ("0", "0", "42.90"),
    # Hemingway 1990, Am. Mineral. 75, 781-790, table 6, p. 788
    "Fe2O3(s)": ("-744.273", "-826.230", "87.40"),
    # Parker 1995, J. Phys. Chem. Ref. Data 24, 1023-1036, table 11, p. 1033
    "BaCO3(s)": ("-1134.37", "-1213.03", "112.10"),
    # Chase 1998, NIST-JANAF Thermochemical Tables, p. 1019
    "CuO(s)": ("-128.292", "-156.063", "42.594"),
    # Enthalpy: CODATA, as above, p. 64. Entropy: Robie, Haselton & Hemingway 1989, J. Chem. Thermodyn. 21, 743
    "ZnO(s)": formed("-350.46", "43.16", ZINC + O2 / 2),
    "BaSO4(s)": (str(BARITE), "%.2f" % (BARITE + T0 * (Decimal("132.2") - Decimal("62.47") - SULFUR - 2 * O2) / 1000), "132.2"),
    # Enthalpies: Ruscic & Bross 2026, Active Thermochemical Tables 1.228, doi 10.17038/CSE/3703591. Entropies: Wagman et al. 1982, J. Phys. Chem.
    # Ref. Data 11, suppl. 2, p. 2-92; as above; Martin & Andon 1982, by Domalski & Hearing 1996, J. Phys. Chem. Ref. Data 25, 1, p. 45
    "C2H2(g)": formed("228.23", "200.94", 2 * CARBON + H2),
    "C3H8(g)": formed("-104.98", PROPANE, 3 * CARBON + 4 * H2),
    "CH3COOH(l)": formed("-483.58", "158.0", 2 * CARBON + 2 * H2 + O2),
    # Entropies of the next ones: Gurvich, Veyts & Alcock 1991, by McBride, Zehe & Gordon 2002, NASA/TP-2002-211556, table B1, p. 14; as above; as
    # above; Chao, Hall, Marsh & Wilhoit 1986, J. Phys. Chem. Ref. Data 15, 1369, table 19, p. 1395; Carlson & Westrum 1971 and Haida, Suga &
    # Seki 1977, by Domalski & Hearing 1996, pp. 24 and 52
    "CH4(g)": formed("-74.500", "186.371", CARBON + 2 * H2),
    "C2H6(g)": formed("-84.02", ETHANE, 2 * CARBON + 3 * H2),
    "C4H10(g)": formed("-125.50", BUTANE, 4 * CARBON + 5 * H2),
    "HCHO(g)": formed("-109.226", "218.76", CARBON + H2 + O2 / 2),
    "CH3OH(l)": formed("-238.55", "127.19", CARBON + 2 * H2 + O2 / 2),
    "C2H5OH(l)": formed("-277.35", "159.86", 2 * CARBON + 3 * H2 + O2 / 2),
    # Chase 1998, p. 1603; Gurvich et al. 1989, by Burkholder et al. 2025, JPL Publication 25-1, table 7-2, p. 7-3; CODATA, by Chemical
    # Thermodynamics 15, p. 59, and 14, p. 150
    "NO(g)": formed("91.191", "210.758", (N2 + O2) / 2),
    "NO2(g)": formed("34.119", "240.17", N2 / 2 + O2),
    "NH3(g)": formed("-45.537", "192.77", (N2 + 3 * H2) / 2),
    "HF(g)": formed("-272.695", "173.779", (H2 + F2) / 2),
    # Enthalpy: the same tables, 1.130, chosen by Paulechka & Kazakov 2024, J. Phys. Chem. A 128, 1339-1357, table 4. Entropy: CODATA, p. 151
    "HBr(g)": formed("-35.69", "198.700", (H2 + BR2) / 2),
    # Entropies: Wagman et al. 1982, pp. 2-65 and 2-68
    "HNO3(l)": formed(NITRIC, "155.60", (H2 + N2 + 3 * O2) / 2),
    "NH4Cl(s)": formed(SALMIAC, "94.6", (N2 + 4 * H2 + CL2) / 2),
    # Goldberg et al. 2015, J. Chem. Thermodyn. 81, 184-226, p. 221
    "C6H12O6(s)": ("-907.87", "-1273.04", "209.2"),
}


def thousandths(name):
    """A column of decimals of at most three places, in thousandths: whole numbers, so that the sums below are exact."""
    rows = [OWN[f][COLUMNS.index(name)] if f in OWN else x for x, f in column("KM_THERMOCHEM_" + name)]
    return [int(M(x) * 1000 + M("0.5") * (-1 if x[0] == "-" else 1)) for x in rows]


def atoms(formula):
    """The composition of a formula without its phase, as H2O of H2O(l)."""
    n = collections.Counter()
    for symbol, count in re.findall(r"([A-Z][a-z]?)(\d*)", formula[:formula.rindex("(")]):
        n[symbol] += int(count or 1)
    return n


GIBBS, ENTHALPY, ENTROPY = (thousandths(n) for n in COLUMNS)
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
