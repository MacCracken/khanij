# From khanij 1.1.1 (Rust) to 2.0.0 (Cyrius)

2.0.0 is written in Cyrius. Every public item of the crate has a counterpart; what a call looks like has changed, and some results have, where
1.1.1 was not accurate. The [register of divergences](../adr/003-divergences.md) has each of those with both values.

[Getting started](getting-started.md) has the manifest and first calls.

## What the forms became

| Rust | Cyrius |
|---|---|
| `Some(x)`, `Ok(x)` | `var e, x = f(…);` with `e == KHANIJ_OK` |
| `None`, `Err(_)` | `e` is a `KHANIJ_ERR_*`, and `x` a NaN. `khanij_error_text(e)` says it in words |
| `Option<Enum>` | the enum's number, or `KHANIJ_NONE` |
| `Mineral::quartz()` | `var m: KhanijMineral; khanij_mineral_quartz(&m);` |
| `UnitCell::halite()` | `var c: *KhanijUnitCell = khanij_unit_cell_halite();` |
| `RockType::Igneous` | `KHANIJ_ROCK_IGNEOUS`; other enums alike, by their module |
| `format!("{:?}", rock_type)` | `khanij_to_json(KHANIJ_JSON_ROCK_TYPE, rock_type)`, the name in quotes |
| `serde_json::to_string(&v)`, `from_str` | `khanij_to_json(type, v)`, `khanij_from_json(type, text, length)`; the documents are the same |
| a Cargo feature | nothing to turn on: the formulas of `thermodynamics`, `fluids`, `mechanics`, `weather` and `soorat-compat` are in the core. What needs kimiya or pravash itself is a [bridge](bridges.md) |
| feature `logging`, `KHANIJ_LOG` | `-D KHANIJ_LOGGING`, `KHANIJ_LOG`: off, error, warn, info, debug or trace, or `khanij=` and one of them |

Another free function keeps its name behind `khanij_`, with the arguments in the same order. A slice is a pointer and a count, and a struct
that a function makes goes to a pointer at the end. `isostatic_rebound_time` no longer takes the depression, which it did not use.

## What was renamed

| Rust 1.1.1 | khanij 2.0.0 |
|---|---|
| `MohsHardness::new(x)`, `.value()` | `khanij_mohs_check(x)`, and the hardness is the `f64` itself |
| `MohsHardness::{scratches, to_vickers, to_knoop, from_vickers}` | `khanij_mohs_scratches`, `khanij_mohs_to_vickers`, `khanij_mohs_to_knoop`, `khanij_mohs_from_vickers` |
| `Formula::parse`, `.count`, `.to_atom_pairs()` | `khanij_formula_parse`, `khanij_formula_count`, and `f.counts[z]` by atomic number |
| `MajorOxides::{total, is_valid, total_alkali, asi}` | `khanij_oxides_total`, `khanij_oxides_is_valid`, `khanij_oxides_total_alkali`, `khanij_oxides_asi` |
| `MajorOxides::{tas_classification, shand_classification}` | `khanij_oxides_tas`, `khanij_oxides_shand` |
| `MajorOxides::{mg_number, mg_number_total_iron}` | `khanij_oxides_mg_number`, `khanij_oxides_mg_number_total_iron` |
| `Rock::new`, `granite_material()` and the like | `khanij_rock_init`, `khanij_material_granite` and the like |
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
| `ice_velocity_depth_integrated` | `khanij_ice_surface_velocity`, which is what it computed |
| `EulerPole::{velocity_mm_yr, max_velocity_mm_yr}` | `khanij_plate_velocity`, `khanij_plate_max_velocity` |
| `SubductionZone::{slab_depth_km, estimated_dip_from_age}` | `khanij_slab_depth`, `khanij_estimated_slab_dip` |
| `ocean_depth_m` | `khanij_ocean_depth` |
| `WalthersLaw::lateral_equivalent` | `khanij_walther_lateral_equivalent`; the empty type is gone |
| `GeologicGrid::{new, try_new, set, try_set, get, fill}` | `khanij_grid_new`, `khanij_grid_set`, `khanij_grid_get`, `khanij_grid_fill`; both report a refusal |
| `StratigraphicColumn::{add_layer, try_add_layer, layers, total_thickness, layer_at_depth}` | `khanij_column_add_layer`, `column.layers`, `khanij_column_thickness`, `khanij_column_layer_at_depth` |
| `GeologicGridVisualization::from_grid`, `CrystalVisualization::from_unit_cell` | `khanij_grid_view`, `khanij_crystal_view`; a crystal's `system` is the enum, not text |
| `StratColumnVisualization::from_layers`, `StrikeDipMarker::new` | `khanij_column_view`, `khanij_strike_dip_marker` |
| `fluids::brine`, `fluids::sediment_laden`, `fluids::GROUNDWATER` | `khanij_fluid_brine`, `khanij_fluid_sediment_laden`, `khanij_fluid_groundwater` |
| `element_to_oxide_pct`, `grade_to_yield_kg_per_tonne` | `khanij_element_to_oxide`, `khanij_grade_to_yield` |
| `Mineral::molecular_weight` | `khanij_mineral_molecular_weight`, without kimiya |
| `logging::init` | `khanij_log_init` |

## What to check in your program

- **A class can now be missing.** A NaN or a negative size gave Rust's last class; it gives `KHANIJ_NONE`.
- **An impossible input gives a NaN.** Rust gave 0, or held the value in range. A sum over such results now shows it.
- **Stored results** computed with 1.1.1 differ most in ages from small ratios, radiocarbon ages (1.6e-5), glacier flow (up to 1.1e-3) and
  conductivities of soils (up to 15 %).
