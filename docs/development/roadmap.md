# Khanij Roadmap

> **Khanij** is the geology and mineralogy crate. Math foundations come from [hisab](https://github.com/MacCracken/hisab). Chemistry integration is via [kimiya](https://github.com/MacCracken/kimiya).

## 1. Scope

Khanij owns **earth-science simulation**: geology, mineralogy, crystallography, rock mechanics, radiometric dating, ore economics, sedimentology, tectonics, and geothermal processes. It provides the domain models and formulas; consumers decide what to do with them (render terrain, run simulations, grade deposits).

Khanij does NOT own:
- **Math primitives** → hisab (vectors, geometry, numerical methods)
- **Chemistry** → kimiya (reactions, elements, bonding)
- **Fluid dynamics** → pravash (SPH, shallow-water, buoyancy)
- **Solid mechanics** → dravya (stress, strain, material properties)
- **Thermodynamics** → ushma (heat transfer, phase transitions)
- **Weather / climate** → badal (precipitation, erosion forcing)

## 2. Completed — V0.1.0

| Aspect | Detail |
|--------|--------|
| Modules | 24 — crystallography, crystal, dating, formula, geochemistry, geothermal, glaciology, grid, hydrology, hydrothermal, mineral, ore, rock_mechanics, rock, sediment, soil, stability, stratigraphy, tectonics, texture, timescale, volcanic, weathering, logging |
| Integrations | 5 optional AGNOS features (chemistry/kimiya, fluids/pravash, mechanics/dravya, thermodynamics/ushma, weather/badal) + hisab (always-on) |
| Tests | 693 total — 374 unit, 28 integration, 291 doc-tests |
| Benchmarks | 111 (criterion) |
| Examples | 4 |
| CI/CD | Full pipeline |

## 2b. Completed — 1.1.1 (P(-1) hardening)

| Aspect | Detail |
|--------|--------|
| Toolchain | MSRV 1.100, edition 2024; kimiya 1.2, pravash 1.3, ushma 1.4, dravya 1.2.1, badal 1.1.1 |
| Audit | Every module reviewed against its cited sources; ~80 findings, each fixed or recorded below |
| Accuracy | USDA texture triangle, NRCS pH classes, Le Bas TAS polygons, ICS chart v2026/06, K-Ar branching ratio, IUGS Rb-87 λ, Cuffey & Paterson Glen A, Parsons & Sclater plate model, Jaeger intrusion cooling/aureole, Soulsby–Whitehouse θ_cr, Ferguson–Church settling, Palandri & Kharaka rates, general d-spacing |
| Robustness | No panics in library code (grid, formula parser depth/overflow, capped allocations); NaN propagates instead of becoming extremes; validated types validate on deserialization |
| Tests | 838 total — 503 unit, 28 integration, 307 doc-tests; each feature tested alone |
| Benchmarks | 147 (criterion, `black_box`ed inputs) |

## 3. Engineering Backlog

### P1 — Deferred from the 1.1.1 audit

- [ ] Magma viscosity: replace the uncalibrated SiO₂–T index with Giordano, Russell & Dingwell (2008) (oxides + H₂O)
- [ ] Precambrian eras and periods (Ediacaran etc.) in `timescale`; `Era::eon()` is Phanerozoic-only
- [ ] Error-weighted York regression for isochrons (MSWD, age uncertainty)
- [ ] `try_*` variants (or documented NaN classes) for the remaining enum classifiers (`classify_grain_size`, `classify_sorting`, `classify_ridge`, `classify_magma`, `classify_alteration`, `classify_facies`, `classify_ph`)
- [ ] Crustal velocity profile with the pressure (crack-closure) effect; dynamic moduli for the rock presets
- [ ] Hydrothermal alteration zoning with pH and fluid/rock ratio, not temperature alone
- [ ] Full RUSLE (R, K, LS, C, P factors) alongside the relative `erosion_rate` index
- [ ] Shields-based (depth-dependent) erosion threshold as an alternative to the Hjulström fit
- [ ] `well_function`: O(1) series / continued-fraction evaluation (today ~2000 `exp` calls, accurate to 6e-13)
- [ ] Rock cycle: transitions currently `None` (sedimentary + weathering, metamorphic + metamorphism, igneous + melting)
- [ ] Ridge classes: cite boundaries; consider "superfast" naming
- [ ] Trim dependency features (pravash `shallow` unused; ushma default features)

### P1 — Breaking changes queued for 2.0

- [ ] `#[non_exhaustive]` on `SoilFertility`, `AlterationZone`, `FailureMode`, `TransportRegime`
- [ ] Private `GeologicGrid::nx`/`ny` with getters; `set` returning `Result`
- [ ] Owned `TimeInterval::name` (`Cow<'static, str>`) and `WeatheringReaction` fields so both deserialize from any input
- [ ] `CrystalVisualization::system` as `CrystalSystem` instead of a Debug string
- [ ] Rename `ice_velocity_depth_integrated` (it is the surface velocity)

### P1 — Post-V0.1 Hardening

- [ ] Expand mineral database (currently ~15 presets → target 50+)
- [ ] Expand rock presets (currently ~13 → target 30+)
- [ ] Property-based testing (proptest) for numerical stability
- [ ] Fuzz testing for formula parser
- [ ] Coverage target: 80%+

### P1 — Consumer Integration Gaps

- [ ] kiran integration for procedural terrain generation from geological models
- [ ] joshua integration for geological simulation scenarios
- [ ] Sediment transport coupling with pravash SPH solver

### P2 — Domain Completeness

- [ ] Petrology module (metamorphic reactions, phase diagrams)
- [ ] Structural geology (faults, folds, stereographic projection)
- [ ] Geophysics (gravity, magnetics, resistivity)
- [ ] Paleontology (fossil classification, biostratigraphy)
- [ ] Economic geology (resource estimation, geostatistics)

### P3 — Advanced / Demand-Gated

- [ ] 3D geological modeling
- [ ] Stratigraphic forward modeling
- [ ] Basin modeling
- [ ] Reactive transport coupling (with kimiya + pravash)

### P3 — Infrastructure

- [ ] `cargo semver-checks` in CI
- [ ] Benchmark regression CI gate
- [ ] Coverage gate in CI (80% threshold)

## Cross-Crate Bridges

- [x] `bridge.rs` module — primitive-value conversions for cross-crate geology (1.1.0)
- [x] **dravya bridge**: Mohs → Vickers hardness; rock porosity → permeability (Kozeny–Carman); elastic moduli → P-wave velocity
- [ ] **dravya bridge**: Mohs hardness → yield strength estimate
- [x] **ushma bridge**: depth (m), geothermal gradient → subsurface temperature; thermal conductivity → heat flow
- [x] **kimiya bridge**: element weight % → oxide weight % (SiO₂, Al₂O₃); ore grade → extraction yield
- [ ] **kimiya bridge**: element percentages → chemical formula

## Soorat Integration

- [x] `integration/soorat.rs` module — feature-gated `soorat-compat` (1.1.0)
- [x] **Geologic grid visualization**: rock type / age maps from `GeologicGrid`
- [x] **Crystal structure**: lattice vectors from unit cell parameters
- [ ] **Crystal structure**: atom positions (the field exists but is always empty)
- [x] **Stratigraphic column**: layer sequence with thickness, rock type, age
- [ ] **Stratigraphic column**: build directly from a `StratigraphicColumn` (needs layer ages)
- [x] **Strike/dip markers**: orientation data at map positions

## 4. Consumer Crates

| Consumer | What it uses |
|----------|-------------|
| **kiran** | Terrain generation from rock/soil types, mineral textures |
| **joshua** | Geological simulation: tectonics, erosion, volcanic events |
| **badal** | Weathering rates as climate feedback, glaciology coupling |
| **pravash** | Sediment properties for transport simulation |
| **kimiya** | Mineral compositions, geochemical reactions |

## 5. Boundary with Other Crates

| Feature | khanij | other |
|---------|--------|-------|
| Mineral hardness, density, crystal system | Yes | — |
| Rock classification & presets | Yes | — |
| Radiometric dating formulas | Yes | — |
| Ore grade & economic valuation | Yes | — |
| Weathering & erosion models | Yes | badal (climate forcing) |
| Geothermal gradient | Yes | ushma (heat transfer math) |
| Soil mechanics (bearing, compaction) | Yes | dravya (stress-strain) |
| Sediment transport in fluid | — | pravash (SPH solver) |
| Chemical element data | — | kimiya |
| Vector / matrix math | — | hisab |
| Grid & spatial indexing | Yes (geological grids) | hisab (geometry primitives) |
| Hydrothermal alteration | Yes | kimiya (reactions), ushma (heat) |
| Volcanic eruption dynamics | Yes (models) | pravash (fluid flow) |
