"""What the bridge to kimiya should return, in the form of cases.py: the exact result on kimiya's tabulated decimals.

The tables are read from the vendored lib/kimiya.cyr as the decimals that its source writes, so the gate checks khanij's arithmetic on
them, not the tables themselves.
"""
import pathlib
import re

from cases import M, NAN, pick, dec, log

SOURCE = (pathlib.Path(__file__).resolve().parents[2] / "lib" / "kimiya.cyr").read_text()


def column(name):
    body = re.search(r"^var %s: f64\[\d+\] = \{\n(.*?)^\};" % name, SOURCE, re.S | re.M).group(1)
    return [re.match(r"\s*(-?[\d.]+)", line).group(1) for line in body.splitlines()]


def constant(name):
    return M(re.search(r"^const %s = ([\d.]+);" % name, SOURCE, re.M).group(1))


GIBBS, ENTHALPY, ENTROPY = (column("KM_THERMOCHEM_" + n) for n in ("DELTA_GF_KJ", "DELTA_HF_KJ", "S_STANDARD_J"))
K_E, N_A, E = constant("KM_COULOMB_CONSTANT"), constant("KM_AVOGADRO"), constant("KM_ELEMENTARY_CHARGE")
ROW = pick(*range(1, len(GIBBS) + 1))
AMOUNT = dec(0, 6, 1, 1.0, 2.0)

CASES = []


def total(table, a, na, b, nb, c, nc, d, nd):
    at = lambda h: M(table[int(h) - 1])
    return na * at(a) + nb * at(b) - nc * at(c) - nd * at(d)


def equilibrium(*v):
    h, s = total(ENTHALPY, *v), total(ENTROPY, *v)
    if abs(s) < M("1e-10"):
        return NAN
    t = 1000 * h / s
    return t if t > 0 else NAN


for name, table in (("gibbs_formation", GIBBS), ("enthalpy_formation", ENTHALPY), ("standard_entropy", ENTROPY)):
    CASES.append((name, "var e, x = khanij_%s(thermochem_data_formula(f64_to(a[0]))); o[0] = ok(e, x);" % name, [ROW], lambda h, t=table: M(t[int(h) - 1])))

SIDES = """var p: f64[4];
    var r: f64[4];
    var q: *i64 = &p;
    var u: *i64 = &r;
    q[0] = thermochem_data_formula(f64_to(a[0])); p[1] = a[1]; q[2] = thermochem_data_formula(f64_to(a[2])); p[3] = a[3];
    u[0] = thermochem_data_formula(f64_to(a[4])); r[1] = a[5]; u[2] = thermochem_data_formula(f64_to(a[6])); r[3] = a[7];
    var e, x = khanij_%s(_khanij_ptr(&p), 2, _khanij_ptr(&r), 2); o[0] = ok(e, x);"""
SPECIES = [ROW, AMOUNT] * 4
for name, table in (("reaction_gibbs", GIBBS), ("reaction_enthalpy", ENTHALPY), ("reaction_entropy", ENTROPY)):
    CASES.append((name, SIDES % name, SPECIES, lambda *v, t=table: total(t, *v)))
CASES.append(("equilibrium_temperature", SIDES % "equilibrium_temperature", SPECIES, equilibrium))
CASES.append(("gibbs_at_temperature", "o[0] = khanij_gibbs_at_temperature(a[0], a[1], a[2]);", [dec(-500, 500, 1), dec(-500, 500, 1), dec(0, 2000, 2, 298.15)],
              lambda h, s, t: h - t * s / 1000))
CASES.append(("stable_polymorph", """var x = thermochem_data_formula(f64_to(a[0]));
    var y = thermochem_data_formula(f64_to(a[1]));
    var e, s = khanij_stable_polymorph(x, y, a[2]);
    o[0] = f64_from(streq(s, y)); if (streq(x, y) == 1) { o[0] = 0.0; }""", [ROW, ROW, dec(0, 2000, 2, 298.15)],
              lambda a, b, t: int(M(ENTHALPY[int(b) - 1]) - M(ENTHALPY[int(a) - 1]) < t * (M(ENTROPY[int(b) - 1]) - M(ENTROPY[int(a) - 1])) / 1000)))
CASES.append(("lattice_energy", "var e, x = khanij_lattice_energy(a[0], f64_to(a[1]), f64_to(a[2]), a[3], a[4]); o[0] = ok(e, x);",
              [dec(1, 6, 5, 1.74756, 0.0), pick(1, 2, 3, 4), pick(1, 2, 3), log(1e-10, 1e-9, 0.0), dec(5, 12, 1, 1.0)],
              lambda m, zc, za, r, n: -K_E * N_A * m * zc * za * E * E / r * (1 - 1 / n) if m > 0 and r > 0 and n > 1 else NAN))
