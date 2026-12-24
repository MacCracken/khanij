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
| 2.0.1 | the conflicts with Rust's documentation settled for accuracy; the [audit](../audit/2026-12-23-audit.md); every function right over all of binary64 |
| 2.0.2 | the bridge to kimiya: energies and entropies of its own for 35 of 76 substances, from later evaluations |

2.0.0 also closed these items of 1.1.1's backlog: a "none" for every classifier; W(u) by series and continued fraction; private or checked access to
grids; JSON both ways for every type; the crystal system as an enum; the honest name of the ice surface velocity; fuzzing of the formula parser.

## 3. Better models

The port took each simplified model as it is documented. These would describe rocks better. Each is a new function beside the old one, with its
source, its truth case and its row in the changelog.

| Model today | Its limit | Better |
|---|---|---|
| `khanij_magma_viscosity` | an uncalibrated index of SiO₂ and T | Giordano, Russell & Dingwell (2008): ten oxides, H₂O and F |
| `khanij_isochron_age` | ordinary least squares, no uncertainties; refuses a negative ratio | York et al. (2004) regression with errors in both ratios, MSWD, age error; what a slightly negative ratio after a blank correction does, and a line that is level within its errors |
| `khanij_closure_temperature` | one figure a pair, for one grain size and cooling rate | Dodson (1973) from activation energy, D₀, geometry, grain size and cooling rate; tests/ages.tcyr has the equation and ten pairs to test it with |
| `khanij_classify_alteration` | temperature alone | zoning by temperature, pH and K⁺/H⁺, fluid to rock ratio |
| `khanij_metal_solubility`, `khanij_estimated_ore_grade` | relative indices; eight round precipitation temperatures without one source | complexes of chloride and bisulphide with their constants; temperatures as ranges by metal and deposit |
| `khanij_classify_facies` | boxes in pressure and temperature | fields bounded by reactions, then pseudosections |
| `khanij_erosion_rate` | a relative index | RUSLE's R, K, LS, C and P |
| `khanij_estimated_slab_dip` | a heuristic; dip hardly follows age | the observed dips of each trench (Slab2) |
| `khanij_lithosphere_thickness` | 10·√age, no limit | the plate model that the ocean depth already uses |
| `khanij_velocity_depth_profile`, `khanij_p_wave_at_temperature` | temperature alone | the closing of cracks under pressure; dynamic moduli |
| `khanij_brittle_ductile_depth` | one yield strength | a yield envelope: Byerlee friction against creep of quartz or feldspar on a geotherm |
| `khanij_infinite_slope_safety_factor` | a dry slope | pore pressure, or seepage parallel to the slope |
| `khanij_mohr_coulomb_failure` | no limit in tension | a tension cut-off (Paul 1961) |
| `khanij_basal_sliding_velocity` | one coefficient for every bed | the coefficient and the exponents as arguments; published ones run from about 5e-16 to 5e-14 m s⁻¹ Pa⁻² |
| `khanij_glen_rate_factor` | the temperature relative to the pressure melting point is the caller's to find | that temperature from the ice's own and the pressure |
| `khanij_mineral_weathering_rate` | the neutral mechanism; gypsum at 25 °C only | Palandri & Kharaka (2004) with the acid, base and carbonate mechanisms by pH; an activation energy for gypsum |
| `khanij_hjulstrom_erosion_velocity`, `khanij_hjulstrom_deposition_velocity` | a line through a band of ±50 %; settling in still water | Shields's threshold at a depth, from the critical number already here; Hjulström's own deposition curve |
| `khanij_fluid_brine`, `khanij_fluid_sediment_laden` | linear in the solute, one temperature; the surface tension and the speed of sound of water | Batzle & Wang (1992) for brines |
| `khanij_cation_exchange_capacity` | clay and humus by fixed factors | by clay mineral and pH |
| `khanij_equilibrium_line_altitude` | a linear rule | accumulation-area and balance ratios |
| `khanij_ore_stripping_ratio` | from the depth alone | a pit's geometry and slope |
| `khanij_mohs_to_vickers`, `khanij_mohs_to_knoop` | interpolated between the scale's minerals, each from its own table: ten for Vickers, most of them typical values, and nine for Knoop | one published set for all ten (Broz, Cook & Whitney 2006, for example), with the spread; a Knoop value for talc |
| `khanij_weathered_material`, `khanij_time_to_weathering_failure` | linear loss of strength | the weathering grades of ISRM with measured strengths |
| `khanij_soil_profile_classify` | a short key, without a way to an Andisol or a Gelisol | the USDA key to orders in full |
| `khanij_available_water_capacity` | twelve textures | the finer sand classes, and organic matter |
| `khanij_compute_budget` | reads no grain classes, though the sources hold them | a budget by grain class |
| `khanij_is_economically_viable` | revenue against cost, once | recovery and discounting |
| `khanij_transport_capacity` | stream power with fixed exponents | Engelund & Hansen, Meyer-Peter & Müller |
| `khanij_classify_systems_tract` | quarters of a sine | tracts from accommodation and supply together |
| `khanij_physical_weathering_from_climate`, `khanij_chemical_weathering_from_climate`, `khanij_freeze_thaw_cycles`, `khanij_weathering_intensity` | proxies from one state of the air | rates over a year's record |

Names and years in the last column are leads: read the paper before writing the function.

## 4. Upstream

What is copied or stood in for here until a library has it ([ADR 004](../adr/004-bridges.md)):

- [ ] **L1** ganita: correctly rounded erf and erfc. Then `src/special.cyr` and `src/special_data.cyr` go.
- [ ] **L2** a bridge to dravya, in Cyrius from 2.0: its material and stress tensor. It refuses a tensile strength below the yield strength, so
      the bridge converts. Principal stresses without cancellation should go to dravya.
- [ ] **L3** a bridge to badal, in Cyrius from 2.0.0: `BadalAtmosphericState` has the fields of `KhanijAtmosphere`.
- [ ] **L4** pravash: a named standard gravity for its four literals of 9.81, the 2-D water preset's among them. Nothing here waits for it: khanij sets
      the preset's field itself. Filed in pravash as `docs/development/issues/2026-12-23-no-standard-gravity-constant.md`.
- [ ] **L5** kimiya, four issues in its `docs/development/issues/`:
      - `2026-12-23-coulomb-constant-from-codata-2022.md`: 8987551786.2 for its 8987551792.3. Once a release has it, khanij's own constant can go,
        with its truth case on the same rounded value;
      - `2026-12-23-atomic-weights-in-full.md`: the standard weights with all their digits, where kimiya has three decimals;
      - `2026-12-23-shannon-1976-has-no-radius-for-sn2.md`: kimiya's 122 pm for Sn²⁺ is credited to a paper that refuses such a radius;
      - `2026-12-23-formation-rows-from-later-evaluations.md`: the rows that khanij has of its own. As a release has them, each goes, with its
        line of `OWN` in `scripts/oracle/cases_chemistry.py`.
- [ ] cyrius: `distlib --all` should not end with 1 for a bundle that says which others it needs.

## 5. Backlog

**P1**
- [ ] The rest of the ICS chart: the eras and periods before the Cambrian, the Paleozoic and Mesozoic epochs
- [ ] Rock cycle: sediment that weathers, metamorphic rock that is metamorphosed again, igneous rock that melts give none today
- [ ] TAS names for komatiite, meimechite and boninite, which `khanij_oxides_tas` recognises and has no value for; carbonatites under 20 % SiO₂;
      trachyte or trachydacite, and tephrite or basanite, by the norm
- [ ] A molar mass for solid solutions, from site fractions
- [ ] Closure temperatures that need a source read first: Rb–Sr in K-feldspar, K–Ar in microcline and sanidine
- [ ] U–Pb in titanite: a value for the lower bound of 750 °C, once the new diffusion experiments (Konrad-Schmolke et al. 2025, an abstract) are a paper
- [ ] JSON: a NaN for the age of an empty cell in a map's view, and for a tonnage–grade point without a mean grade; lists of a weathering reaction
      as vecs, so that a name may have a comma
- [ ] A public test of whether a unit cell can exist; maps and columns that own copies of their strings
- [ ] Horizons L, V, M and W of the Soil Survey Manual (2017); vesicular and granoblastic textures, which are never given
- [ ] An ionic radius by coordination number and spin state
- [ ] Quartz in the bridge to kimiya, −910.7 ± 1.0 kJ/mol: the Active Thermochemical Tables have −911.65, by way of aqueous HF, whose gas khanij has
      from them since 2.0.2. HBr, once its measurements agree better than to 0.4 kJ/mol. PCl₃, −287.0: Gurvich et al. (1989) have −289.5 ± 2.0, and
      their reasons were not read
- [ ] Specific heat by temperature: granite takes up about 950 J/(kg·K) at 200 °C
- [ ] The elastic presets against one handbook: sandstone's ν of 0.2 and marble's of 0.25 lie outside some published ranges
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
