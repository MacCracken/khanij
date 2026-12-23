# Getting started with khanij

## Take the library

In your `cyrius.cyml`:

```toml
[deps]
stdlib = ["string", "fmt", "alloc", "vec", "str", "syscalls", "io", "math", "ganita", "fnptr", "result", "atomic", "bayan", "float_text", "freelist"]

[deps.khanij]
git = "https://github.com/MacCracken/khanij.git"
tag = "2.0.0"
modules = ["dist/khanij.cyr"]
```

`cyrius deps` puts the bundle in `lib/`, and `include "lib/khanij.cyr"` takes it. For khanij's
warnings, add `"sakshi"` to the list, build with `-D KHANIJ_LOGGING` and run with `KHANIJ_LOG=warn`. The [bridges](bridges.md) to kimiya and
pravash are two more bundles.

## Call it

A function that can refuse gives a code and a value. The value beside an error is a NaN, never a plausible number:

```cyrius
var e, age = khanij_c14_age(0.35);            # 35 % of the modern carbon-14
if (e != KHANIJ_OK) { return 1; }
fmt_float(age, 0);                            # 8679.0
println(" years");

e, age = khanij_c14_age(-1.0);
if (e == KHANIJ_OK) { return 1; }
println(khanij_error_text(e));
```

One that returns a struct fills yours, and leaves it alone when it refuses:

```cyrius
var gold: KhanijOreDeposit;
if (khanij_ore_deposit_init(&gold, "Gold", KHANIJ_DEPOSIT_VEIN, 0.008, 150.0, 500000.0) != KHANIJ_OK) { return 1; }
var tonnes: f64 = khanij_ore_contained_metal(&gold);
fmt_float(tonnes, 1);                         # 4000.0
println(" t of gold");
```

A classifier gives an enum's number, or `KHANIJ_NONE` when no class fits:

```cyrius
if (khanij_classify_tas(72.0, 8.5) != KHANIJ_TAS_RHYOLITE) { return 1; }
var nothing: f64 = F64_NAN;
if (khanij_classify_magma(nothing) != KHANIJ_NONE) { return 1; }
```

Formulas may have subscripts, hydrates and solid solutions:

```cyrius
var f: KhanijFormula;
if (khanij_formula_parse("CaSO₄·2H₂O", &f) != KHANIJ_OK) { return 1; }
if (khanij_formula_count(&f, "O") != 6) { return 1; }
var e, weight = khanij_formula_molecular_weight(&f);
if (e != KHANIJ_OK) { return 1; }
fmt_float(weight, 3);                         # 172.164
println(" g/mol");
```

Every type goes to JSON and back, in the documents that khanij 1.1.1 wrote:

```cyrius
var cell: *KhanijUnitCell = khanij_unit_cell_halite();
var e, text = khanij_to_json(KHANIJ_JSON_UNIT_CELL, cell);
if (e != KHANIJ_OK) { return 1; }
println(text);
var e2, back = khanij_from_json(KHANIJ_JSON_UNIT_CELL, text, strlen(text));
if (e2 != KHANIJ_OK) { return 1; }
```

The [examples](../examples/) are whole programs, each with the output it must print.

## Work on it

```sh
cyrius deps --features chemistry,fluids    # lib/, with the bridges' libraries
cyrius test                                # the suites
bash scripts/gates.sh                      # everything CI runs; needs python3, MPFR, qemu-aarch64 and wine
```

To add a function: write it in its module, with its source and its unit in the comment. Write its formula again, from the source and not from
the code, as a case of `scripts/oracle/cases.py`. Then regenerate and run:

```sh
cyrius distlib --all                       # ends with 1, for the bridges (ADR 004)
python3 -I -B scripts/oracle/truth.py --probe tests/probe_core.cyr
python3 -I -B scripts/oracle/truth.py --golden tests/golden_core.cyr
bash scripts/gates.sh truth suites
```

A function that misses the limit is repaired; the limit stays ([ADR 002](../adr/002-truth-and-bits.md)).
