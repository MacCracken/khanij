# Getting started with khanij

## Take the library

In your `cyrius.cyml`:

```toml
[deps]
stdlib = ["string", "fmt", "alloc", "vec", "str", "syscalls", "io", "math", "ganita", "fnptr", "result", "atomic", "bayan", "float_text", "freelist"]

[deps.khanij]
git = "https://github.com/MacCracken/khanij.git"
tag = "2.1.0"
modules = ["dist/khanij.cyr"]
```

`cyrius deps` puts the bundle in `lib/`, and `include "lib/khanij.cyr"` takes it. For khanij's
warnings, add `"sakshi"` to the list, build with `-D KHANIJ_LOGGING`, and call `khanij_log_init()` once, after `alloc_init()` and before
starting threads; nothing is logged before it. The level is `warn` unless the environment has `KHANIJ_LOG`. The [bridges](bridges.md) to kimiya,
pravash, dravya and badal are bundles of their own.

## Call it

A function that can refuse gives a code and a value. The value beside an error is a NaN, never a plausible number:

```cyrius
var e, age = khanij_c14_age(0.35);            # 35 % of the modern carbon-14
if (e != KHANIJ_OK) { return 1; }
fmt_float(age, 0);                            # 8633.0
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

A yes-or-no function gives 1, 0, or `KHANIJ_NONE` for a question without an answer. `KHANIJ_NONE` is −1, and a bare `if` takes that for a yes, so
compare with 1:

```cyrius
if (khanij_mohs_scratches(7.0, 3.0) != 1) { return 1; }             # quartz scratches calcite
if (khanij_mohs_scratches(50.0, 3.0) != KHANIJ_NONE) { return 1; }  # 50 is no Mohs hardness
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

A formula with alternatives, such as (Mg,Fe)₂SiO₄, has no one molar mass: ask for an end member, `Mg2SiO4` or `Fe2SiO4`.

Every type of data goes to JSON and back, in the documents that khanij 1.1.1 wrote. What could not be read back, as a NaN, is refused:

```cyrius
var cell: *KhanijUnitCell = khanij_unit_cell_halite();
var e, text = khanij_to_json(KHANIJ_JSON_UNIT_CELL, cell);
if (e != KHANIJ_OK) { return 1; }
println(text);
var e2, back = khanij_from_json(KHANIJ_JSON_UNIT_CELL, text, strlen(text));
if (e2 != KHANIJ_OK) { return 1; }
```

The [examples](../examples/) are whole programs, each with the output it must print.

## Memory

Numbers and classes allocate nothing. These do, from the allocator of the standard library: the unit cells and Miller indices that are returned
as pointers, the rock presets for their minerals, `khanij_grid_new`, `khanij_grid_set`, `khanij_grid_fill`, `khanij_column_new` and
`khanij_column_add_layer`, the views of `soorat`, `khanij_tonnage_grade_curve`, `khanij_velocity_depth_profile`, `khanij_weathered_material`
for its name, `khanij_to_json`, `khanij_from_json`, and a molecule in the bridge to kimiya. A refused allocation is `KHANIJ_ERR_OUT_OF_MEMORY`, or a pointer of 0 from what gives a pointer alone.

Nothing of it is freed piece by piece. A program that makes maps or documents in a loop gives them an arena, made once, and resets it when it is
done with them:

```cyrius
var room = arena_allocator(65536);
for (var i = 0; i < 1000; i = i + 1) {
    if (alloc_push(room) != 0) { return 1; }
    var cell: *KhanijUnitCell = khanij_unit_cell_quartz();
    var e, text = khanij_to_json(KHANIJ_JSON_UNIT_CELL, cell);
    alloc_pop();
    if (e != KHANIJ_OK) { return 1; }
    reset_via(room);                          # cell and text are gone
}
```

`alloc_push` refuses once a thread has been started.

## Work on it

```sh
cyrius deps --features chemistry,fluids,mechanics,weather    # lib/, with the bridges' libraries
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

For a function in the bridge to kimiya, add `--cases cases_chemistry` and name `tests/probe_chemistry.cyr` and `tests/golden_chemistry.cyr`. A
function that misses the limit is repaired; the limit stays ([ADR 002](../adr/002-truth-and-bits.md)).
