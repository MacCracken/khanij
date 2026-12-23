# 003 — The register of divergences from Rust 1.1.1

**Status**: Accepted; a row for each conflict found
**Date**: 2026-12-22

## Context

Accuracy wins over Rust 1.1.1, and each conflict is to be shown with both values ([ADR 001](001-cyrius-port.md)). Rust 1.1.1 was built outside
this repository and run once on the truth gate's rows; its column below is that record.

## Decision

Each difference is one of the rows below. In A and B the arguments are the truth gate's, in the order of the case in
`scripts/oracle/cases.py`; `truth.py --register` holds the fourth column to the built library, and A's numbers to the exact values as
well. Rust's figures are printed as Rust prints them, shortest that reads back.

### A. Where the numbers differ

| Function | Arguments | Rust 1.1.1 | Accurate, and khanij 2.0.0 | Why |
|---|---|---|---|---|
| `c14_age` | `0.5` | 5729.90973431384 | 5730 | λ was rounded to 0.00012097 a year; the documented half-life is 5730 years, so λ = ln 2/5730 |
| `c14_age` | `0.35` | 8678.367566327832 | 8678.504280314515 | the same: 0.14 years |
| `c14_fraction_remaining` | `10000` | 0.2982867520339359 | 0.2982924364237143 | the same |
| `isotope_decay_constant` | `4` | 0.00012097 | 0.0001209680943385594 | the same constant |
| `isotope_half_life_years` | `4` | 5729.90973431384 | 5730 | the same constant |
| `age_from_ratio` | `1e-10, 1e-10` | 1.000000082690371 | 0.99999999995 | ln(1 + D/P) lost the digits of a small ratio; log1p keeps them |
| `age_from_ratio` | `1.55125e-10, 1e-17` | 0 | 6.446414182111201e-08 | the same: a ratio under 1.1e-16 gave an age of 0 |
| `isotope_age` | `0, 1e-9` | 6.446414712266694 | 6.446414178887994 | the same, for U–Pb |
| `oxides_mg_number_total_iron` | `50,1,15,3,8,0.2,7,10,2.5,1,0.2,0.5` | 0.5383666484374415 | 0.5383659339052433 | molar masses of the oxides had 4 or 5 digits; now from the CIAAW's weights of 2024 |
| `alumina_saturation_index` | `14,1.5,3.5,5` | 1.007387479475518 | 1.0073918275081388 | the same masses |
| `oxides_asi` | `72,0.3,14,1.5,1,0.05,0.5,1.5,3.5,5,0.1,0.5` | 1.007387479475518 | 1.0073918275081388 | the same masses |
| `alkalinity_index` | `14,3.5,5` | 1.2533588201634642 | 1.253362779769641 | the same masses |
| `element_to_oxide` [1] | `0, 30` | 56.685 | 56.68324501467269 | factors had 5 digits: Si to SiO₂ |
| `element_to_oxide` [1] | `1, 8.6` | 16.2497 | 16.249196904206173 | Al to Al₂O₃, by weight |
| `hydraulic_conductivity` | `1` | 61 | 61.1 | Rawls et al. (1982) has 61.1 mm/h for loamy sand; Rust rounded the table to whole numbers |
| `hydraulic_conductivity` | `2` | 26 | 25.9 | sandy loam |
| `hydraulic_conductivity` | `3` | 13 | 13.2 | loam |
| `hydraulic_conductivity` | `4` | 7 | 6.8 | silt loam, and silt with it |
| `hydraulic_conductivity` | `6` | 4 | 4.3 | sandy clay loam |
| `hydraulic_conductivity` | `7` | 2 | 2.3 | clay loam |
| `glen_rate_factor` | `-50` | 2.5652520569664258e-27 | 2.5659538012468108e-27 | R was 8.314; the SI of 2019 fixes 8.31446261815324 J/(mol·K) |
| `glen_rate_factor` | `0` | 2.397734247425964e-24 | 2.3974775334441345e-24 | the same |
| `glen_flow_law` | `1e5, -20, 3` | 1.184635436084798e-10 | 1.1847068439777067e-10 | the same |
| `ice_surface_velocity` | `0.05, 500, -10` | 31.369251917533155 | 31.337126195199172 | g was 9.81; standard gravity is 9.80665 m/s², and it enters cubed |
| `isostatic_relaxation_time` | `1e21, 1e6` | 12300.505221371093 | 12304.707134612781 | g was 9.81 |
| `isostatic_rebound_time` | `1e21` | 4100.168407123698 | 4101.5690448709265 | g was 9.81 |
| `hjulstrom_deposition_velocity` | `0.0005` | 0.07104963526271746 | 0.07103366882463234 | g was 9.81 |
| `plate_velocity` | `0.5, 30` | 27.798731661139676 | 27.798769933592187 | Earth's mean radius was 6371.0 km; GRS 80 has 6371.0087714 |
| `plate_max_velocity` | `1` | 111.19492664455872 | 111.19507973436875 | the same radius |
| `arrhenius_weathering_rate` | `1e10, 200000, 288.15` | 5.5658977933928845e-27 | 5.565897801956388e-27 | R was 8.314462618 |
| `mineral_weathering_rate/Olivine` | `288.15` | 7.580321418025672e-12 | 7.580321418180164e-12 | the same R |
| `mineral_weathering_rate/Feldspar` | `288.15` | 2.2854075917927534e-13 | 2.285407591815158e-13 | the same R |
| `intrusion_cooling` | `1473.15, 573.15, 100, 1e-6, 1e10` | 1041.6000146742724 | 1041.5998900317418 | erf was an approximation good to 1e-7; now correctly rounded |
| `intrusion_cooling_time` | `1473.15, 573.15, 800, 50, 1e-6` | 12104596791.512493 | 12104610470.131954 | the same erf, inverted: 13 700 of 1.2e10 seconds |
| `contact_aureole_temperature` | `1473.15, 573.15, 50, 100` | 93.22214430038775 | 93.22213744136555 | the same erf |
| `well_function` | `0.01` | 4.037929576538118 | 4.037929576538114 | a quadrature with its tail cut at u + 40; now E₁'s series and continued fraction |
| `well_function` | `300` | 1.7103842768041073e-133 | 1.71038427680451e-133 | the same |
| `theis_drawdown` | `0.01, 0.001, 0.0001, 1000, 1000` | 4.25651918082732e-13 | 4.2565191808271254e-13 | the same W(u) |
| `sea_level_at` | `100, 1e6, 1e12` | -4.463824362721742e-08 | 0 | sin(2πt/P) after a million whole periods is 0; the phase is reduced before π enters |
| `principal_stresses` [2] | `1, 2, 3, 0, 0, 0` | 1.0000000000000002 | 1 | acos lost half the digits near equal stresses; now from invariants without cancellation |
| `principal_stresses` [1] | `1, 1, 1, 1, 1, 1` | 4.440892098500626e-16 | 0 | the same: two of the three are 0 |
| `mohr_coulomb_safety_factor/exact` | `0, -3000000, 0, 123456.789, 0, 20000000, 0, 0.6` | 1.6506759780208398e-06 | 1.6506759780646305e-06 | the same stresses |
| `pyroclastic_flow_runout` | `1000, 89` | 17.45506492821767 | 17.45506492821759 | tan of an angle in degrees; now reduced in degrees |
| `tonnage_grade_curve` | `1,1,1,0,0, 0.01,0.06,0.11,0.11,0.11, 2, 1` | 0.060000000000000005 | 0.06 | blocks at 0.01, 0.06 and 0.11, two steps: Rust's middle cutoff was an ulp high |
| `tonnage_grade_curve` [1] | `1,1,1,0,0, 0.01,0.06,0.11,0.11,0.11, 2, 1` | 1 | 2 | so its tonnage left the block at 0.06 out |
| `tonnage_grade_curve` [2] | `1,1,1,0,0, 0.01,0.06,0.11,0.11,0.11, 2, 1` | 0.11 | 0.08499999999999999 | and the mean grade with it |
| `tonnage_grade_curve` | `1,1,1,0,0, 0.01,0.03,0.05,0.05,0.05, 2, 1` | 0.03 | 0.030000000000000002 | the other way: the double nearest to the middle of 0.01 and 0.05, as doubles, is not 0.03 |
| `tonnage_grade_curve` [1] | `1,1,1,0,0, 0.01,0.03,0.05,0.05,0.05, 2, 1` | 2 | 1 | so the block at 0.03 is under it. Whoever typed 0.03 may prefer Rust's answer; exact arithmetic does not give it |
| `d_spacing` | `5, 5, 5, 90, 90, 90.0000000005, 1, 1, 0` | 3.5355339059327378 | 3.535533905917311 | an angle within 1e-9° of 90 was taken for 90 |
| `bulk_density_from_minerals` | `0.1,0.1,0.1,0.1,0.1,0.1,0,1` | 0.030000000000000006 | 0.030000000000000002 | sums are taken in double-double and rounded once |
| `dip_direction` | `1e17` | 16 | 10 | the strike is reduced by 360 before 90 is added, not after |

Of the 144 numerical functions, 43 of Rust's miss the limit of [ADR 002](002-truth-and-bits.md) on the gate's rows. On those rows the largest
relative errors were: `age_from_ratio` and `isotope_age` without bound for small ratios (half the rows are wrong by 5e-7 or more),
`ice_surface_velocity` 1.1e-3, `glen_rate_factor`, `isostatic_relaxation_time` and `hjulstrom_deposition_velocity` 3.4e-4 to 3.6e-4, `element_to_oxide`
3.1e-5, `intrusion_cooling_time` 1.9e-5, `c14_age` 1.6e-5, `principal_stresses` 1.3e-5, `oxides_mg_number_total_iron` 1.1e-5.

### B. Where Rust answered an impossible question

Rust's documentation does not state these answers, so the rule of ADR 001 holds: a NaN, or the limit where there is one.

| Function | Arguments | Rust 1.1.1 | Accurate, and khanij 2.0.0 | Why |
|---|---|---|---|---|
| `basal_sliding_velocity` | `1e5, 0` | 0 | ∞ | its documentation asks for N > 0; the law 1/N has no limit there |
| `basal_sliding_velocity` | `1e5, -1e5` | 0 | NaN | a negative effective pressure |
| `slab_depth` | `90, 100` | 1.633123935319537e+18 | ∞ | a vertical slab has no depth at a distance |
| `ocean_floor_age` | `100, 0` | 0 | ∞ | a ridge that does not spread |
| `ocean_floor_age` | `100, -1` | 0 | NaN | a negative rate |
| `vp_vs_ratio` | `1, 0.5, 1` | 1.1547005383792515 | ∞ | ν = 0.5: a rock that cannot be compressed; Rust took its bulk modulus for 0 |
| `porosity_to_permeability` | `0.999, 1e-6` | 5.390549999999989e-11 | 5.53890554999999e-09 | the porosity was held at 0.99 without a word in the documentation |
| `porosity_to_permeability` | `1, 1e-6` | 5.390549999999989e-11 | ∞ | the same: Kozeny–Carman has no limit there |
| `porosity_to_permeability` | `1.1, 1e-6` | 5.390549999999989e-11 | NaN | the same: no such porosity |
| `grade_to_yield` | `5, 1.1` | 50 | NaN | a recovery over 100 % was held at 100 % without a word in the documentation |
| `porosity_from_density` | `2.65, 0` | 0 | NaN | grains without density |
| `porosity_from_density` | `1.63, 1.08` | 0 | NaN | a rock denser than its grains |
| `sediment_delivery_ratio` | `-1` | 1 | NaN | a negative area |
| `denudation_rate` | `100, 0, 1` | 0 | NaN | no area |
| `denudation_rate` | `100, 1, 0` | 0 | NaN | no density |
| `lithosphere_thickness` | `-1` | 0 | NaN | a negative age |
| `ocean_depth` | `-1` | 2500 | NaN | a negative age |
| `elastic_to_p_wave_velocity` | `5e10, 0` | 0 | NaN | no density |
| `infinite_slope_safety_factor` | `10000, 0.5, 26500, 5, 2` | ∞ | NaN | a slope past the vertical |
| `heat_flux` | `2.5, -1, 373.15, 288.15, 1000` | -0.2125 | NaN | a negative area, which its documentation refuses |
| `heat_flux` | `2.5, 1, 373.15, 288.15, -1000` | -0.2125 | NaN | a depth that is not positive, which its documentation refuses |

Kept, since 1.1.1 documents them: a magnesium number of 0 for a rock with neither iron nor magnesium, an alumina saturation of ∞ without
alkalis or lime, a lava that does not flow on level ground, 0 HV for a Mohs number that is not positive, an infinite viscosity at absolute
zero, no eruption column without an eruption, Theis's drawdown of 0 before pumping starts, the clamps on moisture, cover and saturation, and
no equilibrium temperature for a reaction whose |ΔS| is under 1e-10.

### C. Classes

| Function | Input | Rust 1.1.1 | khanij 2.0.0 | Why |
|---|---|---|---|---|
| `classify_vei` | NaN; −1 | V0; V0 | none | rule 1 of ADR 001, for this row and those to `transport_regime` |
| `classify_magma` | NaN; −1 | Felsic; Ultramafic | none | |
| `classify_ridge` | NaN; −1 | UltraFast; UltraSlow | none | |
| `classify_grain_size` | NaN; −1 | Boulder; Clay | none | |
| `classify_sorting` | NaN; −1 | ExtremelyPoorlySorted; VeryWellSorted | none | |
| `classify_facies` | NaN | Zeolite | none | |
| `classify_alteration` | NaN | Unaltered | none | |
| `classify_asi` | NaN | Metaluminous | none | |
| `classify_systems_tract` | NaN | Transgressive | none | |
| `classify_ph` | NaN | VeryStronglyAlkaline | none | a pH of −1 stays UltraAcid |
| `classify_tas` | NaN | Foidite | none | |
| `transport_regime` | NaN | Deposition | none | |
| `classify_tas` | SiO₂ 70, alkalis 12.9 | Trachyte | Rhyolite | the corner of the two fields is (69, 13) in Le Maitre et al., not (71.8, 13.5) |
| `classify_tas` | 42.5, 7.9 | Tephrite | Foidite | a point on a border goes to the field on one side by an exact test, not by how a product rounds |
| `classify_tas` | 59.3, 12.6 | Trachyte | Phonolite | the same |
| `classify_tas` | 64.8, 7.3 | Dacite | Trachyte | the same |
| `SoilComposition::new` | 0.33, 0.33, 0.33 | refused | accepted | the documented tolerance on the sum is ±0.01, and 0.99 is within it |
| `SoilComposition::new` | 0.34, 0.34, 0.33 | refused | accepted | the same, at 1.01 |

On a grid of 0.1 wt% over the whole diagram, 1 410 of 72 611 points change their TAS field: 1 400 by the corner, ten on borders. Of whole
percentages that sum to 99, Rust refused 4 616 of 5 050 soils; of those that sum to 101, 5 155 of 5 253. No soil that Rust accepted changes its
texture, and no point of 18 144 changes its metamorphic facies, though g there is 9.80665 and was 9.81.

### D. Tables and constants

| What | Rust 1.1.1 | khanij 2.0.0 | Source |
|---|---|---|---|
| halite, a | 5.64 Å | 5.6401 Å | Walker et al. 2004 (COD 9003308) |
| quartz, a and c | 4.913, 5.405 Å | 4.9137, 5.4047 Å | Kihara 1990 (COD 9005017) |
| calcite, a and c | 4.989, 17.062 Å | 4.9896, 17.061 Å | Effenberger et al. 1981 (COD 9017359) |
| diamond, a | 3.567 Å | 3.56672 Å | Straumanis & Aka 1951 (COD 9012290) |
| corundum, molar mass | 101.961 g/mol | 101.9600768 | CIAAW 2024, for this row and those below |
| muscovite | 398.303 | 398.3019152 | |
| apatite | 556.758 | 556.75468916 | |
| feldspar (KAlSi₃O₈) | 278.327 | 278.3268384 | |
| halite | 58.443 | 58.43976928 | chlorine was 35.453; the abridged value is now 35.45. Apatite has it too |
| fluorite | 78.07400000000001 | 78.074806324 | |
| topaz | 218.05500000000004 | 218.054883124 | |
| elements without a standard atomic weight (Tc, Pm, Po to Ac, Np and beyond) | a mass number | `KHANIJ_ERR_NOT_FOUND` | the CIAAW gives none |

Quartz, calcite, talc, pyrite, magnetite, gypsum, olivine and diamond keep their molar masses to all printed digits, but for sums that Rust
rounded on the way (olivine 252.38100000000003, now 252.381).

### E. The bridge to kimiya

| Function | Arguments | Rust 1.1.1 | khanij 2.0.0 | Why |
|---|---|---|---|---|
| `reaction_gibbs` | CaCO₃ → CaO + CO₂ | 130.40999999999997 kJ/mol | 130.41 | kimiya's entries are decimals and are summed as decimals |
| `reaction_enthalpy` | the same | 178.30000000000018 kJ/mol | 178.3 | the same |
| `equilibrium_temperature` | the same | 1109.9352589641446 K | 1109.935258964143 | the same |

### F. Behaviour

| Where | Rust 1.1.1 | khanij 2.0.0 |
|---|---|---|
| ten beds of 0.1 m in a column | 0.9999999999999999 m thick | 1 m |
| an isochron whose ratios spread over 1e-7 | none | an age |
| a tonnage–grade curve of grades 1e-17 and 2e-17 | one point, as if the grades were one | a point for each cutoff |

## Consequences

- **Positive** — whoever moves from 1.1.1 finds each number that changes, and why.
- **Negative** — the register is kept by hand. A new conflict needs a row, and rows in C to F are held by the suites, not by the register's check.
