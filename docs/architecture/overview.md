# Architecture

## Module Map

| Module | Feature | Lines | Key Types | Purpose |
|--------|---------|-------|-----------|---------|
| `crystal` | always | 75 | `CrystalSystem` | 7 crystal system classifications with symmetry order |
| `crystallography` | always | 616 | `UnitCell`, `MillerIndex` | Unit cell geometry, Bragg diffraction, d-spacing |
| `dating` | always | 731 | `IsotopeSystem`, `IsochronPoint` | Radiometric dating (U-Pb, K-Ar, Rb-Sr, C-14), isochron ages |
| `error` | always | 44 | `KhanijError`, `Result<T>` | Shared error types via thiserror |
| `formula` | always | 587 | `Formula` | Mineral formula parser (e.g. `"CaCO3"` to element-count map), validated against the periodic table |
| `geochemistry` | always | 996 | `MajorOxides`, `TasClassification`, `AsiClassification` | Major oxide analysis, TAS classification, Mg#, Rayleigh fractionation |
| `glaciology` | always | 536 | `GlacierType` | Glen's flow law, basal sliding, mass balance, isostatic adjustment |
| `grid` | always | 683 | `GeologicGrid`, `GeologicLayer`, `GeologicUnit`, `StratigraphicColumn`, `StrikeDip` | 2D geologic grid, stratigraphic columns, structural orientation |
| `hydrothermal` | always | 306 | `HydrothermalConditions`, `AlterationZone` | Hydrothermal ore formation, metal solubility, alteration zones |
| `mineral` | always | 762 | `Mineral`, `MohsHardness`, `Luster` | Mineral properties, hardness scale, luster classification |
| `ore` | always | 596 | `OreDeposit`, `DepositType`, `ResourceCategory`, `TonnageGradePoint` | Ore deposit modeling, cutoff grade, NPV, tonnage-grade curves |
| `rock` | always | 513 | `Rock`, `RockType`, `GeologicalProcess` | Rock classification, bulk density, porosity, rock cycle transitions |
| `sediment` | always | 423 | `SedimentSource`, `SedimentSink`, `BudgetResult` | Source-to-sink sediment budget, transport capacity, denudation rate |
| `soil` | always | 1182 | `SoilProfile`, `SoilHorizon`, `SoilComposition`, `SoilTexture`, `SoilOrder`, `SoilFertility`, `SoilPhClass`, `HorizonType` | USDA soil classification, texture, hydraulic conductivity, CEC |
| `stratigraphy` | always | 500 | `SystemsTract`, `SeaLevelCycle`, `DepositionalEnvironment`, `WalthersLaw`, `ParasequenceBoundary` | Sequence stratigraphy, sea-level cycles, accommodation space |
| `tectonics` | always | 460 | `BoundaryType`, `EulerPole`, `SubductionZone`, `RidgeType` | Plate tectonics, Euler poles, spreading rates, ocean floor age |
| `texture` | always | 461 | `GrainSize`, `IgneousTexture`, `MetamorphicFabric`, `Roundness`, `Sorting` | Petrographic texture, Wentworth scale, phi/mm conversion |
| `timescale` | always | 793 | `Eon`, `Era`, `Period`, `Epoch`, `TimeInterval`, `StratigraphicPosition` | Geologic timescale with absolute age ranges (Ma) |
| `volcanic` | always | 517 | `Vei`, `MagmaType`, `MagmaComposition` | VEI classification, magma viscosity, eruption columns, pyroclastic flows |
| `weathering` | always | 671 | (free functions) | Physical/chemical weathering rates, erosion modeling |
| `stability` | `chemistry` | 334 | (free functions) | Gibbs free energy, mineral polymorph stability via kimiya |
| `geothermal` | `thermodynamics` | 724 | `MetamorphicFacies` | Heat flow, thermal gradients, metamorphic facies via ushma |
| `hydrology` | `fluids` | 1018 | `TransportRegime` | Darcy flow, Shields parameter, Hjulstrom, well drawdown via pravash |
| `rock_mechanics` | `mechanics` | 1248 | `FailureMode` | Seismic velocities, Mohr-Coulomb failure, slope stability via dravya |
| `logging` | `logging` | 25 | (init function) | tracing-subscriber setup with `KHANIJ_LOG` env filter |
| `bridge` | always | 228 | (free functions) | Primitive-value conversions for dravya, ushma, kimiya quantities |
| `integration::soorat` | `soorat-compat` | 287 | `GeologicGridVisualization`, `CrystalVisualization`, `StratColumnVisualization`, `StrikeDipMarker` | Visualization data for soorat |

**Total**: ~15,500 lines across 28 source files (+ `lib.rs`).

## Design Principles

- **Flat library crate** -- no workspace, no internal binaries. All modules live under `src/`.
- **Feature-gating for optional AGNOS dependencies** -- consumers pull only what they need. The core 20 modules are always available; 5 modules require feature flags.
- **f64 precision throughout** -- geology and geophysics demand double precision for age calculations, pressure-temperature modeling, and coordinate transforms.
- **`#[must_use]` on pure functions** -- compile-time enforcement that callers use computed results.
- **`#[non_exhaustive]` on enums** -- public enums (`CrystalSystem`, `RockType`, `DepositType`, `BoundaryType`, `SoilTexture`, `Vei`, etc.) are non-exhaustive, allowing future variants without breaking changes. Four predate the rule and stay exhaustive until 2.0, since adding the attribute is itself a breaking change: `SoilFertility`, `AlterationZone`, `FailureMode`, `TransportRegime`.
- **All public types derive `Serialize` + `Deserialize`** -- every struct and enum is serde-ready for JSON/TOML/etc. interchange (`WeatheringReaction` and `TimeInterval` borrow `'static` data, so the former is serialize-only and the latter deserializes only from `'static` input).
- **Validated types stay valid through serde** -- types with validating constructors (`MohsHardness`, `SoilComposition`, `Rock`, `OreDeposit`, `GeologicGrid`, `StratigraphicColumn`) deserialize via `#[serde(try_from = ...)]`, so invalid JSON is rejected instead of bypassing the constructor.
- **hisab for numerical methods** -- integration and root-finding come from the AGNOS math crate (e.g. the Theis well function). Closed forms are used where they exist (the weathering, NPV and viability integrals), and the error function needed by the Jaeger conduction solutions is a private Abramowitz & Stegun 7.1.26 implementation, since hisab has none.
- **tracing for instrumentation** -- structured logging on multi-step computations.
- **`Option<T>` over panics** -- fallible operations return `Option` or `Result` rather than panicking. `MohsHardness::new` and `Formula::parse` return `Option`, `GeologicGrid::try_set` returns `Result`, lookup functions return `Option`. No library code path panics: out-of-range grid access returns `None`, oversized inputs are capped (`MAX_CUTOFF_STEPS`, `MAX_PROFILE_STEPS`), formula nesting is limited to 16 levels.
- **NaN propagates** -- numeric functions return NaN (or `None`) for NaN input rather than letting `f64::min`/`max` turn it into a plausible-looking extreme. Enum classifiers expect finite input; where NaN handling is defined it is documented (`classify_vei`, `classify_tas` / `try_classify_tas`, `classify_failure_mode`, `transport_regime`, `classify_systems_tract`).
- **Sign conventions** -- functions taking a dravya `StressTensor` use dravya's tension-positive convention; scalar normal stresses and confining pressures are compression-positive (see `rock_mechanics`).
- **thiserror for errors** -- `KhanijError` variants use thiserror derive, keeping error handling idiomatic.

## Data Flow

```
               Core types                          Processes
          ┌──────────────┐               ┌─────────────────────┐
          │  mineral      │               │  weathering          │
          │  crystal      │──────────────>│  sediment            │
          │  rock         │               │  volcanic            │
          │  soil         │               │  tectonics           │
          │  formula      │               │  glaciology          │
          └──────────────┘               │  hydrothermal        │
                                          └─────────────────────┘
                                                    │
          ┌──────────────┐                          │
          │  Time/Class   │                          │
          │  timescale    │<─────────────────────────┘
          │  dating       │
          │  texture      │
          │  geochemistry │
          │  stratigraphy │
          └──────────────┘

          ┌──────────────┐
          │  Spatial       │
          │  grid          │
          └──────────────┘

          ┌──────────────────────────────────────────┐
          │  Feature-gated extensions                  │
          │                                            │
          │  stability     ← chemistry  (kimiya)       │
          │  geothermal    ← thermodynamics (ushma)    │
          │  hydrology     ← fluids (pravash)          │
          │  rock_mechanics← mechanics (dravya)        │
          │  weathering*   ← weather (badal)           │
          └──────────────────────────────────────────┘

  * weathering has both always-on functions and weather-gated extensions
```

All modules import `crate::error`. Core modules do not import each other. Feature-gated modules extend core functionality by combining khanij's domain types with external AGNOS crate capabilities.

## Feature Independence

Each optional feature can be enabled independently. No cross-feature imports exist:

- `chemistry` enables `stability` and extends `mineral` and `weathering` with kimiya thermochemistry -- does not require `thermodynamics` or `fluids`.
- `thermodynamics` enables `geothermal` with ushma heat transfer -- does not require `chemistry` or `fluids`.
- `fluids` enables `hydrology` with pravash fluid dynamics -- does not require `chemistry` or `thermodynamics`.
- `mechanics` enables `rock_mechanics` with dravya material science -- does not require any other optional feature.
- `weather` extends `weathering` with badal atmospheric state -- does not require any other optional feature.
- `logging` enables tracing-subscriber output -- orthogonal to all science features.

A consumer can use `--features chemistry` without pulling in ushma, pravash, dravya, or badal, and vice versa. The `hydrothermal` module is always available despite its name -- it does not require any feature flag.

Default features: none. All optional features are opt-in.

## Dependencies

### Required

| Crate | Purpose |
|-------|---------|
| `hisab` | Numerical methods -- integration, interpolation, special functions (AGNOS crate) |
| `serde` | Serialization for all public types |
| `thiserror` | Derive `Error` for `KhanijError` |
| `tracing` | Structured instrumentation |

### Optional (feature-gated)

| Crate | Feature | Purpose |
|-------|---------|---------|
| `kimiya` | `chemistry` | Thermochemistry database, Gibbs energy, dissolution kinetics (AGNOS crate) |
| `ushma` | `thermodynamics` | Heat transfer, thermal state functions (AGNOS crate) |
| `pravash` | `fluids` | Fluid dynamics, buoyancy, shallow-water modeling (AGNOS crate) |
| `dravya` | `mechanics` | Material properties, stress tensors, failure criteria (AGNOS crate) |
| `badal` | `weather` | Atmospheric state, climate parameters (AGNOS crate) |
| `tracing-subscriber` | `logging` | Log output formatting and env-based filtering |

### Dev-only

| Crate | Purpose |
|-------|---------|
| `criterion` | Benchmarking |
| `serde_json` | Test serialization round-trips |
