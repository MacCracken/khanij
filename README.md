# Khanij

**Khanij** (खनिज — Sanskrit for "mineral, born from mining") is the geology and mineralogy library of the
[AGNOS](https://github.com/MacCracken) science stack, written in [Cyrius](https://github.com/MacCracken/cyrius).

It has minerals and crystals, rocks and soils, radiometric dating, geochemistry, ore economics, tectonics, volcanoes and ice, groundwater,
sediment, geothermal heat and rock mechanics. The library's goal is accuracy: every function is held to one error limit against exact
arithmetic, and gives the same bits on every target.

## Quick start

```toml
[deps.khanij]
git = "https://github.com/MacCracken/khanij.git"
tag = "2.1.0"
modules = ["dist/khanij.cyr"]
```

```cyrius
# half the carbon-14 is left
var e, age = khanij_c14_age(0.5);
if (e != KHANIJ_OK) { return 1; }
fmt_float(age, 0);                            # 5700.0
println(" years");

# potassium–argon, with the branching ratio
e, age = khanij_isotope_age(KHANIJ_K40_AR40, 0.005974);
if (e != KHANIJ_OK) { return 1; }
fmt_float(age / 1000000.0, 1);                # 100.0
println(" Ma");
if (khanij_period_at_age(150.0) != KHANIJ_PERIOD_JURASSIC) { return 1; }

# gypsum
var f: KhanijFormula;
if (khanij_formula_parse("CaSO4·2H2O", &f) != KHANIJ_OK) { return 1; }
if (khanij_formula_count(&f, "O") != 6) { return 1; }

# the rock cycle
if (khanij_rock_cycle_next(KHANIJ_ROCK_IGNEOUS, KHANIJ_PROCESS_WEATHERING) != KHANIJ_ROCK_SEDIMENTARY) { return 1; }
```

[Getting started](docs/guides/getting-started.md) has the whole manifest and more calls. If you come from the Rust crate, read
[the migration guide](docs/guides/migration-2.0.md).

## What it promises

- **One error limit.** For every numerical function the error is at most 16 times what the rounding of its inputs and its result allows, for
  every finite input and not only for ordinary ones. The figure was fixed before anything was measured and is never raised; the worst seen is
  3.6 ([ADR 002](docs/adr/002-truth-and-bits.md)).
- **The same bits** on x86_64 Linux, aarch64 Linux and x86_64 Windows.
- **No plausible nonsense.** A question without an answer gets an error code, a NaN or `KHANIJ_NONE`, never a number. `KHANIJ_NONE` is −1, which a
  bare `if` takes for a yes: compare a yes-or-no answer with 1.
- **Sources.** Each formula names its own in `src/`, and each constant that is one source's. The presets of rocks and materials, and the Vickers
  values of the Mohs minerals but fluorite's, are typical round figures and say so. Where the Rust crate or an earlier khanij 2.0 differed from the
  sources, the [register](docs/adr/003-divergences.md) shows the values side by side.

What it does not promise: that a simplified model is right about a particular rock. Such models say so in their comments, and the
[roadmap](docs/development/roadmap.md) lists better ones.

## Bundles

| Bundle | Needs | Has |
|---|---|---|
| `dist/khanij.cyr` | the standard library | everything but the bridges below |
| `dist/khanij-chemistry.cyr` | kimiya, hisab | reactions, stable polymorphs, lattice energies, ionic radii |
| `dist/khanij-fluids.cyr` | pravash | khanij's fluids and a surface-water run for the fluid simulation |
| `dist/khanij-mechanics.cyr` | dravya | rocks and stresses as the material science has them, and back |
| `dist/khanij-weather.cyr` | badal, hisab | the state of the air from the weather library, and back |

The [overview](docs/architecture/overview.md) has the modules, and [the guide to the bridges](docs/guides/bridges.md) their manifests.

## Development

```sh
cyrius deps --features chemistry,fluids,mechanics,weather
cyrius test
bash scripts/gates.sh        # everything CI runs: accuracy, three targets, fuzzing, benches, documents
```

`rust-old/` is the Rust crate, kept as text. Nothing here builds it.

## License

khanij is free software under the GNU General Public License, version 3 only (GPL-3.0-only). [LICENSE](LICENSE) has its text.
