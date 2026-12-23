# Khanij Roadmap

## 1. Scope

khanij owns the vocabulary and the formulas of the solid earth: geology, mineralogy, crystallography, rock mechanics, radiometric dating, ore
economics, sediment, tectonics, geothermal heat. It does not own:

- **Math** → hisab, ganita (elementary functions), pramana (distributions, special functions)
- **Chemistry** → kimiya · **Fluid dynamics** → pravash · **Solid mechanics** → dravya · **Heat transfer** → ushma · **Weather** → badal

## 2. Completed

| Version | What |
|---|---|
| 0.1.0 | 24 modules in Rust |
| 1.1.1 | the audit against sources (P(-1)); 147 benches, 838 tests |
| 2.0.0 | the port to Cyrius under one error limit, with the same bits on three targets |

2.0.0 also closed these items of 1.1.1's backlog: a "none" for every classifier; W(u) by series and continued fraction; private or checked access to
grids; JSON both ways for every type; the crystal system as an enum; the honest name of the ice surface velocity; fuzzing of the formula parser.

## 3. Better models

The port took each simplified model as it is documented. These would describe rocks better. Each is a new function beside the old one, with its
source, its truth case and its row in the changelog.

| Model today | Its limit | Better |
|---|---|---|
| `khanij_magma_viscosity` | an uncalibrated index of SiO₂ and T | Giordano, Russell & Dingwell (2008): ten oxides, H₂O and F |
| `khanij_isochron_age` | ordinary least squares, no uncertainties | York et al. (2004) regression with errors in both ratios, MSWD, age error |
| `khanij_classify_alteration` | temperature alone | zoning by temperature, pH and K⁺/H⁺, fluid to rock ratio |
| `khanij_metal_solubility`, `khanij_estimated_ore_grade` | relative indices | complexes of chloride and bisulphide with their constants |
| `khanij_classify_facies` | boxes in pressure and temperature | fields bounded by reactions, then pseudosections |
| `khanij_erosion_rate` | a relative index | RUSLE's R, K, LS, C and P |
| `khanij_estimated_slab_dip` | a heuristic; dip hardly follows age | the observed dips of each trench (Slab2) |
| `khanij_lithosphere_thickness` | 10·√age, no limit | the plate model that the ocean depth already uses |
| `khanij_velocity_depth_profile`, `khanij_p_wave_at_temperature` | temperature alone | the closing of cracks under pressure; dynamic moduli |
| `khanij_hjulstrom_erosion_velocity` | a line through a band of ±50 % | Shields's threshold at a depth, from the critical number already here |
| `khanij_fluid_brine`, `khanij_fluid_sediment_laden` | linear in the solute, one temperature | Batzle & Wang (1992) for brines |
| `khanij_cation_exchange_capacity` | clay and humus by fixed factors | by clay mineral and pH |
| `khanij_equilibrium_line_altitude` | a linear rule | accumulation-area and balance ratios |
| `khanij_ore_stripping_ratio` | from the depth alone | a pit's geometry and slope |
| `khanij_mohs_to_vickers`, `khanij_mohs_to_knoop` | interpolated between ten minerals; Knoop at a fixed ratio | measured pairs with their spread |
| `khanij_weathered_material`, `khanij_time_to_weathering_failure` | linear loss of strength | the weathering grades of ISRM with measured strengths |
| `khanij_soil_profile_classify` | a short key | the USDA key to orders in full |
| `khanij_transport_capacity` | stream power with fixed exponents | Engelund & Hansen, Meyer-Peter & Müller |
| `khanij_classify_systems_tract` | quarters of a sine | tracts from accommodation and supply together |
| `khanij_physical_weathering_from_climate`, `khanij_chemical_weathering_from_climate`, `khanij_freeze_thaw_cycles`, `khanij_weathering_intensity` | proxies from one state of the air | rates over a year's record |

Names and years in the last column are leads from memory: read the paper before writing the function.

## 4. Upstream

What is copied or stood in for here until a library has it ([ADR 004](../adr/004-bridges.md)):

- [ ] **L1** ganita: correctly rounded erf and erfc. Then `src/special.cyr` goes.
- [ ] **L2** dravya in Cyrius: `Material`, `StressTensor`. Principal stresses without cancellation should go with them.
- [ ] **L3** badal in Cyrius: `AtmosphericState`.
- [ ] **L4** pravash: standard gravity in the 2-D water preset.
- [ ] **L5** kimiya: atomic weights in full, chlorine's of today, the Coulomb constant of CODATA 2022.
- [ ] cyrius: `distlib --all` should not end with 1 for a bundle that says which others it needs.

## 5. Backlog

**P1**
- [ ] Eras and periods before the Cambrian
- [ ] Rock cycle: sediment that weathers, metamorphic rock that is metamorphosed again, igneous rock that melts give none today
- [ ] Ridge classes: cite the limits
- [ ] The TAS diagram: confirm the foot of the dacite–rhyolite line, (77.3, 0), in the printed Le Maitre
- [ ] Angles in degrees: a table-driven sine in double-double instead of a Taylor series, the dearest step of most functions that use one
- [ ] More minerals (15 → 50) and rocks (13 → 30)
- [ ] Atom positions in the crystal view; a column view from a column with ages
- [ ] kiran: terrain from geological models; joshua: scenarios
- [ ] Sediment transport coupled with pravash's SPH solver
- [ ] CI: a gate on test coverage (80 %), and one on benchmark regressions

**P2** — petrology (reactions, phase diagrams), structural geology (faults, folds, stereonets), geophysics (gravity, magnetics, resistivity),
fossils and biostratigraphy, geostatistics. Mohs number → yield strength; oxide analysis → formula.

**P3** — 3-D models, forward modelling of strata and basins, reactive transport with kimiya and pravash.

## 6. Who uses it

| Consumer | What |
|---|---|
| kiran | terrain from rock and soil types, mineral textures |
| joshua | tectonics, erosion, eruptions |
| badal | weathering as a climate feedback, glaciers |
| pravash | properties of sediment |
| kimiya | mineral compositions |
