# From khanij 1.1.1 (Rust) to 2.0 (Cyrius)

khanij 2.0 is written in Cyrius. Every public item of the crate has a counterpart; what a call looks like has changed, and some results have, where
1.1.1 was not accurate. The [register of divergences](../adr/003-divergences.md) has each of those with the values side by side.

If you come from khanij 2.0.0 or 2.0.1, only the results have changed: read [2.0.0 to 2.0.1](#from-200-to-201) and
[2.0.1 to 2.0.2](#from-201-to-202). From 2.0.2 nothing changes: 2.1.0 [adds two bridges](#from-202-to-210).

[Getting started](getting-started.md) has the manifest and first calls.

## What the forms became

| Rust | Cyrius |
|---|---|
| `Some(x)`, `Ok(x)` | `var e, x = f(…);` with `e == KHANIJ_OK` |
| `None`, `Err(_)` | `e` is a `KHANIJ_ERR_*`, and `x` a NaN. `khanij_error_text(e)` says it in words |
| `Option<Enum>` | the enum's number, or `KHANIJ_NONE` |
| `Option<&T>`, from `GeologicGrid::get`, `StratigraphicColumn::layer_at_depth`, `SoilProfile::a_horizon` and `b_horizon` | a pointer alone, 0 for none |
| `bool` | 1, 0, or `KHANIJ_NONE` (−1) for a question without an answer. A bare `if` takes −1 for a yes: compare with 1 |
| `Mineral::quartz()` | `var m: KhanijMineral; khanij_mineral_quartz(&m);` |
| `UnitCell::halite()` | `var c: *KhanijUnitCell = khanij_unit_cell_halite();` |
| `RockType::Igneous` | `KHANIJ_ROCK_IGNEOUS`; other enums alike, by their module |
| `format!("{:?}", rock_type)` | `khanij_to_json(KHANIJ_JSON_ROCK_TYPE, rock_type)`, the name in quotes |
| `serde_json::to_string(&v)`, `from_str` | `khanij_to_json(type, v)`, `khanij_from_json(type, text, length)`; the documents are the same. A NaN or an infinity, which 1.1.1 wrote as null and could not read, is refused, and so is a map with a cell size that is not positive or a unit of negative age. An error has no document |
| a Cargo feature | nothing to turn on: the formulas of `thermodynamics`, `fluids`, `mechanics`, `weather` and `soorat-compat` are in the core. What needs a type of kimiya, pravash, dravya or badal is a [bridge](bridges.md) |
| feature `logging`, `KHANIJ_LOG` | `-D KHANIJ_LOGGING`, a call of `khanij_log_init()` at the start, and `KHANIJ_LOG`: off, error, warn, info, debug or trace, or `khanij=` and one of them. `off` silences fatal events too; without `KHANIJ_LOG` the application's own level stays |
| memory that Rust frees | what is allocated stays until its arena is reset ([memory](getting-started.md#memory)) |

Another free function keeps its name behind `khanij_`, with the arguments in the same order. A slice is a pointer and a count, and a struct
that a function makes goes to a pointer at the end; only a constructor, `khanij_*_init`, takes the struct first. `isostatic_rebound_time` no longer
takes the depression, which it did not use.

A method is `khanij_`, the type's name in lower case with underscores, and the method's: `UnitCell::is_cubic` is `khanij_unit_cell_is_cubic`,
`Mineral::parsed_formula` is `khanij_mineral_parsed_formula`, `Epoch::period` is `khanij_epoch_period`. These keep the method's name alone:
`khanij_symmetry_order`, `khanij_dip_direction`, `khanij_sea_level_at`, `khanij_classify_systems_tract` and `khanij_systems_tract_at`. The others
are in the table. A constant is `KHANIJ_` and its name; one of a module of constants has what it is in front: `KHANIJ_CONDUCTIVITY_GRANITE`,
`KHANIJ_SPECIFIC_HEAT_BASALT`, `KHANIJ_STORATIVITY_UNCONFINED_SAND`, `KHANIJ_HYDRAULIC_GRAVEL`, `KHANIJ_PRECIPITATION_GOLD`.

## What was renamed

| Rust 1.1.1 | khanij 2.0 |
|---|---|
| `MohsHardness::new(x)`, `.value()` | `khanij_mohs_check(x)`, and the hardness is the `f64` itself |
| `MohsHardness::{scratches, to_vickers, to_knoop, from_vickers}` | `khanij_mohs_scratches`, `khanij_mohs_to_vickers`, `khanij_mohs_to_knoop`, `khanij_mohs_from_vickers` |
| `Formula::parse`, `.count`, `.to_atom_pairs()` | `khanij_formula_parse`, `khanij_formula_count`, and `f.counts[z]` by atomic number |
| `Formula::molecular_weight`, `Formula::to_molecule`, `Mineral::molecule` | `khanij_formula_molecular_weight` in the core; `khanij_formula_to_molecule` and `khanij_mineral_molecule` in the [bridge to kimiya](bridges.md) |
| `MajorOxides::{total, is_valid, total_alkali, asi}` | `khanij_oxides_total`, `khanij_oxides_is_valid`, `khanij_oxides_total_alkali`, `khanij_oxides_asi` |
| `MajorOxides::{tas_classification, shand_classification}` | `khanij_oxides_tas`, `khanij_oxides_shand` |
| `MajorOxides::{mg_number, mg_number_total_iron}` | `khanij_oxides_mg_number`, `khanij_oxides_mg_number_total_iron` |
| `Rock::new`, `granite_material()` and the like | `khanij_rock_init`, `khanij_material_granite` and the like, which fill a `KhanijMaterial`; `khanij_material_to_dravya` makes dravya's of it |
| a dravya `Material` for `p_wave_velocity`, `s_wave_velocity`, `weathered_material` and the others that take one | a `KhanijMaterial`, which `khanij_material_from_dravya` makes of dravya's; the compressive strength, which 1.1.1 read from its `yield_strength`, is an argument |
| a dravya `StressTensor` for `mohr_coulomb_failure` and `mohr_coulomb_safety_factor` | a `KhanijStress`, which `khanij_stress_from_dravya` makes of dravya's |
| a badal `AtmosphericState` for `weathering_intensity`, `freeze_thaw_cycles` and the three `*_from_climate` | a `KhanijAtmosphere`, which `khanij_atmosphere_from_badal` makes of badal's |
| `brittle_ductile_transition_depth` | `khanij_brittle_ductile_depth` |
| `OreDeposit::{new, contained_metal, gross_revenue, stripping_ratio}` | `khanij_ore_deposit_init`, `khanij_ore_contained_metal`, `khanij_ore_gross_revenue`, `khanij_ore_stripping_ratio` |
| `SoilComposition::{new, texture}` | `khanij_soil_composition_init`, `khanij_soil_texture` |
| `SoilOrder::{typical_environment, fertility}` | `khanij_soil_order_environment`, `khanij_soil_order_fertility` |
| `SoilHorizon::thickness_cm` | `khanij_soil_horizon_thickness` |
| `SoilProfile::{a_horizon, b_horizon, total_depth_cm, classify_order}` | `khanij_soil_profile_horizon` with the horizon's type, `khanij_soil_profile_depth`, `khanij_soil_profile_classify` |
| `hydraulic_conductivity_mm_hr` | `khanij_hydraulic_conductivity` |
| `IsotopeSystem::{decay_constant, half_life_years, useful_range, branching_fraction, age}` | `khanij_isotope_decay_constant`, `khanij_isotope_half_life_years`, `khanij_isotope_useful_range`, `khanij_isotope_branching_fraction`, `khanij_isotope_age` |
| `TimeInterval::{duration_ma, contains_age}` | `khanij_interval_duration`, `khanij_interval_contains` |
| `GrainSize::range_mm` | `khanij_grain_size_range` |
| `WEATHERING_REACTIONS` | `khanij_weathering_reaction_at(i, &out)` |
| `ice_velocity_depth_integrated` | `khanij_ice_surface_velocity`, which is what it computed |
| `EulerPole::{velocity_mm_yr, max_velocity_mm_yr}` | `khanij_plate_velocity`, `khanij_plate_max_velocity` |
| `SubductionZone::{slab_depth_km, estimated_dip_from_age}` | `khanij_slab_depth`, `khanij_estimated_slab_dip` |
| `ocean_depth_m` | `khanij_ocean_depth` |
| `WalthersLaw::lateral_equivalent` | `khanij_walther_lateral_equivalent`; the empty type is gone |
| `GeologicGrid::{new, try_new, set, try_set, get, fill}` | `khanij_grid_new`, `khanij_grid_set`, `khanij_grid_get`, `khanij_grid_fill`; all but `get` report a refusal. The names of a unit are kept as pointers, not copied |
| `StratigraphicColumn::{add_layer, try_add_layer, layers, total_thickness, layer_at_depth}` | `khanij_column_add_layer`, `column.layers`, `khanij_column_thickness`, `khanij_column_layer_at_depth` |
| `GeologicGridVisualization::from_grid`, `CrystalVisualization::from_unit_cell` | `khanij_grid_view`, `khanij_crystal_view`; a crystal's `system` is the enum, not text |
| `StratColumnVisualization::from_layers`, `StrikeDipMarker::new` | `khanij_column_view`, `khanij_strike_dip_marker` |
| `fluids::{brine, sediment_laden, GROUNDWATER, LAVA}` | `khanij_fluid_brine`, `khanij_fluid_sediment_laden`, `khanij_fluid_groundwater`, `khanij_fluid_lava` |
| `element_to_oxide_pct`, `grade_to_yield_kg_per_tonne` | `khanij_element_to_oxide`, `khanij_grade_to_yield` |
| `Mineral::molecular_weight` | `khanij_mineral_molecular_weight`, without kimiya |
| `logging::init` | `khanij_log_init` |

## What to check in your program

- **A class can now be missing.** A NaN or something impossible gave Rust's last class; it gives `KHANIJ_NONE`.
- **A yes-or-no answer can be missing too**, and −1 is true in a bare `if`. Compare with 1: `khanij_is_economically_viable`,
  `khanij_mohr_coulomb_failure`, `khanij_is_grain_mobile`, `khanij_is_spontaneous`, `khanij_interval_contains`, `khanij_mohs_scratches`,
  `khanij_soil_profile_has_horizon`, the four `khanij_unit_cell_is_*` and the bridge's `khanij_is_reaction_spontaneous`.
- **An impossible input gives a NaN or a code.** Rust gave 0, or held the value in range. A sum over such results now shows it. Read the code of
  `khanij_compute_budget`: when it refuses, the struct is not filled.
- **Units.** Friction angles are in radians, so 30 is refused. The heat functions take kelvins, so a negative temperature is refused. An analysis
  has weight percents, so an oxide outside 0 to 102 refuses all of it; for amounts in another unit use `khanij_mg_number`,
  `khanij_alumina_saturation_index` and `khanij_classify_shand`, which take any one unit of mass.
- **A picrite needs its MgO.** `khanij_classify_tas` does not give one; `khanij_oxides_tas` does.
- **A solid solution has no one molar mass.** Those of olivine, apatite and topaz are `KHANIJ_ERR_DOMAIN`; ask for an end member.
- **Horizons** have depths counted down from the top of the soil. One noted from −5 to 0 cm is refused.
- **Stored results** computed with 1.1.1 differ most in ages from small ratios, radiocarbon ages (0.52 %), Sm–Nd ages (0.25 %), glacier flow (up to
  1.1e-3), the conductivities and the available water of soils, hardness from Mohs 3 to 5 and every Knoop number, and the class of trachytes,
  phonolites and rhyolites on the TAS diagram. A stored rock material keeps the tensile strength of its 1.1.1 preset, 170 MPa for granite, now 12: take the
  preset again.

## From 2.0.0 to 2.0.1

No function, struct field, enum value or document that a 2.0.0 program uses is gone. `KhanijGeologicGrid` has a new last field, `count`. What can
differ is in the [changelog](../../CHANGELOG.md): constants whose source was replaced, answers to impossible input, and yes-or-no answers that can be
`KHANIJ_NONE`. A Cooper–Jacob drawdown past its radius is a NaN, where `khanij_theis_drawdown` answers; ice above 0 °C has no rate factor; and
K–Ar in microcline and sanidine and Rb–Sr in K-feldspars are `KHANIJ_ERR_NOT_FOUND`, since no source that was read has them, and so is the radius of
Sn²⁺, which Shannon (1976) refuses to give.

## From 2.0.1 to 2.0.2

Nothing in the interface changes. The chemistry bridge gives other energies and entropies for 35 substances, calcite, lime, magnesite, hematite,
methane and ammonia among them, and so for every reaction with one. The [changelog](../../CHANGELOG.md) has them side by side. A program that puts
kimiya's own `lookup_thermochem` and khanij's functions into one sum should take all of its numbers from one of the two.

## From 2.0.2 to 2.1.0

Nothing that a program of 2.0.2 uses has changed. Two bundles are new, for dravya and badal ([the bridges](bridges.md)).

If you come from Rust 1.1.1's `mechanics` feature: its presets put a rock's compressive strength where dravya has the yield strength, and a figure
above it, which was no rock's, where dravya has the tensile strength. `khanij_material_to_dravya` gives the tensile strength for both, as dravya
asks of what breaks without yielding: granite has 12 MPa there, and had 150 and 170. What dravya
decides by a strength therefore refuses a rock under pressure far earlier: ask `khanij_mohr_coulomb_failure` there
([more](bridges.md#mechanics-on-dravya)).
