# Changelog

All notable changes to khanij are documented in this file.

## [2.1.0] - 2026-12-23

Bridges to dravya and badal, which Rust 1.1.1 had as its features `mechanics` and `weather`. No function of 2.0.2 changes, nor any result.

### Added

- **`dist/khanij-mechanics.cyr`**, on dravya 2.2.0 (feature `mechanics`):
  - `khanij_material_to_dravya`: a rock as a `DravyaMaterial`, for dravya's elasticity and thermal stress. Its tensile strength is both of
    dravya's strengths, as dravya asks of what breaks without yielding: granite has 12 MPa. Rust's presets had 150 MPa, the compressive strength, as the
    yield strength, and 170 MPa, which is no rock's, as the tensile strength ([the register](docs/adr/003-divergences.md#f-behaviour) has all eight).
    So what dravya decides by a strength, such as its von Mises and Tresca checks, refuses a rock under pressure early: there use
    `khanij_mohr_coulomb_failure`;
  - `khanij_material_from_dravya`: a material of dravya's as rock, with the compressive strength as an argument, for the seismic velocities of hot rock
    from a table over temperature, for example;
  - `khanij_stress_to_dravya` and `khanij_stress_from_dravya`.
- **`dist/khanij-weather.cyr`**, on badal 2.0.0 and hisab 3.6.0 (feature `weather`): `khanij_atmosphere_from_badal` and `khanij_atmosphere_to_badal`, for
  weathering, frost and erosion under badal's air.
- What one of them refuses is `KHANIJ_ERR_DOMAIN`, and changes nothing. A material takes 0.07 to 0.09 µs, a stress 0.02 to 0.03 and air 0.02
  (x86_64, the least of 15 windows).
- [The guide to the bridges](docs/guides/bridges.md) has both, what of badal's can take the place of a guess from the humidity, and why ushma needs no
  bridge. An example of each: `docs/examples/mechanics.cyr` and `docs/examples/weather.cyr`.

### Changed

- To work on khanij, `cyrius deps --features chemistry,fluids,mechanics,weather` fills `lib/`.
- `scripts/gates.sh` refuses a global name that two bundles have, khanij's or those that the bridges stand on: the compiler warns at most, and for a
  table of the same length not even that.

## [2.0.2] - 2026-12-23

The bridge to kimiya has its own numbers for 35 of the 76 substances, where kimiya's are of old evaluations. Nothing else changes a result but one
rounding, below. The [register](docs/adr/003-divergences.md#e-the-bridge-to-kimiya) has the sources, what speaks against each, and the values side by
side.

### Changed

- **Energies and entropies of formation** (bridge), ΔG_f° and ΔH_f° in kJ/mol, S° in J/(mol·K):

  | | 2.0.1 | 2.0.2 | Source |
  |---|---|---|---|
  | `MgCO3(s)`, magnesite | −1012.1, −1095.8, 65.7 | −1028.409, −1112.2, 65.1 | OECD Nuclear Energy Agency 2024 |
  | `CaCO3(s)`, calcite | −1128.8, −1206.9, 92.9 | −1128.5, −1207.4, 91.7 | U.S. Geological Survey 1995 |
  | `CaO(s)`, lime | −604.03, −635.09, 39.75 | −603.1, −635.1, 38.1 | the same |
  | `Ca(s)` | 0, 0, 41.42 | 0, 0, 42.9 | the same |
  | `Na2CO3(s)` | −1044.4, −1130.7, 135 | −1045.45, −1129.25, 135 | OECD Nuclear Energy Agency 2024 |
  | `NaHCO3(s)`, nahcolite | −851, −950.81, 101.7 | −851.175, −949, 102 | the same |
  | `K2O(s)` | −322.09, −361.5, 94.1 | −321.171, −361.7, 96 | OECD Nuclear Energy Agency 2020 |
  | `Fe2O3(s)`, hematite | −742.2, −824.2, 87.4 | −744.273, −826.23, 87.4 | Hemingway 1990 |
  | `BaCO3(s)`, witherite | −1137.6, −1216.3, 112.1 | −1134.37, −1213.03, 112.1 | Parker 1995 |
  | `BaSO4(s)`, barite | −1362.2, −1473.2, 132.2 | −1358.57, −1469.67, 132.2 | worked out from its solubility, on Parker's Ba²⁺ |
  | `C2H2(g)`, acetylene | 209.2, 226.73, 200.94 | 210.7, 228.23, 200.94 | ΔH_f° of the Active Thermochemical Tables 2026, S° of NBS 1982, ΔG_f° worked out |
  | `C3H8(g)`, propane | −23.4, −103.85, 270.02 | −24.59, −104.98, 270.31 | the same, with S° of Chao et al. 1973 |
  | `CH3COOH(l)`, acetic acid | −389.9, −484.5, 159.8 | −388.17, −483.58, 158 | the same, with S° of Martin & Andon 1982 |
  | `C6H12O6(s)`, glucose | −910.3, −1274.4, 212.1 | −907.87, −1273.04, 209.2 | Goldberg et al. 2015 |
  | `CH4(g)`, methane | −50.72, −74.81, 186.26 | −50.431, −74.5, 186.371 | the Active Thermochemical Tables, S° of Gurvich et al. 1991 |
  | `C2H6(g)`, ethane | −32.82, −84.68, 229.6 | −32.06, −84.02, 229.23 | the same, with S° of Chao et al. 1973 |
  | `C4H10(g)`, n-butane | −17.03, −126.15, 310.23 | −16.28, −125.5, 310.02 | the same, with S° of Chen et al. 1975 |
  | `HCHO(g)`, formaldehyde | −102.53, −108.57, 218.77 | −103.193, −109.226, 218.76 | the same, with S° of Chao et al. 1986 |
  | `CH3OH(l)`, methanol | −166.27, −238.4, 126.8 | −166.25, −238.55, 127.19 | the same, with S° of Carlson & Westrum 1971 |
  | `C2H5OH(l)`, ethanol | −174.78, −277.69, 160.7 | −174.12, −277.35, 159.86 | the same, with S° of Haida et al. 1977 |
  | `NO(g)` | 86.55, 90.25, 210.76 | 87.501, 91.191, 210.758 | the same, with S° of NIST-JANAF 1998 |
  | `NO2(g)` | 51.31, 33.18, 240.06 | 52.242, 34.119, 240.17 | the same, with S° of Gurvich et al. 1989 |
  | `NH3(g)`, ammonia | −16.45, −46.11, 192.45 | −16.004, −45.537, 192.77 | the same, with S° of CODATA 1989 |
  | `HF(g)` | −275.4, −273.3, 173.78 | −274.795, −272.695, 173.779 | the same |
  | `HBr(g)` | −53.45, −36.29, 198.7 | −52.76, −35.69, 198.7 | Paulechka & Kazakov 2024, S° of CODATA |
  | `HNO3(l)`, nitric acid | −80.71, −174.1, 155.6 | −80.17, −173.57, 155.6 | worked out from CODATA's nitrate ion and Parker 1965, S° of NBS |
  | `NH4Cl(s)` | −202.87, −314.43, 94.6 | −203.33, −314.87, 94.6 | worked out from the Active Thermochemical Tables' ions, S° of NBS |
  | `K(s)` | 0, 0, 64.18 | 0, 0, 64.68 | CODATA 1989 |
  | `KCl(s)`, sylvite | −409.14, −436.75, 82.59 | −408.539, −436.461, 82.57 | OECD Nuclear Energy Agency 2020 |
  | `KNO3(s)`, niter | −394.86, −494.63, 133.1 | −394.027, −494, 132.9 | the same |
  | `Na2O(s)` | −375.46, −414.22, 75.06 | −375.77, −414.57, 75.04 | the same |
  | `NaOH(s)` | −379.49, −425.61, 64.46 | −379.651, −425.8, 64.43 | Gurvich et al. 1996 |
  | `CuO(s)`, tenorite | −129.7, −157.3, 42.63 | −128.292, −156.063, 42.594 | NIST-JANAF 1998 |
  | `ZnO(s)`, zincite | −320.48, −350.46, 43.64 | −320.33, −350.46, 43.16 | CODATA 1989, S° of Robie et al. 1989 |
  | `S(rhombic)` | 0, 0, 31.8 | 0, 0, 32.054 | CODATA 1989 |

- **Reactions** with these change too. Burning limestone, CaCO₃ → CaO + CO₂, takes 178.79 kJ, was 178.30, and has an equilibrium temperature of 1116.1
  K, was 1109.9; for magnesite these are 117.09, was 100.69, and 666.6 K, was 575.2. Burning methane gives 890.67 kJ, was 890.36, and the synthesis of
  ammonia, N₂ + 3 H₂ → 2 NH₃, 91.07, was 92.22.
- Every row of the table now agrees with itself, ΔG_f° = ΔH_f° − T·ΔS_f°, within 0.2 kJ/mol. Na₂CO₃ was 2.55 off, NaHCO₃ 1.92 and K₂O 1.39.
- Looked at and left as kimiya has them: quartz, octane, NH₄NO₃, NaCl, HCl, HI, AgCl, TiO₂, PCl₃ and PCl₅. The register says why.
- `khanij_equilibrium_temperature` no longer rounds 1000·ΔH° before it divides, which could move the last place by one.
- A reaction's sum takes about a sixth longer, since each formula is first looked for among khanij's own rows: ΔH° of burning calcite 0.94 µs, was
  0.83, and of burning methane 0.99 µs, was 0.85 (x86_64, the least of eight runs of each, by turns). The core is unchanged.

## [2.0.1] - 2026-12-23

The conflicts that 2.0.0 left open are settled: accuracy wins also where Rust 1.1.1 documents another answer. With that came an audit of the whole
library against its sources, 623 confirmed findings, and a repair for each ([the audit](docs/audit/2026-12-23-audit.md)). Many repairs change results.
The [register](docs/adr/003-divergences.md) shows them side by side for Rust 1.1.1, 2.0.0 and 2.0.1.

No function, struct field, enum value or JSON document that a program of 2.0.0 uses is gone.

### Read before you upgrade

- **A yes-or-no answer can be missing.** `KHANIJ_NONE` is −1, which a bare `if` takes for a yes. Compare the answer with 1:
  `khanij_is_economically_viable`, `khanij_mohr_coulomb_failure`, `khanij_is_grain_mobile`, `khanij_is_spontaneous`, `khanij_interval_contains`,
  `khanij_mohs_scratches`, `khanij_is_reaction_spontaneous` (bridge), `khanij_soil_profile_has_horizon`,
  `khanij_unit_cell_is_cubic` and its three sisters.
- **An impossible input is refused everywhere**: a NaN in any argument, a negative mass, length, density, viscosity, time, count or price, a share
  outside 0 to 1, a temperature below absolute zero, an angle that no cell or slope has. 2.0.0 kept 0, a value held in range or a plausible number
  where Rust documents one.
- **The heat functions take kelvins** and the friction angles radians. Degrees passed by mistake are now mostly refused.
- **The half-life of ¹⁴C** is 5700 years, so ages from `khanij_c14_age` are 0.52 % lower. `khanij_c14_conventional_age` keeps Libby's 8033.

### Changed: constants, from their sources

- **Dating.** ¹⁴C 5700 a, was 5730 (NUBASE2020, Kondev et al. 2021). λ of ¹⁴⁷Sm 6.524e-12 a year, was 6.54e-12 (Villa et al. 2020): Sm–Nd ages are
  0.25 % higher. Sm–Nd and Lu–Hf are useful from 10 Ma, was 100. Closure temperatures come with grain size, cooling rate and source: U–Pb monazite
  900, titanite at least 750 (was 600) and apatite 500; K–Ar hornblende 553, muscovite 405, biotite 348 and K-feldspar 223; Rb–Sr biotite 300; Lu–Hf
  garnet 900 °C. K–Ar in microcline and sanidine and Rb–Sr in K-feldspars give `KHANIJ_ERR_NOT_FOUND`: no source was found.
- **Hardness.** Fluorite is 190 HV, was 315, which moves every result between Mohs 3 and 5. Knoop numbers have a table of their own (Knoop, Peters &
  Emerson 1939, in Winchell 1945) and are no longer 1.05 times Vickers: quartz 750, was 1176. Below Mohs 2 there is none.
- **The TAS diagram** has the borders of Le Maitre et al. (2002): the dacite–rhyolite line runs to (77, 0), the trachyandesite–trachyte border is
  straight, and the outer fields are open. On a grid from 35 to 80 % SiO₂ and 0 to 16 % alkalis 3,025 of 72,611 points change their field.
  `khanij_classify_tas` gives no picrite, which SiO₂ and alkalis cannot tell; `khanij_oxides_tas` does, from the MgO.
- **Rocks.** The tensile strengths of the eight materials are those of rock, 5 to 15 MPa, and were 40 to 300. Conglomerate is 2.4 g/cm³, was 2.5.
  Shale has a porosity of 0.10, was 0.05, and schist 0.02, was 0.01: those that go with their densities.
- **Water.** Fresh water has the properties of water at 20 °C (IAPWS): 998.2 kg/m³, 1.0016 mPa·s, 72.74 mN/m, 1482 m/s; brine and muddy water start
  from it. Lava's speed of sound is 2600 m/s, was 2000. Clay's specific yield is 0.02, was 0.03 (Johnson 1967). Cooper–Jacob and the radius of
  influence use 4e^−γ, not 2.25.
- **Soils.** Available water is the midpoint of USDA-NRCS's table (NEH 652, 2-1): seven of twelve textures change, sand to 20 mm/m from 60. The
  delivery ratio converts Vanoni's 0.42 from square miles exactly, and rises by 0.14 %.
- **Plates.** Fast ridges reach to 180 mm/yr, was 150 (Seton et al. 2020). **Volcanoes.** VEI 8 has no upper limit; it ended at 10¹³ m³.
- **Minerals.** Talc is triclinic. Magnetite is 5.18 g/cm³, was 5.17. The reactions of feldspar, pyrite, olivine and gypsum carry the
  mineral's own formula and products.
- **Bridges.** Lattice energies use the Coulomb constant of CODATA 2022 and are smaller by 6.8e-10. `khanij_surface_water_config` sets
  9.80665 m/s², was 9.81. `khanij_ionic_radius` gives `KHANIJ_ERR_NOT_FOUND` for Sn²⁺, which is not in Shannon's table.

### Changed: answers

- **Formulas.** The molar mass of a formula with alternatives, such as (Mg,Fe)₂SiO₄, is refused; it was the mass of all alternatives together. That
  holds for the presets of olivine, apatite and topaz: ask for an end member. A full stop directly before a digit is refused (write `NaCl·2H2O`), and
  so are commas without an alternative on each side and empty parts.
- **JSON.** `khanij_to_json` gives `KHANIJ_OK` only for what `khanij_from_json` reads back as the same value: a NaN, an infinity, a formula with
  alternatives, or a map with an impossible cell size or age gets a code. Names in a weathering reaction's lists are escaped. Beside an error an
  enum is `KHANIJ_NONE` and a hardness a NaN; both were 0.
- **Soils.** Textures are taken from shares of the fractions' sum. Silty clay and sandy clay in a B horizon make an Alfisol from pH 5.5, and the clay
  loams an Ultisol below it. A sorting of exactly 4.00 φ is very poor. A profile without horizons has no order.
- **Failure.** `khanij_mohr_coulomb_failure`, `khanij_mohr_coulomb_safety_factor`, `khanij_classify_failure_mode` and
  `khanij_brittle_ductile_depth` are decided exactly beside the envelope, at its apex and at steep or tiny angles. 0/0 is a NaN, not ∞.
- **Ore.** A cutoff with no ore above it has a mean grade of NaN, was 0; its JSON still has 0.0, and is read back as the NaN.
  `khanij_cutoff_grade` decides exactly whether a cutoff is above 1.
- **Geochemistry.** An oxide outside 0 to 102 % refuses the analysis. The Mg number of a rock with neither iron nor magnesium is a NaN, was 0.
- **Ice and lava.** Glen's factor refuses above 0 °C, relative to the pressure melting point. `khanij_glen_flow_law` has the sign of the stress for
  every exponent. A runout uses the angle it is given, not one held to 0.5 to 89°. Lava without viscosity is infinitely fast, was still.
- **Heat.** `khanij_contact_aureole_temperature` is right on both sides of the sheet, and the country's own temperature for a sheet that is colder.
- **Wells.** `khanij_cooper_jacob_drawdown` is a NaN past its radius, where the approximation has no answer; `khanij_theis_drawdown` answers there.
  At the axis both are a NaN for an infinite transmissivity or storage.
- **Maps, columns and ore.** A unit, a layer or a deposit with 0 for a name or a rock is refused where it is made. In a map's view a rock that is called
  `empty` has a type of its own.
- **Weathering.** Gypsum's rate is known at 298.15 K only.
- **Isochrons** take their sums exactly. A level line has age 0, and a negative ratio is refused.
- **Infinite arguments** give the model's limit where it has one, also from functions with a code.
- **Reactions** (bridge) sum exactly: `khanij_equilibrium_temperature` answers for any amount and refuses only an entropy change of exactly 0.
  `khanij_stable_polymorph` refuses two different compositions, and `khanij_is_reaction_spontaneous` has `KHANIJ_NONE` beside an error, was 0.
- **Logging.** `KHANIJ_LOG=off` turns off fatal events as well, `khanij_log_init` leaves the application's own level alone unless `KHANIJ_LOG` names
  one, and `khanij_grid_new`, `khanij_grid_set`, `khanij_grid_fill` and `khanij_column_add_layer` warn of whatever they refuse.

### Fixed

- **Finite inputs of any size have their right answer.** No step overflows or underflows on the way: `khanij_heat_stored(1e200, 1e200, 1e-300)` is
  1e100. 16 of 2.0.0's cases failed far from ordinary values, and ADR 002 had accepted that; there is no exemption left.
- **Memory.** A map whose `nx` or `ny` was written to read past its cells; `KhanijGeologicGrid` has a new last field, `count`, and such a map is
  refused. A unit without a rock type crashed the view, and a material without a name `khanij_weathered_material`. A refused allocation ended the
  program in maps, columns, JSON and names, and is `KHANIJ_ERR_OUT_OF_MEMORY` now. Parsing a formula kept a buffer for good, and allocates nothing
  now.
- **The same NaN on every target**: x86_64 and aarch64 make NaNs of different sign, so every NaN that leaves a function is `F64_NAN` to the bit.
- **NaNs beside `KHANIJ_OK`** from the principal stresses, the sediment budget, the reactions, a velocity profile and the topsoil's organic matter.
- **Cells with tiny angles**: volumes, d-spacings and the crystal view keep their digits down to the least double.
- `khanij_formula_total_atoms` gives the sum itself, not one held at 4294967295. `khanij_dip_direction` of a strike a hair below −90° is
  359.99999999999994°, was 0.

### Checks

- `truth.py` asks every case about a NaN, both infinities, 0 and the other sign in the place of each input, and `--range` draws from all of binary64.
  `--cover` asks for a case or a suite for every public function. There are 246
  cases, was 163, and 20 suites with 10,895 checks. An answer that is finite where the exact one lies past the greatest double no longer passes.
- `LICENSE` has the full text of the GPL. Every file has the same bytes whatever `core.autocrlf` says. CI holds the toolchain to a sha256 in the
  repository (`scripts/toolchain.sh`), and only the job that publishes a release has a token that writes.
- `scripts/version-bump.sh` sets the tags in the guides too, and puts every file back when it fails.

### Performance

Both versions ran at the same moment on a busy AMD Ryzen 7 5800H, with the same programs and inputs. Each figure is the least of 12 runs for a
function of `tests/twins.bcyr` and of 3 for the others, in ns, 2.0.0 → 2.0.1. Of the 239 benches of `tests/numbers.bcyr` 69 are faster by a fifth or
more and 62 slower by a quarter or more; the median is level.

- **Faster**, by a table of sines for whole degrees and by fewer steps: `khanij_erosion_rate` 7,884 → 154, `khanij_well_function` 27,122 → 1,430,
  `khanij_theis_drawdown` 27,138 → 1,563, `khanij_unit_cell_volume` 9,291 → 1,197, a tonnage curve of 100 blocks 142,628 → 27,550,
  `khanij_d_spacing` 15,935 → 4,704, `khanij_classify_tas` 2,672 → 831. Also `khanij_crystal_view` 81,732 → 3,651, `khanij_plate_velocity`
  12,115 → 433 and a formula's JSON 4,724,000 → 3,244.
- **Slower**, for an exact answer: `khanij_classify_shand` 101 → 1,552, `khanij_oxides_shand` 105 → 1,868, an upright isochron 2,622 → 14,812,
  `khanij_pyroclastic_flow_runout` 86 → 516, `khanij_intrusion_cooling` 40 → 242, `khanij_alumina_saturation_index` 9 → 96. A question about a unit
  cell's symmetry looks first at whether the cell can exist: 276 → 3,359. Refusing impossible input adds up to 70 ns to a short function.

## [2.0.0] - 2026-12-23

khanij is written in Cyrius (6.7.24). The Rust crate said which features to carry over, and all 280 of its public functions have a counterpart.
Accuracy decided the numbers: where 1.1.1 and the exact value differ, the exact value is what 2.0.0 gives, and each conflict is in the
[register](docs/adr/003-divergences.md) with both values. The [migration guide](docs/guides/migration-2.0.md) says what each part became.

### Breaking

- **The language and the API.** Functions are `khanij_*`; what was a `Result` or an `Option` is a code and a value; structs are filled through a
  pointer. No Cargo feature is left: the formulas of `thermodynamics`, `fluids`, `mechanics`, `weather` and `soorat-compat` are in the core,
  and what needs kimiya or pravash itself is a bundle of its own.
- **Renamed**, for what they are: `ice_velocity_depth_integrated` is `khanij_ice_surface_velocity`. `WalthersLaw`, an empty type, is a function.
  `CrystalVisualization::system` is the enum, not text. The other names are in the guide.
- **Classifiers have a "none".** A NaN, or a negative size, rate or share, gives `KHANIJ_NONE` where 1.1.1 gave its last class (a NaN grain was a
  boulder).
- **An impossible input gives a NaN** where 1.1.1 gave 0 or a value held in range without saying so: a porosity over 1, a recovery over
  100 %, a negative age, a density of 0.
- **Molar masses** refuse an element without a standard atomic weight, where 1.1.1 took a mass number.

### Changed: results

- **Ages.** ln(1 + D/P) keeps its digits for small ratios: D/P = 1e-17 gave U–Pb an age of 0 and gives 6.4e-8 years. Radiocarbon's constant is ln 2/5730,
  not 0.00012097: the age at 35 % is 8678.50 years, not 8678.37.
- **Constants from their sources.** Standard gravity 9.80665 m/s² (was 9.81), R 8.31446261815324 J/(mol·K) (was 8.314 and 8.314462618), Earth's mean
  radius 6371.0087714 km (was 6371), atomic weights of the CIAAW (2024), cell parameters of halite, quartz, calcite and diamond to the digits their papers have.
- **Soils.** Rawls's conductivities as printed: loamy sand 61.1 mm/h (was 61), clay loam 2.3 (was 2). Fractions that sum to 0.99 or 1.01 are accepted, as
  1.1.1 documented and did not do.
- **The TAS diagram.** The corner of trachyte and rhyolite is (69, 13), not (71.8, 13.5), and a point on a border falls to one side by an exact test.
- **Heat.** erf is correctly rounded (was good to 1e-7), so intrusion temperatures move in the seventh digit at most, and cooling
  times by up to 1.9e-5 on the gate's rows.
- **Wells.** W(u) from its series and continued fraction, to a few units in the last place (errors reached 7e-13).
- **Stresses.** Principal stresses without cancellation: near equal ones 1.1.1's errors reached 1.3e-5.
- **Tonnage–grade curves** have correctly rounded cutoffs. Rust's were often an ulp off, which moved a block that lies at a cutoff to the wrong side.

### Added

- **One error limit for every function**, 16 times what the inputs' own rounding allows, checked against 800-bit arithmetic over at least 300
  rows a function, or every value it takes. The worst seen is 2.9. The same rows give the same bits on x86_64, aarch64 and Windows
  ([ADR 002](docs/adr/002-truth-and-bits.md)).
- `khanij_atomic_weight`, and molar masses without kimiya.
- JSON both ways for `TimeInterval` and `WeatheringReaction` too, so that every type of data has it. The documents are 1.1.1's. `KhanijError` is a
  number now and has none.
- Fuzzers for the formula and JSON parsers, and one that gives every numerical function arbitrary bits.

### Performance

- Slower than Rust, as was accepted for accuracy: most functions by 1 to 20 times, those that work out angles in degrees or test borders exactly by
  up to 540. In nanoseconds, Rust → Cyrius: `c14_age` 5 → 21, `well_function` 12,683 → 25,078, `formula_parse_simple` 176 → 1,661, `classify_tas`
  13 → 2,619, `erosion_rate` 14 → 7,620 ([all figures](docs/benchmarks-rust-v-cyrius.md)).

## [1.1.1] - 2026-12-15

P(-1) hardening pass: toolchain and dependency refresh, a review of every
module against its cited sources (USDA-NRCS, ICS chart v2026/06, Le Bas et
al. 1986, Steiger & Jäger 1977, Villa et al. 2015, Cuffey & Paterson 2010,
Parsons & Sclater 1977, Jaeger 1964, Soulsby & Whitehouse 1997, Ferguson &
Church 2004, Palandri & Kharaka 2004), and a fix for each confirmed finding.
Many fixes change numerical results — read **Behavior changes** before
upgrading. No public item was removed and no signature changed; the
additions are listed under **Added**.

### Behavior changes (migration)

Classification and lookup:
- **soil**: `SoilComposition::texture` uses the USDA-NRCS class definitions
  (silt + 1.5·clay < 15 for sand, silt + 2·clay < 30 for loamy sand, sand
  > 52 % for sandy loam, …). 1.1.0's rectangles disagreed on 9.1 % of the
  triangle: 55/8/37 sand/silt/clay was clay loam (now sandy clay), 45/40/15
  sandy loam (now loam), 86/5/9 sand (now loamy sand). 80/10/10 lies on the
  silt + 2·clay = 30 line and is now sandy loam.
- **soil**: `classify_ph` follows NRCS's inclusive ranges, so each published
  upper value belongs to the lower class: 5.0, 5.5, 6.0, 6.5, 7.3, 7.8, 8.4
  and 9.0 each moved one class down (6.5: Neutral → SlightlyAcid; 7.3:
  SlightlyAlkaline → Neutral).
- **soil**: `classify_order` also returns Histosol for ≥ 40 cm of organic
  (OM > 20 %) O horizons; a peat with no A horizon was Entisol.
- **geochemistry**: `classify_tas` uses the Le Bas et al. (1986) field
  polygons (vertices as in Le Maitre 2002 / pyrolite) instead of a
  rectangular grid that misclassified ~42 % of the diagram — e.g. (72, 2)
  rhyolite → dacite (the boundary slopes from (69, 8) to (77.3, 0)),
  (60, 7) andesite → trachyandesite, (66, 10) dacite → trachyte, (50, 8)
  trachybasalt → phonotephrite. Points off the diagram fall back to
  `Picrite` (SiO₂ < 41, alkalis < 3) or the nearest field.
- **geochemistry**: `MajorOxides::tas_classification` recalculates SiO₂ and
  alkalis to 100 % volatile-free first (Le Bas 1986): 50.0 wt% SiO₂ with 4 %
  H₂O plots at 52.2.
- **geochemistry**: `classify_asi` never returns `Peralkaline`; it used
  ASI < 0.5, which has no basis (a Ca-rich basalt at ASI 0.35 is
  metaluminous, a comendite at ASI 0.69 peralkaline). Use the new
  `classify_shand`, which tests A/NK < 1.
- **timescale**: boundaries from the ICS chart v2026/06 (same as v2024/12
  for these units): base Cretaceous 145.0 → 143.1 Ma, Ordovician 485.4 →
  486.85, Silurian 443.8 → 443.1, Devonian 419.2 → 419.62, Carboniferous
  358.9 → 358.86, Triassic/Mesozoic 251.9 → 251.902, Neogene/Miocene 23.03 →
  23.04, Pliocene 5.33 → 5.333, Archean 4000 → 4031, Hadean 4600 → 4567.
  (1.1.0's CHANGELOG called its values "ICS 2023"; they predated it.)
- **timescale**: an age exactly on a boundary belongs to the younger unit,
  whose base (GSSP) it is: 66.0 Ma is Paleogene (was Cretaceous). 0 Ma is
  still Holocene; ages above 4567 Ma are `None`.
- **stratigraphy**: `classify_systems_tract` uses `sea_level_at`'s phase
  convention (sea level = A·sin 2πφ) and wraps phases outside 0–1: falling
  stage on the falling limb 0.25–0.75, lowstand 0.75–0.875, transgressive
  0.875–0.125, highstand 0.125–0.25. 1.1.0 labelled the sea-level peak
  (0.25) transgressive and the fastest fall (0.5–0.75) highstand.
- **texture**: the clay/silt boundary is Wentworth's 1/256 mm (was
  0.004 mm), so `GrainSize::Clay.phi()` is 8 (was 7.966).
  `GrainSize::Boulder.phi()` is −∞, the φ of its open upper bound (was −8,
  the same as Cobble's).
- **volcanic**: `classify_vei(NaN)` is V0 (was V8).
- **mineral**: the quartz, calcite and corundum presets are
  `CrystalSystem::Trigonal` (α-quartz P3₁21, calcite and corundum R3̄c);
  they were Hexagonal.
- **formula**: `Formula::parse` is strict, as its documentation always said:
  unknown characters, unknown element symbols (checked against the 118
  elements), charges, zero or decimal subscripts, unbalanced, mismatched or
  empty brackets, and fragments with only a coefficient return `None`. 1.1.0
  skipped what it did not recognise: `"SiO2)Fe"` parsed as SiO₂, `"Xx2O"` as
  {Xx: 2, O: 1}. Counts that overflow `u32` return `None` (an overflowing
  coefficient silently became 1).
- **formula**: `*` `∙` `⋅` are hydrate separators too, and so is an ASCII
  `.` unless it sits between two digits: `"Na2CO3.H2O"` parses, while
  `"CaSO4.2H2O"` (hydrate or the decimal 4.2?) and decimal stoichiometry
  such as `"Fe2.5O3"` return `None` — 1.1.0 silently dropped the `.` and the
  coefficient (gypsum came out H₂O₅). Write `CaSO4·2H2O` or `CaSO4*2H2O`.
  `[…]` groups work like `(…)`.

Physical models:
- **weathering**: `chemical_weathering_rate` normalises by
  (e^3.5 − 1)/0.07 = 458.8, not 47.2, so the temperature term no longer
  saturates at 10.85 °C: 25 °C with 2000 mm rain is 0.330 (was 1.0), and the
  index now rises up to 40 °C as documented.
- **weathering** (`chemistry`): `mineral_weathering_rate` returns the
  neutral-mechanism dissolution rate of Palandri & Kharaka (2004) in
  mol m⁻² s⁻¹ — K-feldspar 10^−12.41, forsterite 10^−10.64, calcite
  10^−5.81, gypsum 10^−2.79, halite 10^−0.21, pyrite 10^−4.55 (unit O₂
  activity) at 25 °C. 1.1.0's invented pre-exponential factors gave
  feldspar a 38-second half-life and ranked it 127× faster than olivine.
  `WEATHERING_REACTIONS` activation energies are the matching P&K values
  (feldspar 67 → 38 kJ/mol, calcite 35 → 23.5, pyrite 55 → 56.9, halite 20 →
  7.4, gypsum 25 → 0; olivine 79 unchanged).
- **weathering**: `erosion_rate` clamps vegetation cover to 0–1 and
  rainfall to ≥ 0 (cover 1.5 gave negative erosion). It is documented as a
  relative RUSLE-inspired index, not RUSLE.
- **mineral**: `MohsHardness::to_vickers` interpolates log-linearly between
  the ten reference minerals it already documented (talc 27 … quartz 1120,
  corundum 2060, diamond 10000 HV), exactly and continuously. 1.1.0's cubic
  fit missed its own reference points by up to 34 % (quartz 802, apatite
  352, fluorite 227 HV) and jumped from 1943 to 4516 HV at Mohs 9.5.
  `to_knoop` follows (×1.05) and `from_vickers` is now its exact inverse
  over 27–10000 HV. `bridge::mohs_to_vickers` uses the same curve (its
  3·M^3.3 gave quartz 1845 and diamond 5986 HV).
- **crystallography**: `d_spacing` uses the general (triclinic)
  reciprocal-metric formula, so hexagonal, trigonal, monoclinic and
  triclinic cells are right: quartz (101) is 3.343 Å (was 3.636 Å, the
  orthogonal formula). `bragg_angle` returns `None` for non-positive or
  non-finite d or λ.
- **dating**: K-Ar ages apply the ⁴⁰K branching fraction λₑ/λ = 0.1048,
  t = (1/λ)·ln(1 + (λ/λₑ)·⁴⁰Ar*/⁴⁰K); 1.1.0 omitted it, so a 100 Ma sample
  dated at 10.7 Ma. K-Ar isochrons too.
- **dating**: ⁴⁰K λ 5.554 × 10⁻¹⁰ → 5.543 × 10⁻¹⁰ yr⁻¹ (Steiger & Jäger
  1977, the geochronological convention) and ⁸⁷Rb λ 1.42 × 10⁻¹¹ →
  1.3972 × 10⁻¹¹ yr⁻¹ (Villa et al. 2015, IUPAC-IUGS): Rb-Sr ages are
  1.6 % older.
- **dating**: `isochron_age` fits with centred sums and returns `None`
  when the x values do not spread (1.1.0 returned 48.8 Ga for all-equal
  x = 0.7) or any point is non-finite. `age_from_ratio` and `c14_age` return
  `None` for NaN.
- **dating**: `closure_temperature` gives U235Pb207 the same minerals as
  U238Pb206 (monazite, titanite, apatite were missing) and accepts
  "k-feldspar", "orthoclase", "microcline", "sanidine" and "sphene".
- **glaciology**: Glen's rate factor follows Cuffey & Paterson (2010):
  A = 3.5 × 10⁻²⁵ Pa⁻³ s⁻¹ at −10 °C with Q = 60 / 115 kJ/mol below /
  above −10 °C, held at the melting point above 0 °C. 1.1.0 put 2.4 × 10⁻²⁴
  (C&P's 0 °C value) at −10 °C and doubled per 10 °C — 2× too high at 0 °C,
  6.9× at −10 °C, 58× at −50 °C. `ice_velocity_depth_integrated(0.05, 500,
  −10)` is 31.4 m/yr (was 215).
- **glaciology**: `isostatic_rebound_time` is the half-space relaxation
  time 4πη/(ρ_m·g·λ) at an ice-sheet wavelength λ = 3000 km: 4.1 kyr for
  η = 10²¹ Pa·s (was η/(ρ·g·100 m) = 9.8 Myr).
- **tectonics**: `ocean_depth_m` uses Parsons & Sclater's plate-model
  branch, 6400 − 3200·e^(−t/62.8), beyond 70 Ma: 100 Ma is 5749 m (was
  6000), 150 Ma 6106 m (was 6787).
- **tectonics**: `SubductionZone::estimated_dip_from_age` returns NaN for
  NaN (was 80°) and 30° for negative ages.
- **sediment**: `sediment_delivery_ratio` uses Vanoni's km² coefficient
  0.4724 (0.42 is for square miles): +12.5 %, 0.266 at 100 km² (was 0.236).
- **sediment**: `GRAIN_DIAMETERS[0]` (clay) is 1 µm (was 5 µm, which is
  silt).
- **sediment**: `compute_budget` counts negative capacities as zero and
  propagates a NaN transport capacity (1.1.0 treated NaN as unlimited).
- **hydrothermal**: `estimated_ore_grade` returns NaN for NaN input (1.1.0
  returned a 100 % grade for a NaN temperature) and counts negative flux,
  porosity and background grade as zero (negative flux gave −2.49).
- **ore**: `tonnage_grade_curve` pins the last cutoff to the maximum grade
  (rounding could push it above and drop the richest block) and caps
  `cutoff_steps` at `MAX_CUTOFF_STEPS` = 100 000 (`usize::MAX` panicked).
- **ore**: `cutoff_grade` returns `None` for a negative cost or non-finite
  input; `net_present_value` is the exact closed form of its continuous
  model (was 50-panel Simpson), accepts an infinite life (net/r), returns
  `None` for non-finite input, and documents the rate as continuously
  compounded; `is_economically_viable` uses its closed form and returns
  `false` for zero or non-finite tonnage.
- **rock_mechanics** (`mechanics`): `mohr_coulomb_failure` and
  `mohr_coulomb_safety_factor` take tensors in dravya's convention, tension
  positive, and use the principal-stress tangent criterion: FoS =
  (c·cosφ + ((σ1 + σ3)/2)·sinφ) / ((σ1 − σ3)/2), 0 when tension leaves no
  strength, ∞ for a sustainable hydrostatic state; failure is exactly
  FoS < 1. 1.1.0 read compression as negative normal stress (a confined
  (−120, −100, −100) MPa state "failed" with FoS −5.16; now 6.37) and
  compared τ_max with c + σ_mean·tanφ, which was unconservative (FoS 1.20
  for a state at 0.87).
- **rock_mechanics**: `classify_failure_mode` uses the Mohr-Coulomb
  differential strength 2(c·cosφ + σ3·sinφ)/(1 − sinφ) and picks the mode
  from whichever limit (brittle or yield) is lower: unconfined at 200 MPa is
  Brittle (was Ductile). NaN input is Stable.
- **rock_mechanics**: `brittle_ductile_transition_depth` solves the same
  criterion: granite with c = 10 MPa, φ = 30° is 2178 m (was 4251 m); φ ≤ 0
  or g ≤ 0 return ∞ (never ductile) instead of 0.
- **rock_mechanics**: seismic velocity temperature coefficients are
  6.5 × 10⁻⁵ (P) and 8 × 10⁻⁵ (S) per °C (Christensen & Mooney 1995;
  Christensen 1979); 1.1.0's 4 × 10⁻⁴ and 5 × 10⁻⁴ were ~6× too large.
  NaN temperature gives NaN (was 0.5·V₀).
- **rock_mechanics**: `velocity_depth_profile(.., 0)` returns the surface
  point (was a NaN depth) and `steps` is capped at `MAX_PROFILE_STEPS`;
  `weathered_material` keeps Poisson's ratio below 0.49 (ν ≥ 0.385 inputs
  made the bulk modulus negative); `infinite_slope_safety_factor` for a
  cohesionless slope at zero depth is tanφ/tanα (was ∞).
- **geothermal** (`thermodynamics`): `intrusion_cooling` and
  `intrusion_cooling_time` use Jaeger's (1964) conductive cooling of a sheet
  in country rock, T_centre = T_c + ΔT·erf(a/(2√(κt))). 1.1.0's
  exp(−π²κt/a²) cooled a 100 m sheet halfway in 5.6 years; it takes 87.
  Non-positive half-width or diffusivity give NaN / `None`.
- **geothermal**: `contact_aureole_temperature` is the peak temperature of
  Jaeger's solution (closed form, independent of κ): the contact reaches
  the mean of magma and country temperature, 1023 K for 1473/573 K (was
  1473 K); one half-width out 791 K (was 904 K).
- **hydrology** (`fluids`): `hjulstrom_erosion_velocity` is a continuous
  two-branch fit with its minimum, 0.2 m/s, at 0.4 mm (1.1.0 jumped from
  0.52 to 5.0 m/s at 1 µm and from 0.10 to 0.032 m/s at 62.5 µm, where it
  put the minimum). `hjulstrom_deposition_velocity` is the Ferguson & Church
  (2004) settling velocity of quartz in water (0.126 m/s at 1 mm; 1.1.0's
  fit was ~10× low).
- **hydrology**: `is_grain_mobile` compares against the grain-size
  dependent Soulsby & Whitehouse (1997) threshold (0.077 at 0.1 mm, 0.031 at
  0.5 mm) instead of 0.047; `shields_parameter` is NaN for a grain no denser
  than the fluid or a non-positive diameter.
- **hydrology**: `fluids::sediment_laden` uses Krieger–Dougherty viscosity
  (2.75× water at φ = 0.3, 84× at 0.6; the dilute Einstein form gave 1.75×
  and 2.5×).
- **hydrology**: `theis_drawdown` and `cooper_jacob_drawdown` return NaN
  for invalid or NaN input (was 0, which reads as "no drawdown"), ±∞ at the
  well axis (negative for injection) and 0 before pumping or for Q = 0; `radius_of_influence` returns NaN for
  non-positive T or S; `well_function(NaN)` is NaN (was 0).
- **hydrology**: pravash 1.3's `reynolds_number` uses |v|, so
  `flow_regime` classifies negative velocities correctly (1.2 called them
  laminar).
- **geothermal**: ushma 1.4 rejects NaN and negative inputs, so
  `heat_flux`, `rock_thermal_diffusivity` and `volatile_pressure` return
  `None` for them.

Robustness and validation:
- **grid**: `GeologicGrid::get` returns `None` outside the grid and `set`
  ignores (and logs) an out-of-range position — both panicked. The index
  is checked against the cell storage, so changing the public `nx`/`ny`
  can no longer cause out-of-bounds access. `GeologicGrid::new` with a size
  that overflows or cannot be allocated makes an empty grid (`try_new`
  returns `None`) instead of panicking.
- **grid**: `StrikeDip::dip_direction` wraps negative strikes (strike −100
  gave −10°, now 350°).
- **grid**: `StratigraphicColumn::add_layer` ignores (and logs) a negative
  or non-finite thickness, which used to corrupt every later layer's depth.
- **serde**: `MohsHardness`, `SoilComposition`, `Rock`, `OreDeposit`,
  `GeologicGrid` and `StratigraphicColumn` validate on deserialization
  (`#[serde(try_from)]`) — invalid data such as a Mohs hardness of 42, an
  ore deposit with negative tonnage, or a grid with too few cells is
  rejected instead of bypassing the constructor. `StratigraphicColumn`
  recomputes `depth_top_m` from the thicknesses. The wire formats, type
  names included, are unchanged in every serde format.
- **constructors**: `SoilComposition::new`, `Rock::new` and
  `OreDeposit::new` reject NaN and infinite values (NaN passed their
  `< 0` checks).
- **stratigraphy**: `sediment_supply_ratio` returns ±∞ (NaN for 0/0) for
  zero supply instead of panicking.
- **logging**: `logging::init` uses `try_init`, so calling it when a
  subscriber is already installed is a no-op instead of a panic; it writes
  to stderr.

### Added
- `try_classify_tas` (`None` off the diagram or for NaN), `classify_shand`,
  `alkalinity_index`, `MajorOxides::shand_classification`,
  `MajorOxides::mg_number_total_iron` (FeOᵀ = FeO + 0.8998·Fe₂O₃).
- `IsotopeSystem::branching_fraction`, `K40_LAMBDA_TOTAL`,
  `K40_LAMBDA_EC_AR`, `C14_LIBBY_MEAN_LIFE` and `c14_conventional_age`
  (−8033·ln F, Stuiver & Polach 1977; `c14_age` stays the 5730-yr decay age).
- `SeaLevelCycle::systems_tract_at`, `glaciology::isostatic_relaxation_time`
  (any load wavelength), `critical_shields_parameter` (`fluids`).
- `GeologicGrid::try_new` and `try_set`, `StratigraphicColumn::try_add_layer`
  and `layers`.
- `MAX_CUTOFF_STEPS`, `MAX_PROFILE_STEPS` (`mechanics`).
- `MohsHardness: TryFrom<f64>` and `f64: From<MohsHardness>`.
- Serde derives for `Formula` (+ `Eq`), `KhanijError` (+ `Clone`,
  `PartialEq`, `Eq`), `BudgetResult` (+ `Copy`, `PartialEq`),
  `AlterationZone`, `HydrothermalConditions` (+ `PartialEq`),
  `StratigraphicPosition`, `WalthersLaw` (+ `Debug`, `Clone`, `Copy`,
  `Default`, `PartialEq`, `Eq`), `FailureMode`, `TransportRegime`; Serialize
  for `WeatheringReaction`.
- `WalthersLaw::lateral_equivalent` is symmetric (Fluvial and Lacustrine now
  list Glacial) and adds coastal dunes (Eolian–Shoreface), prodelta
  (Deltaic–Shelf) and glaciomarine (Glacial–Shelf) neighbours.
- Tests: 838 (503 unit + 28 integration + 307 doc-tests, up from 712), with
  serde roundtrip tests for every public type, regression tests for each
  fixed bug, and every optional feature tested on its own.
- Benchmarks: 147 (up from 111), adding bridge, weather, soorat, grid,
  isochron, column and changed-function benches.

### Changed
- **toolchain**: MSRV 1.89 → 1.100 (edition 2024, latest stable); CI MSRV
  job, CLAUDE.md, README and CONTRIBUTING updated.
- **deps**: kimiya 1.1.1 → 1.2.0, pravash 1.2.0 → 1.3.0, ushma 1.3.0 →
  1.4.0, dravya 1.2.0 → 1.2.1, badal 1.1.0 → 1.1.1 (the old MSRV held all
  five back); floors raised to hisab 1.4, serde 1.0.230, thiserror 2.0.21,
  tracing 0.1.45, tracing-subscriber 0.3.24, criterion 0.8.2,
  serde_json 1.0.157.
- **manifest**: redundant `homepage` removed (cargo warned); docs.rs builds
  with all features.
- **deny**: checks all features; dropped the deprecated `GPL-3.0` id.
- **benches**: every input goes through `std::hint::black_box` — 1.1.0's
  harness let the compiler fold many pure calls on constant arguments, so
  they measured 1–2 ns. Each feature group runs when its own feature is
  enabled (1.1.0 ran them only with all four features at once).
- **scripts**: `bench-history.sh` benches with all features, stamps each run
  with date, commit and label, records only result lines, and forwards
  extra criterion arguments.
- **docs**: corrected and sourced documentation throughout (units, sign
  conventions, model limitations — e.g. `magma_viscosity` is flagged as an
  uncalibrated index, the energy-cone α is the Heim angle, `heat_flux`
  returns watts, metamorphic facies fields as implemented); architecture
  overview, roadmap and SECURITY.md supported versions updated.

### Performance
Pinned A/B on one core (`taskset`, no other load): the 1.1.0 library and
1.1.1, both built with the same dependency lockfile, all features, and the
new `black_box` harness, two interleaved rounds of 3 s criterion
measurements, medians in ns. Unchanged control benches (well_function,
theis_drawdown, gibbs_formation, euler_pole_velocity) agree within 2 % or
1 ns. `bench-history.csv` holds the full-suite baseline (1.1.0 harness) and
post-review runs; the 1.1.0 harness constant-folded many calls, so compare
with this A/B, not across those two records.

Faster:
- ore/is_economically_viable: 374 → 6 (−98 %); net_present_value: 310 → 10
  (−97 %) — closed forms replace 50-panel Simpson integration
- weathering/physical_weathering_rate: 48 → 1 (−98 %);
  chemical_weathering_rate: 130 → 18 (−86 %) — closed forms replace
  20-panel Simpson
- mohs_from_vickers: 138 → 12 (−91 %) — exact table inverse replaces
  bisection
- hjulstrom_deposition_velocity: 11 → 3 (−73 %)
- layer_at_depth (64 layers): 38 → 10 (−75 %) — binary search;
  building a 64-layer column: 1492 → 862 (−42 %) — O(1) instead of O(n)
  depth per layer
- grid_get 2 → 1, soil_texture 3 → 2, d_spacing (cubic) 7 → 6

Slower (the cost of the accuracy and robustness fixes):
- classify_tas: 2 → 12 (Le Bas point-in-polygon; 43 deep in the trachyte
  field, 363 for the nearest-field fallback off the diagram);
  major_oxides_tas 3 → 30 (volatile-free normalisation + polygons)
- d_spacing quartz (101): 10 → 36 — general triclinic formula with three
  cosines (54 with `sin_cos`, rewritten as 1 − cos²)
- intrusion_cooling 6 → 28, contact_aureole_temperature 5 → 38,
  intrusion_cooling_time 7 → 92 — Jaeger erf solutions (134 before the
  Newton early exit)
- is_grain_mobile 2 → 30 — Soulsby–Whitehouse θ_cr (cube root + exp)
- isochron_age (6 points) 20 → 30 — two-pass centred sums; K-Ar /
  isotope_system_age 4 → 6–7 — branching fraction
- glen_flow_law 12 → 16, ice_velocity_depth_integrated 28 → 36 — two-branch
  Arrhenius instead of exp2
- formula parsing +4 % to +24 % (simple 170 → 162, complex 427 → 467,
  hydrate 382 → 474, unicode 438 → 520) — element validation and overflow
  checks; ASCII input now skips the normalisation allocation and repeated
  symbols no longer allocate, which won back part of it
- mohs_to_vickers 0 → 6, bridge_mohs_to_vickers 11 → 16 — table
  interpolation with `powf` (1.1.0's cubic was folded to a constant by the
  compiler in the old harness)
- soorat grid viz (64×64) 28.2 → 34.0 µs — bounds-checked `get`
- 1–3 ns NaN/validation guards: ocean_depth_m 2 → 5 (plate-model branch),
  transport_regime 2 → 5, cutoff_grade 1 → 3, soil_composition_new 1 → 4,
  estimated_ore_grade 6 → 9, bragg_angle 5 → 7

## [1.1.0]

### Added
- **bridge** — cross-crate primitive-value bridges for dravya (Mohs to Vickers, porosity to permeability, elastic to P-wave), ushma (depth to temperature, conductivity to heat flow), kimiya (element to oxide %, grade to yield)
- **integration/soorat** — feature-gated `soorat-compat` module with visualization data structures: `GeologicGridVisualization` (rock type/age map from `GeologicGrid`), `CrystalVisualization` (unit cell lattice vectors), `StratColumnVisualization` (stacked layers), `StrikeDipMarker` (orientation symbols)

### Updated
- hisab 1.1.0 -> 1.3.0, badal 1.0.0 -> 1.1.0, dravya 1.0.0 -> 1.1.0, kimiya 1.0.0 -> 1.1.0, pravash 1.1.0 -> 1.2.0, ushma 1.0.0 -> 1.3.0, zerocopy 0.8.47 -> 0.8.48

### Changed

- **f32 → f64 standardization** — all numeric types unified to `f64` across
  `mineral.rs`, `rock.rs`, `soil.rs`, `weathering.rs`, and `ore.rs` for
  consistent precision. Breaking change from 0.1.0.
- **`fractional_crystallization()`** now returns `Option<f64>` instead of
  panicking on invalid `f_remaining`. Breaking change from 0.1.0.
- **`from_vickers()`** now uses `hisab::num::bisection` instead of hand-rolled
  binary search.
- **`well_function()`** now uses `hisab::calc::integral_gauss_legendre` with
  log-substitution instead of manual series expansion.

### Added

- **291 doc-tests** across all 24 modules (up from 8). Every public function,
  struct, and enum now has runnable examples.
- **111 benchmarks** covering all modules including feature-gated ones (up from
  19 covering 7 modules).
- **7 new integration tests** — serde roundtrips for 11 types, cross-module
  workflows (mineral→formula pipeline, crystallography→Bragg, timescale
  consistency, tectonics ocean floor, sediment budget, volcanic eruption
  cascade).
- **3 new examples** — `dating.rs` (radiometric dating workflow),
  `rock_cycle.rs` (full cycle simulation), `ore_deposit.rs` (economics
  evaluation).
- **`GRAIN_CLASSES`** and **`GRAIN_DIAMETERS`** re-exported from `lib.rs`.
- **README.md** — comprehensive crate documentation with quick-start, feature
  matrix, and module overview.
- **CONTRIBUTING.md** — contributor guide with workflow, code style, and module
  checklist.
- **SECURITY.md** — security policy with SLA table, GitHub Advisory reporting,
  and coordinated disclosure.
- **CODE_OF_CONDUCT.md** — Contributor Covenant 2.1 with enforcement details.
- **docs/architecture/overview.md** — module map, design principles, data flow,
  feature independence, dependency inventory.
- **docs/development/roadmap.md** — scope, completed work, P1/P2/P3 backlog,
  consumer crates, crate boundaries.
- **benchmarks.md** — benchmark tracking baseline.
- CI: bench job, coverage threshold (80%), multi-target release builds.

### Quality

- 693 tests (374 unit + 28 integration + 291 doc-tests), 0 failures
- 111 criterion benchmarks, all modules covered
- 0 clippy warnings, 0 doc warnings
- codecov target: 80% project, 75% patch

## [0.1.0] — 2026-03-26

Initial release of the khanij geology and mineralogy engine.

### Core modules (always available)

- **mineral** — 15 mineral presets (full Mohs reference scale: talc through diamond, plus olivine, pyrite, magnetite, halite, gypsum, muscovite), `MohsHardness` newtype with Vickers/Knoop conversion, `Luster` enum
- **formula** — chemical formula parser supporting standard notation, parenthesized groups, Unicode subscripts, hydrates (`CaSO4·2H2O`), and solid solutions (`(Mg,Fe)2SiO4`)
- **crystal** — 7 crystal systems with symmetry orders
- **crystallography** — unit cell parameters, Miller indices, d-spacing calculation, Bragg's law, 4 preset unit cells (halite, quartz, calcite, diamond)
- **rock** — 13 rock presets (granite, basalt, obsidian, rhyolite, limestone, sandstone, shale, conglomerate, marble, slate, gneiss, quartzite, schist), validated constructors, bulk density calculator, `GeologicalProcess` enum for typed rock cycle transitions
- **soil** — full USDA soil texture triangle (12 classes), 12 soil orders with fertility/environment, 6 horizon types, `SoilProfile` with order classification, pH classification, CEC, available water capacity, hydraulic conductivity
- **ore** — `OreDeposit` with validation, `ResourceCategory` (Measured/Indicated/Inferred), cutoff grade, tonnage-grade curves, net present value, economic viability with diminishing returns
- **weathering** — physical and chemical weathering rates via hisab numerical integration, RUSLE erosion model, freeze-thaw cycling
- **sediment** — source-to-sink sediment budget, stream power transport capacity, sediment delivery ratio, denudation rate
- **timescale** — 4 eons, 3 eras, 12 periods, 7 Cenozoic epochs with ICS 2023 boundaries, `classify_age()` for full stratigraphic position
- **dating** — 7 isotope systems (U-Pb, K-Ar, Rb-Sr, C-14, Sm-Nd, Lu-Hf), isochron dating with linear regression, closure temperatures for common mineral-system pairs
- **tectonics** — Euler poles with velocity calculation, ridge classification (ultra-slow to ultra-fast), subduction zone geometry, ocean floor age, lithosphere thickness, ocean depth from plate age
- **texture** — Wentworth/Udden grain size scale with phi conversion, Folk & Ward sorting, Powers roundness, igneous texture classification, metamorphic fabric types
- **geochemistry** — TAS diagram classification (16 rock types), Mg#, alumina saturation index, Rayleigh fractional crystallization, `MajorOxides` with validation
- **volcanic** — VEI scale (0-8), magma viscosity from composition, eruption column height (Sparks 1986), pyroclastic flow runout, Jeffreys lava flow velocity, magma type classification
- **hydrothermal** — alteration zone classification (potassic/phyllic/argillic/propylitic), metal solubility and precipitation rate models, ore grade estimation from fluid focusing
- **grid** — 2D geologic grid with `GeologicUnit` cells, `StrikeDip` with dip direction, `StratigraphicColumn` with layer stacking and depth lookup
- **stratigraphy** — systems tracts (LST/TST/HST/FSST), sea level cycles, accommodation space, sediment supply ratio, Walther's law lateral facies equivalents
- **glaciology** — Glen's flow law, Weertman basal sliding, mass balance, ELA, isostatic depression and rebound, depth-integrated ice velocity
- **error** — `KhanijError` with `thiserror`, 4 variants

### Optional features

- **`chemistry`** (kimiya) — `Mineral::molecule()` and `molecular_weight()` via formula parser, `dissolution_rate()` with Arrhenius kinetics, `lattice_energy()` (Born-Lande), `ionic_radius()` lookup, weathering reaction products for 6 minerals, mineral stability module with Gibbs energy, reaction thermodynamics, equilibrium temperature
- **`thermodynamics`** (ushma) — geothermal heat flux, temperature-at-depth, thermal diffusivity, heat storage, lithostatic pressure, Gibbs free energy, volatile pressure, metamorphic facies classification (7 facies), intrusion cooling model, contact aureole temperature
- **`fluids`** (pravash) — Stokes settling velocity, Hjulstrom curve (erosion/deposition thresholds), Shields parameter, flow regime classification, Darcy groundwater flow, Theis well drawdown, Cooper-Jacob approximation, radius of influence, brine and sediment-laden fluid presets, SPH simulation setup
- **`mechanics`** (dravya) — seismic P-wave and S-wave velocities, Vp/Vs ratio, Poisson's ratio from velocities, velocity-depth profiles with temperature correction, Mohr-Coulomb failure criterion and safety factor, Drucker-Prager conversion, brittle-ductile transition depth, infinite slope stability, 8 rock material presets, weathered material degradation model
- **`weather`** (badal) — climate-driven weathering from `AtmosphericState` (physical, chemical, erosion), freeze-thaw cycle estimation, combined weathering intensity index
- **`logging`** — tracing-subscriber initialization via `KHANIJ_LOG` env var

### Infrastructure

- 395 tests (374 unit + 21 integration)
- Criterion benchmarks for minerals, hardness, rock cycle, soil, weathering, ore economics, formula parser
- Working example (`examples/basic.rs`)
- `cargo fmt`, `cargo clippy`, `cargo audit`, `cargo deny`, `cargo doc` all clean
- GPL-3.0-only license
- Rust 2024 edition, MSRV 1.89
