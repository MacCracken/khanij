# 003 — The register of divergences

**Status**: Accepted; a row for each kind of difference
**Date**: 2026-12-23

## Context

Accuracy wins over Rust 1.1.1, and each conflict is to be shown with both values ([ADR 001](001-cyrius-port.md)). khanij 2.0.0 kept answers that
1.1.1 documents though they are wrong or impossible, and followed it in constants whose source had been replaced. The owner of the library has
settled those conflicts: accuracy wins there too. So the register has three columns of values: Rust 1.1.1, khanij 2.0.0, and the accurate answer,
which khanij 2.0.1 gives. 35 substances of the bridge to kimiya were settled in 2.0.2; they have a table of their own at the end of E.
The bridge to dravya, of 2.1.0, has one at the end of F.

## Decision

Each kind of difference has a row below. In A, B and E the arguments are the truth gate's, in the order of the case in `scripts/oracle/cases.py`
(or `cases_chemistry.py`), and `[1]` names the second of its numbers. `truth.py --register` holds the fifth column to the built library and to
the exact value.

Where the 2.0.0 column has Rust's figure to the last digit or near it, the two agreed. Rust 1.1.1 was built once, outside this repository, and its
figures in A and B are what it printed. Fifty are not, because that build has no call for them: they are its formulas, read in `rust-old/` and
worked out in binary64, so their last digit may be off. Most are the isochrons of two or three points, the brittle–ductile depth, the time to
weathering failure, Vp/Vs, the available water, and brine and muddy water beyond their density. In C, D and F Rust's answers
are those of the build where it has the call, and read from the code elsewhere.

### A. Where a number differs

#### Minerals, crystals and maps

| Function | Arguments | Rust 1.1.1 | 2.0.0 | Accurate, and khanij 2.0.1 | Why |
|---|---|---|---|---|---|
| `element_to_oxide` [1] | `0, 30` | 56.685 | 56.68324501467269 | 56.68324501467269 | the same: Al to Al₂O₃ |
| `element_to_oxide` [1] | `1, 8.6` | 16.2497 | 16.249196904206173 | 16.249196904206173 | Al to Al₂O₃, by weight |
| `element_to_oxide` | `30, 0` | 64.179 | 64.17981128716397 | 64.17981128716397 | factors had 5 digits: Si to SiO₂ |
| `d_spacing` | `5, 5, 5, 90, 90, 90.0000000005, 1, 1, 0` | 3.5355339059327378 | 3.535533905917311 | 3.535533905917311 | an angle within 1e-9° of 90 was taken for 90 |
| `d_spacing` | `5, 5, 5, 0.0001, 0.0001, 0.0001, 1, 1, 1` | NaN | 4.999999995572182 | 4.999999999997462 | the reciprocal metric cancels at small angles |
| `dip_direction` | `1e17` | 16 | 10 | 10 | the strike is reduced by 360 before 90 is added, not after |
| `dip_direction` | `-90.00000000000001` | 0 | 0 | 359.99999999999994 | 360 less 1.4e-14 is not 0: the greatest double below 360 |
| `porosity_to_permeability` | `0.999, 1e-6` | 5.390549999999989e-11 | 5.53890554999999e-09 | 5.53890554999999e-09 | the porosity was held at 0.99 without a word in the documentation |
| `porosity_to_permeability` | `1, 1e-6` | 5.390549999999989e-11 | ∞ | ∞ | the same: Kozeny–Carman has no limit there |
| `unit_cell_volume` | `5, 5, 5, 0.0001, 0.0001, 0.0001` | 0 | 3.297580299842422e-10 | 3.297580299629466e-10 | the cosines cancel; product of the sines of the half gaps |
| `crystal_view` [4] | `5, 5, 5, 0.0001, 0.0001, 0.0001` | 4.3634029675020134e-06 | 4.363323129980286e-06 | 4.363323129980286e-06 | the difference of the cosines cancels |
| `crystal_view` [5] | `5, 5, 5, 0.0001, 0.0001, 0.0001` | 7.557323087461813e-06 | 7.557497351462048e-06 | 7.55749735097399e-06 | the same; Rust took the height from c squared |
| `strike_dip_marker` [4] | `1, 2, -90.00000000000001, 30` | 0 | 0 | 359.99999999999994 | as dip_direction |
| `mohs_to_vickers` | `4` | 315 | 315 | 190 | fluorite, Handbook of Mineralogy 174 to 203; Broz, Cook & Whitney 2004, 1.9 GPa |
| `mohs_to_vickers` | `3.5` | 222.38480163896094 | 222.38480163896094 | 172.71363582531635 | the same, between calcite and fluorite |
| `mohs_to_vickers` | `4.5` | 410.51796550212026 | 410.51796550212026 | 318.82597133859724 | the same, between fluorite and apatite |
| `mohs_from_vickers` | `190` | 3.273978048295895 | 3.273978048295895 | 4 | fluorite's 190 |
| `mohs_from_vickers` | `315` | 4 | 4 | 4.488338221561724 | the same |
| `mohs_to_knoop` | `2` | 64.05 | 64.05 | 32 | gypsum; Knoop, Peters & Emerson 1939, listed in Winchell 1945, Table 3 |
| `mohs_to_knoop` | `3` | 164.85 | 164.85 | 135 | calcite; Knoop, Peters & Emerson 1939, listed in Winchell 1945, Table 3 |
| `mohs_to_knoop` | `4` | 330.75 | 330.75 | 163 | fluorite; Knoop, Peters & Emerson 1939, listed in Winchell 1945, Table 3 |
| `mohs_to_knoop` | `5` | 561.75 | 561.75 | 427 | apatite, middle of 360 to 493; Knoop et al. 1939, in Winchell 1945 |
| `mohs_to_knoop` | `6` | 834.75 | 834.75 | 560 | orthoclase; Knoop, Peters & Emerson 1939, listed in Winchell 1945, Table 3 |
| `mohs_to_knoop` | `7` | 1176 | 1176 | 750 | quartz, middle of 710 to 790; Knoop et al. 1939, in Winchell 1945 |
| `mohs_to_knoop` | `8` | 1498.3500000000001 | 1498.35 | 1250 | topaz; Knoop, Peters & Emerson 1939, listed in Winchell 1945, Table 3 |
| `mohs_to_knoop` | `9` | 2163 | 2163 | 2000 | corundum, Winchell 1945, his own, in the text (his table: 1700 to 2200) |
| `mohs_to_knoop` | `10` | 10500 | 10500 | 8000 | diamond, least of 8000 to 8500; Knoop et al. 1939, in Winchell 1945 |
| `mohs_to_knoop` | `6.5` | 990.7905934151777 | 990.7905934151777 | 648.074069840786 | between orthoclase and quartz of the same table |
| `depth_to_temperature` | `inf, 9329, -1.7976931348623157e308` | NaN | NaN | ∞ | the finite gradient's product overflowed: ∞ − ∞ |

#### Rocks

| Function | Arguments | Rust 1.1.1 | 2.0.0 | Accurate, and khanij 2.0.1 | Why |
|---|---|---|---|---|---|
| `principal_stresses` [2] | `1, 2, 3, 0, 0, 0` | 1.0000000000000002 | 1 | 1 | acos lost half the digits near equal stresses; now Jacobi's rotations in double-double, and the exact invariants for a stress far below the greatest |
| `principal_stresses` [1] | `1, 1, 1, 1, 1, 1` | 4.440892098500626e-16 | 0 | 0 | the same: two of the three are 0 |
| `mohr_coulomb_safety_factor/exact` | `0, -3000000, 0, 123456.789, 0, 20000000, 0, 0.6` | 1.6506759780208398e-06 | 1.6506759780646305e-06 | 1.6506759780646305e-06 | the same stresses |
| `bulk_density_from_minerals` | `3.11, 0.3, 3.24, 0.2, 3.17, 0, 0.05, 1` | 3.057699999999999 | 3.0576999999999996 | 3.0576999999999996 | third share 0.5: what the others leave plus the sixth number; sums rounded once |
| `porosity_from_density` | `1.31, inf` | 1 | NaN | 1 | grains of infinite density: the limit |
| `poisson_from_velocities` | `inf, 3000` | NaN | NaN | 0.5 | the limit of an infinite Vp |
| `mohr_coulomb_safety_factor` | `1000000, 1000000, 1000000, 0, 0, 0, 309336.2496096232, 0.3` | ∞ | ∞ | 0 | tension past the envelope's apex by less than a double shows |
| `mohr_coulomb_safety_factor` | `1000000, 1000000, 1000000, 0, 0, 0, 365028.49483042455, 0.35` | ∞ | 0 | ∞ | tension short of the apex by less than a double shows |
| `mohr_coulomb_safety_factor` | `14000000, 14000000, 14000000, 5.567339616162823e-13, 0, 8.727769814338269e-10, 5919105.062334544, 0.4` | ∞ | 294.4539772160971 | 294.42555699741786 | nearly hydrostatic, at the apex: the strength left had lost its digits |
| `mohr_coulomb_safety_factor` | `-7.409596925949725e-41, 4.028184821279818e-118, 100000000, 100000000, 3.8215e-154, 5e-324, 1.0265e-95, 0.5` | 0 | 9.008384997804677e-104 | 8.880874992658735e-50 | the greatest stress nearly balances both others |
| `brittle_ductile_depth` | `2700, 30000000, 14268143.925493836, 0.05, 0` | 0 | 0 | ∞ | no gravity: the yield strength is just above the brittle strength at the surface |
| `brittle_ductile_depth` | `2700, 30000000, 9412565.120357234, 0.45, 0` | 0 | ∞ | 0 | no gravity: the yield strength is just below it |
| `weathered_material` [1] | `50000000000, 0.495, 2700, 150000000, 12000000, 8e-06, 0.5` | 0.49 | 0.49 | 0.495 | weathering does not lower ν; its own passes the cap |
| `time_to_weathering_failure` | `1000, 1000000, 5, 10, 0.001` | NaN | NaN | 1000 | a load of a twentieth: it yields when all is weathered |
| `time_to_weathering_failure` | `254.30747154892387, 1222325933.6128893, 24497.902573173098, 9.81, 2.3889325898870808e-11` | NaN | NaN | 41859699358.33424 | the load is a twentieth or just above it |
| `p_wave_velocity` | `1, 0.5, 1` | 0.6666666666666666 | ∞ | ∞ | ν = 0.5: a rock that cannot be compressed; Rust took its bulk modulus for 0 |
| `vp_vs_ratio` | `0.5` | 1.1547005383792515 | ∞ | ∞ | the same |
| `p_wave_at_temperature` | `1.6e308, 0, 2.5e-309, 10000, 0` | ∞ | ∞ | 1.2649110640673512e+308 | √(E/ρ) leaves the range at the reference, and half of it does not |
| `s_wave_at_temperature` | `1.6e308, 0, 2.5e-309, 10000, 0` | ∞ | ∞ | 8.944271909999154e+307 | E/(2ρ) leaves the range, and its root at the reference, 1.79e308, does not |
| `velocity_depth_profile` [1] | `1.6e308, 0, 2.5e-309, 0, 100, 100, 1, 1` | ∞ | ∞ | 1.2649110640673512e+308 | the same, at the profile's second point |

#### Ore and melts

| Function | Arguments | Rust 1.1.1 | 2.0.0 | Accurate, and khanij 2.0.1 | Why |
|---|---|---|---|---|---|
| `oxides_mg_number_total_iron` | `50, 1, 15, 3, 8, 0.2, 7, 10, 2.5, 1, 0.2, 0.5` | 0.5383666484374415 | 0.5383659339052433 | 0.5383659339052433 | molar masses of the oxides had 4 or 5 digits; now from the CIAAW's weights of 2024 |
| `alumina_saturation_index` | `14, 1.5, 3.5, 5` | 1.007387479475518 | 1.0073918275081388 | 1.0073918275081388 | the same masses |
| `alumina_saturation_index` | `1e-315, 1e-310, 0, 1e-312` | 5.467300399421314e-06 | 5.467349837179173e-06 | 5.467349271625274e-06 | moles went below the normal range |
| `oxides_asi` | `72, 0.3, 14, 1.5, 1, 0.05, 0.5, 1.5, 3.5, 5, 0.1, 0.5` | 1.007387479475518 | 1.0073918275081388 | 1.0073918275081388 | the same masses |
| `alkalinity_index` | `14, 3.5, 5` | 1.2533588201634642 | 1.253362779769641 | 1.253362779769641 | the same masses |
| `tonnage_grade_curve` | `1, 1, 1, 0, 0, 0.01, 0.06, 0.11, 0.11, 0.11, 2, 1` | 0.060000000000000005 | 0.06 | 0.06 | blocks at 0.01, 0.06 and 0.11, two steps: Rust's middle cutoff was an ulp high |
| `tonnage_grade_curve` [1] | `1, 1, 1, 0, 0, 0.01, 0.06, 0.11, 0.11, 0.11, 2, 1` | 1 | 2 | 2 | so its tonnage left the block at 0.06 out |
| `tonnage_grade_curve` [2] | `1, 1, 1, 0, 0, 0.01, 0.06, 0.11, 0.11, 0.11, 2, 1` | 0.11 | 0.08499999999999999 | 0.08499999999999999 | and the mean grade with it |
| `tonnage_grade_curve` | `1, 1, 1, 0, 0, 0.01, 0.03, 0.05, 0.05, 0.05, 2, 1` | 0.03 | 0.030000000000000002 | 0.030000000000000002 | the other way: the double nearest to the middle of 0.01 and 0.05, as doubles, is not 0.03 |
| `tonnage_grade_curve` [1] | `1, 1, 1, 0, 0, 0.01, 0.03, 0.05, 0.05, 0.05, 2, 1` | 2 | 1 | 1 | so the block at 0.03 is under it. Whoever typed 0.03 may prefer Rust's answer; exact arithmetic does not give it |
| `tonnage_grade_curve` [2] | `1e10, 1e10, 0, 0, 0, 1e300, 1e300, 1e300, 1e300, 1e300, 1, 0` | 1e+300 | ∞ | 1e+300 | tonnes times grade left the range |
| `tonnage_grade_curve` | `1, 1, 0, 0, 0, 0, 1.7976931348623157e308, 0, 0, 0, 4, 3` | 1.3482698511467367e+308 | ∞ | 1.3482698511467367e+308 | the cutoff's products left the range |
| `cutoff_grade` | `1e-200, 0, 1e-200` | NaN | NaN (with KHANIJ_OK) | 0 | no cost; price times recovery left the range |
| `cutoff_grade` | `inf, 50, 0.9` | NaN | NaN | 0 | the limit for an endless price |
| `net_present_value` | `1e-300, 0, 1e-20, 10000` | 9.999999836597145e-297 | 9.999999836597145e-297 | 1e-296 | a product went below the normal range |
| `net_present_value` | `2, 1, inf, 10` | NaN | NaN | 0 | the limit for an endless rate |
| `net_present_value` | `inf, 1, 0.1, 10` | NaN | NaN | ∞ | the limit for an endless revenue |
| `mg_number` | `0, 1e307` | 1 | NaN | 1 | products left the range |
| `mg_number` | `inf, 1e307` | 0 | NaN | 0 | the limit for endless iron; a product left the range |
| `mg_number` | `5, inf` | NaN | NaN | 1 | the limit for endless magnesium |
| `fractional_crystallization` | `1e200, 1e-300, 2.05` | 9.999999984816838e-116 | 9.999999984816838e-116 | 1.0000000000001228e-115 | the power went below the normal range |
| `fractional_crystallization` | `inf, 0.5, 1e300` | NaN | NaN | ∞ | the power is above 0 for a finite D, so an endless concentration stays |

#### Soils and basins

| Function | Arguments | Rust 1.1.1 | 2.0.0 | Accurate, and khanij 2.0.1 | Why |
|---|---|---|---|---|---|
| `hydraulic_conductivity` | `1` | 61 | 61.1 | 61.1 | Rawls et al. (1982) has 61.1 mm/h for loamy sand; Rust rounded the table to whole numbers |
| `hydraulic_conductivity` | `2` | 26 | 25.9 | 25.9 | sandy loam |
| `hydraulic_conductivity` | `3` | 13 | 13.2 | 13.2 | loam |
| `hydraulic_conductivity` | `4` | 7 | 6.8 | 6.8 | silt loam, and silt with it |
| `hydraulic_conductivity` | `6` | 4 | 4.3 | 4.3 | sandy clay loam |
| `hydraulic_conductivity` | `7` | 2 | 2.3 | 2.3 | clay loam |
| `sea_level_at` | `100, 1e6, 1e12` | -4.463824362721742e-08 | 0 | 0 | sin(2πt/P) after a million whole periods is 0; the phase is reduced before π enters |
| `sea_level_at` | `100, 1e308, 2.5e307` | 100 | NaN | 100 | 2.0.0 overflowed on the way |
| `available_water_capacity` | `0` | 60 | 60 | 20 | USDA-NRCS NEH 652 (1997), Table 2-1, midpoint; sand |
| `available_water_capacity` | `1` | 80 | 80 | 70 | the same table; loamy sand |
| `available_water_capacity` | `5` | 180 | 180 | 170 | the same table; silt |
| `available_water_capacity` | `6` | 140 | 140 | 150 | the same table; sandy clay loam |
| `available_water_capacity` | `7` | 170 | 170 | 200 | the same table; clay loam |
| `available_water_capacity` | `8` | 190 | 190 | 200 | the same table; silty clay loam |
| `available_water_capacity` | `9` | 130 | 130 | 160 | the same table; sandy clay |
| `transport_capacity` | `2, 0.5, 1, 1e20, 1e20` | NaN | NaN | 31557.6 | the two powers leave the range, their product is 1 |
| `transport_capacity` | `2, 0.5, 1, 1e20, 2e20` | NaN | NaN | 0 | ∞·0 on the way; the product is 2^(−1e20) |
| `transport_capacity` | `2, 0.5, 1, 2e20, 1e20` | NaN | NaN | ∞ | ∞·0 on the way; the product is 2^(1e20) |
| `transport_capacity` | `9, 27, 1, 3e300, -2e300` | NaN | NaN | 31557.6 | ∞·0 on the way; the product is 1 |
| `transport_capacity` | `0.9999999999999999, 0.5, 1, 1e33, -160171325190745900` | NaN | NaN | 363701.9732339987 | 0·∞ on the way; the logarithms decide |
| `transport_capacity` | `10, 0.1, 1e300, 0, 320` | 3.155724867500424e-16 | 3.155724867500424e-16 | 3.1557600000000564e-16 | 0.1^320 is subnormal and has only 11 bits |
| `compute_budget` [3] | `1e308, 1e308, 0, 1.5e308, 1e308, 0` | ∞ | ∞ | 5e+307 | the sum of the sources overflowed on the way |
| `compute_budget` [2] | `1, 1e-20, 0, 10, 1, 0` | 0 | 1e-20 | 1e-20 | what leaves is less than the sum's rounding |
| `sediment_delivery_ratio` | `1` | 0.4724 | 0.4724 | 0.473054863340453 | 0.42 for square miles (Vanoni 1975), 1 mi² = 2.589988110336 km² |
| `sediment_delivery_ratio` | `100` | 0.2656500420199209 | 0.2656500420199209 | 0.2660182987386098 | the same |
| `sediment_supply_ratio` | `10, -0.0` | -∞ | -∞ | ∞ | a supply of −0.0 is 0 |

#### Ages

| Function | Arguments | Rust 1.1.1 | 2.0.0 | Accurate, and khanij 2.0.1 | Why |
|---|---|---|---|---|---|
| `c14_age` | `0.5` | 5729.90973431384 | 5730 | 5700 | half-life 5700 a (NUBASE2020, Kondev et al. 2021) |
| `c14_age` | `0.35` | 8678.367566327832 | 8678.504280314515 | 8633.067085129622 | the same half-life |
| `c14_fraction_remaining` | `10000` | 0.2982867520339359 | 0.2982924364237143 | 0.296399318389657 | the same half-life |
| `isotope_decay_constant` | `4` | 0.00012097 | 0.0001209680943385594 | 0.00012160476851928865 | ln 2/5700 (NUBASE2020) |
| `isotope_decay_constant` | `5` | 6.54e-12 | 6.54e-12 | 6.524e-12 | Sm-147, IUPAC-IUGS (Villa et al. 2020) |
| `isotope_half_life_years` | `4` | 5729.90973431384 | 5730 | 5700 | NUBASE2020 (Kondev et al. 2021) |
| `isotope_half_life_years` | `5` | 105985807425.06808 | 105985807425.06808 | 106245735830.77028 | Sm-147, Villa et al. 2020 |
| `age_from_ratio` | `1e-10, 1e-10` | 1.000000082690371 | 0.99999999995 | 0.99999999995 | ln(1 + D/P) lost the digits of a small ratio; log1p keeps them |
| `age_from_ratio` | `1.55125e-10, 1e-17` | 0 | 6.446414182111201e-08 | 6.446414182111201e-08 | the same: a ratio under 1.1e-16 gave an age of 0 |
| `isotope_age` | `0, 1e-9` | 6.446414712266694 | 6.446414178887994 | 6.446414178887994 | the same, for U–Pb |
| `isotope_age` | `5, 0.02` | 3027924663.0244236 | 3027924663.0244207 | 3035350597.2071905 | Sm-147, Villa et al. 2020 |
| `isotope_age` | `4, 1` | 5729.90973431384 | 5730 | 5700 | NUBASE2020's half-life |
| `isotope_age` | `2, 5e307` | NaN | NaN | 1282263398618.3906 | r times 5.543/0.581 overflowed |
| `half_life` | `-0.0` | -∞ | -∞ | ∞ | 0 whatever its sign: no decay |
| `decay_constant` | `-0.0` | -∞ | -∞ | ∞ | 0 whatever its sign |
| `isochron_age` | `5, 0.1, 0.2, 0.3, 0.4, 0.511, 0.513, 0.515, 0.517` | 3027924663.0244236 | 3027924663.0244236 | 3035350597.2071934 | Sm-147, Villa et al. 2020 |
| `isochron_age` [1] | `3, 1, 2, 3, 1e40, 0.7, 0.8, 0.95, 1e38` | 0 | -262143.3875 | 0.7966666666666666 | mean y less slope times mean x cancelled |
| `isochron_age/3 points` | `3, 1, 3, 8, 4, 0, 3` | NaN | NaN | 0 | the slope is exactly 0; rounded means made it negative |
| `isochron_age/3 points` [1] | `3, 1, 3, 8, 4, 0, 3` | NaN | NaN | 2.3333333333333335 | the same line |
| `isochron_age/same analyses` | `3, 6.3, 0.4, 0.748, 0.792, 0.741` | 9.511223516659217e-9 | 0 | 0 | the slope is exactly 0; Rust's rounded sums leave 1.3e-19 |
| `isochron_age/same analyses` | `3, 5.7, 0.1, 0.702, 0.757, 0.723` | NaN | 5.860633878261977e-25 | 0 | the slope is exactly 0; the sums are exact integers |
| `isochron_age/same analyses` [1] | `3, 5.7, 0.1, 0.702, 0.757, 0.723` | NaN | 0.7273333333333333 | 0.7273333333333333 | the same line |
| `isochron_age/2 points` | `3, 1e160, 2e160, 0.7, 0.8` | NaN | 0 | 7.157171485828806e-151 | squares of x overflowed |
| `isochron_age/2 points` [1] | `3, 1e160, 2e160, 0.7, 0.8` | NaN | 0.75 | 0.5999999999999999 | the same line |
| `isochron_age/2 points` | `3, 1e-170, 2e-170, 0.7, 0.8` | NaN | NaN | 27851193867448.73 | squares of x underflowed |
| `isochron_age/2 points` [1] | `3, 1e-170, 2e-170, 0.7, 0.8` | NaN | NaN | 0.5999999999999999 | the same line |

#### Ice, volcanoes and heat

| Function | Arguments | Rust 1.1.1 | 2.0.0 | Accurate, and khanij 2.0.1 | Why |
|---|---|---|---|---|---|
| `glen_rate_factor` | `-50` | 2.5652520569664258e-27 | 2.5659538012468108e-27 | 2.5659538012468108e-27 | R was 8.314; the SI of 2019 fixes 8.31446261815324 J/(mol·K) |
| `glen_rate_factor` | `0` | 2.397734247425964e-24 | 2.3974775334441345e-24 | 2.3974775334441345e-24 | the same |
| `glen_flow_law` | `1e5, -20, 3` | 1.184635436084798e-10 | 1.1847068439777067e-10 | 1.1847068439777067e-10 | the same |
| `glen_flow_law` | `-1e5, -10, 4` | 3.5000000000000004e-05 | 3.5000000000000004e-05 | -3.5000000000000004e-05 | the strain takes the stress's sign: A·abs(τ)ⁿ⁻¹·τ |
| `glen_flow_law` | `-1e5, -10, 1.8` | NaN | NaN | -3.5000000000000017e-16 | the same for a fractional exponent |
| `glen_flow_law` | `1e6, -263, 3` | 4.6442170709077175e-304 | 4.841843329244216e-304 | 4.8252800067458165e-304 | the rate factor was below the normal doubles and lost its digits |
| `glen_flow_law` | `∞, -273.15, 3` | NaN | NaN | ∞ | the factor, e^(−3·10¹⁷), was rounded to 0: 0·∞ |
| `ice_surface_velocity` | `0.05, 500, -10` | 31.369251917533155 | 31.337126195199172 | 31.337126195199172 | g was 9.81; standard gravity is 9.80665 m/s², and it enters cubed |
| `ice_surface_velocity` | `0.05, ∞, -273.15` | NaN | NaN | ∞ | the rate factor, e^(−3·10¹⁷), was rounded to 0: 0·∞ |
| `isostatic_relaxation_time` | `1e21, 1e6` | 12300.505221371093 | 12304.707134612781 | 12304.707134612781 | g was 9.81 |
| `isostatic_rebound_time` | `1e21` | 4100.168407123698 | 4101.5690448709265 | 4101.5690448709265 | g was 9.81 |
| `intrusion_cooling` | `1473.15, 573.15, 100, 1e-6, 1e10` | 1041.6000146742724 | 1041.5998900317418 | 1041.5998900317418 | erf was an approximation good to 1e-7; now correctly rounded |
| `intrusion_cooling` | `1400, 300, 1e-250, 1e-200, 1e-200` | 1400 | 1400 | 300 | κ·t was below the range |
| `intrusion_cooling` | `1400, 300, ∞, 1e308, 1e308` | NaN | NaN | 1400 | κ·t overflowed; a sheet without end stays as hot |
| `intrusion_cooling_time` | `1473.15, 573.15, 800, 50, 1e-6` | 12104596791.512493 | 12104610470.131954 | 12104610470.131954 | the same erf, inverted: 13 700 of 1.2e10 seconds |
| `intrusion_cooling_time` | `1400, 300, 800, 1e160, 1e10` | None | NaN | ∞ | a time above the range is ∞, not a refusal |
| `intrusion_cooling_time` | `1400, 300, 800, ∞, 1e-6` | None | NaN | ∞ | the limit |
| `contact_aureole_temperature` | `100, 50, 1473.15, 573.15` | 718.3534400143724 | 718.3535559756458 | 718.3535559756458 | the same erf |
| `contact_aureole_temperature` | `-1000, 50, 1473.15, 573.15` | 1473.15 | 1473.15 | 596.0735442800719 | 900 m past the far contact, not inside the sheet |
| `contact_aureole_temperature` | `-∞, 50, 1473.15, 573.15` | 1473.15 | 1473.15 | 573.15 | the limit on that side: the country's temperature |
| `contact_aureole_temperature` | `-100, 50, 1473.15, 573.15` | 1473.15 | 1473.15 | 1023.1500000000001 | the far contact itself |
| `contact_aureole_temperature` | `5e-324, 50, 1473.15, 573.15` | 573.15 | NaN | 1023.1500000000001 | the quotient of the distances was below the range |
| `contact_aureole_temperature` | `100, 50, 300, 600` | 551.5988533285425 | 551.5988146747846 | 600 | a sheet colder than the country warms no point: the most there is the country's temperature |
| `contact_aureole_temperature` | `1e20, 1, 1e24, 300` | 300 | 5139.414490382867 | 5139.4144903828665 | e^(−1/2)·√(2/π) to the nearest double; Rust lost the difference of two erfs |
| `pyroclastic_flow_runout` | `1000, 89` | 17.45506492821767 | 17.45506492821759 | 17.45506492821759 | tan of an angle in degrees; now reduced in degrees |
| `pyroclastic_flow_runout` | `10, 0.2` | 1145.886501293096 | 1145.886501293096 | 2864.7773401163176 | the angle was held to 0.5° … 89°; H/tan α needs no hold |
| `pyroclastic_flow_runout` | `10, 89.5` | 0.1745506492821767 | 0.17455064928217587 | 0.08726867790758788 | the same |
| `pyroclastic_flow_runout` | `10, 0` | 1145.886501293096 | 1145.886501293096 | ∞ | the limit: no friction, no end |
| `pyroclastic_flow_runout` | `10, 90` | 0.1745506492821767 | 0.17455064928217587 | 0 | the limit: straight down |
| `basal_sliding_velocity` | `1e5, 0` | 0 | ∞ | ∞ | its documentation asks for N > 0; the law 1/N has no limit there |
| `basal_sliding_velocity` | `1e200, 1e300` | ∞ | NaN | 9.999999999999998e+284 | the cube was formed first and overflowed |
| `equilibrium_line_altitude` | `1.7e308, 1.7e308` | ∞ | ∞ | 1.7e+308 | the sum overflowed |
| `isostatic_depression` | `1e306` | 2.778787878787879e+305 | ∞ | 2.778787878787879e+305 | the product was formed first and overflowed |
| `lava_flow_velocity` | `5, 0, 1, 2700` | 0 | 0 | ∞ | the limit of 1/μ, not a lava at rest |
| `heat_flux` | `1e200, 1e200, 300, 300, 1` | NaN | NaN, with KHANIJ_OK | 0 | the product was formed first: ∞·0 |
| `heat_flux` | `1e200, 1e200, 1000, 300, 1e300` | ∞ | ∞ | 6.999999999999999e+102 | the product overflowed |
| `heat_flux` | `∞, 1, 400, 300, 1000` | None | NaN | ∞ | the law's limit |
| `rock_thermal_diffusivity` | `2.5, 1e200, 1e200` | None | 0 | 0 | ρ·c overflowed; the answer is below the range of a double |
| `rock_thermal_diffusivity` | `2.5, 2700, ∞` | None | NaN | 0 | the limit |
| `heat_stored` | `1e200, 1e200, 1e-300` | ∞ | ∞ | 1e+100 | the product overflowed |
| `lithostatic_pressure` | `1e200, 1e200, 1e-300` | ∞ | ∞ | 1e+100 | the product overflowed |
| `volatile_pressure` | `8.98846567431158e307, 0, 1` | NaN | NaN, with KHANIJ_OK | 0 | n·R overflowed before the 0 |
| `volatile_pressure` | `1, 1000, ∞` | None | NaN | 0 | the limit: no pressure in endless room |

#### Weathering, water and plates

| Function | Arguments | Rust 1.1.1 | 2.0.0 | Accurate, and khanij 2.0.1 | Why |
|---|---|---|---|---|---|
| `hjulstrom_deposition_velocity` | `0.0005` | 0.07104963526271746 | 0.07103366882463234 | 0.07103366882463234 | g was 9.81 |
| `hjulstrom_deposition_velocity` | `1e+103` | 0 | 0 | 1.4688304871563637e+52 | d³ left the range; and g was 9.81 |
| `hjulstrom_deposition_velocity` | `∞` | NaN | NaN | ∞ | it grows with √d without an end |
| `plate_velocity` | `0.5, 30` | 27.798731661139676 | 27.798769933592187 | 27.798769933592187 | Earth's mean radius was 6371.0 km; GRS 80 has 6371.0087714 |
| `plate_velocity` | `1e+307, 1` | 1.9406190535647645e+307 | ∞ | 1.9406217253503504e+307 | ω·R left the range; and Earth's radius was 6371.0 km |
| `plate_max_velocity` | `1` | 111.19492664455872 | 111.19507973436875 | 111.19507973436875 | the same radius |
| `arrhenius_weathering_rate` | `1e10, 200000, 288.15` | 5.5658977933928845e-27 | 5.565897801956388e-27 | 5.565897801956388e-27 | R was 8.314462618 |
| `arrhenius_weathering_rate` | `10000000000, 50000, ∞` | none | NaN | 10000000000 | the model's limit: e^0 is 1 |
| `arrhenius_weathering_rate` | `10000000000, ∞, 288.15` | none | NaN | 0 | the model's limit for an endless energy |
| `mineral_weathering_rate/Olivine` | `288.15` | 7.580321418025672e-12 | 7.580321418180164e-12 | 7.580321418180176e-12 | R in full (CODATA 2018), and k at 25 °C the nearest double |
| `mineral_weathering_rate/Feldspar` | `288.15` | 2.2854075917927534e-13 | 2.285407591815158e-13 | 2.285407591815159e-13 | R in full (CODATA 2018), and k at 25 °C the nearest double |
| `mineral_weathering_rate/Feldspar` | `∞` | 1.7673068979910763e-06 | NaN | 1.767306897491771e-06 | the model's limit, which khanij 2.0.0 refused; and R in full |
| `well_function` | `0.01` | 4.037929576538118 | 4.037929576538114 | 4.037929576538114 | a quadrature with its tail cut at u + 40; now E₁'s series and continued fraction |
| `well_function` | `300` | 1.7103842768041073e-133 | 1.71038427680451e-133 | 1.71038427680451e-133 | the same |
| `theis_drawdown` | `0.01, 0.001, 0.0001, 1000, 1000` | 4.25651918082732e-13 | 4.2565191808271254e-13 | 4.2565191808271254e-13 | the same W(u) |
| `theis_drawdown` | `0.01, ∞, 0.0001, 10, 86400` | NaN | NaN | 0 | ln(T)/T goes to 0 |
| `theis_drawdown` | `∞, 1e-07, 0.4, 10000000000, 1` | NaN | NaN | ∞ | W(1e26) is above 0, though its double is 0 |
| `theis_drawdown` | `8.127927192957171e-05, 1.358617113001121e+308, 1.2370711593519854e+308, 20.8940910791211, 154.98199651948` | NaN | NaN | 1.9930884697e-314 | 4Tt left the range |
| `theis_drawdown` | `2.2437870802591133e+83, 6.932809692865453e-100, 1.4578985023203112e-115, 6.227619451326177e-105, 3.4850282522556156e-134` | 5.399006143486971e+183 | 5.399006143587794e+183 | 5.395531760414534e+183 | r² is below the normal range and loses digits |
| `theis_drawdown` | `1e+300, 0.25, 1, 28, 1` | 0 | 1.321622310391456e-44 | 1.321622310391456e-44 | W(784) is below the range of doubles, the drawdown is not |
| `slab_depth` | `90, 100` | 1.633123935319537e+18 | ∞ | ∞ | a vertical slab has no depth at a distance |
| `slab_depth` | `1.011285323796e-312, 2.6314784773463814e+307` | 4.644627557223524e-07 | 4.644627557223524e-07 | 4.644627556587843e-07 | the tangent is subnormal and loses digits |
| `ocean_floor_age` | `100, 0` | 0 | ∞ | ∞ | a ridge that does not spread |
| `erosion_rate` | `1e+300, 1e-320, 0.5` | 1.0575365369128724e-22 | 1.0575365369128724e-22 | 1.067370540778251e-22 | the sine is subnormal, the answer is not |
| `weathering_intensity` | `293.15, 1e-160` | 0 | 0 | 3.734449063458257e-163 | the product of the two rates underflowed before the root |
| `arrhenius_weathering_rate/cold` | `1000000000000000, 200000, 33` | 2.707729736426827e-302 | 2.707729736426827e-302 | 2.7077298329411015e-302 | the exponential is subnormal, the answer is not |
| `arrhenius_weathering_rate/cold` | `1000000000000000, 200000, 32` | 0 | 0 | 3.46636464488e-312 | the same: the exponential underflowed to 0 |
| `dissolution_rate` | `10000000000, 50000, ∞` | none | NaN | 10000000000 | the model's limit: e^0 is 1 |
| `dissolution_half_life` | `∞` | none | NaN | 0 | the model's limit, as khanij_half_life gives it |
| `remaining_mineral_fraction` | `∞, 1, 1e+30` | NaN | NaN | ∞ | e^(-kt) is above 0, though its double is 0 |
| `remaining_mineral_fraction/spent` | `10000000000, 0.735, 1000` | 6.2168280216204e-310 | 6.2168280216204e-310 | 6.21664118256885e-310 | the exponential is subnormal and loses digits |
| `mineral_weathering_rate/Calcite` | `288.15` | 1.1146082851640595e-06 | 1.114608285170817e-06 | 1.114608285170816e-06 | R in full (CODATA 2018), and k at 25 °C the nearest double |
| `mineral_weathering_rate/Pyrite` | `288.15` | 1.2707306022937775e-05 | 1.270730602312431e-05 | 1.2707306023124305e-05 | R in full (CODATA 2018), and k at 25 °C the nearest double |
| `mineral_weathering_rate/Gypsum` | `298.15` | 0.0016218100973589297 | 0.0016218100973589297 | 0.00162181009735893 | k at 25 °C is the nearest double to 10^-2.79 |
| `fluid_brine` | `0.1` | 1070 | 1070 | 1068.2 | IAPWS SR6-08(2011): water at 20 °C and 0.1 MPa, not at 4 °C |
| `fluid_brine` [1] | `0.1` | 0.00115 | 0.00115 | 0.00115184 | IAPWS SR6-08(2011): water at 20 °C and 0.1 MPa |
| `fluid_brine` [2] | `0.1` | 0.073 | 0.073 | 0.07274 | IAPWS R1-76(2014): fresh water at 20 °C |
| `fluid_brine` [3] | `0.1` | 1500 | 1500 | 1482 | fresh water at 20 °C, IAPWS SR6-08(2011), without a dependence on salt |
| `fluid_sediment_laden` | `0.3` | 1495 | 1495 | 1493.74 | IAPWS SR6-08(2011): water at 20 °C and 0.1 MPa, not at 4 °C |
| `fluid_sediment_laden` [1] | `0.3` | 0.0027511970117959153 | 0.0027511970117959153 | 0.002755598927014789 | IAPWS SR6-08(2011): water at 20 °C and 0.1 MPa |
| `fluid_sediment_laden` [2] | `0.3` | 0.073 | 0.073 | 0.07274 | IAPWS R1-76(2014): fresh water at 20 °C |
| `fluid_sediment_laden` [3] | `0.3` | 1500 | 1500 | 1482 | fresh water at 20 °C, IAPWS SR6-08(2011), without a dependence on grains |
| `stokes_settling_velocity` | `2650, 1000, 1e-160, 1e-40, 9.81` | 8.992399888140277e-278 | 8.992399888140277e-278 | 8.9925e-278 | d² left the range |
| `grain_reynolds_number` | `1000, 1e-200, 1e-200, 1e-100` | 0 | 0 | 9.999999999999999e-298 | ρv·d left the range |
| `grain_reynolds_number` | `1000, ∞, 0.001, 0.001` | none | NaN | ∞ | the model's limit |
| `grain_reynolds_number` | `1000, 1, 0.001, ∞` | none | NaN | 0 | the model's limit |
| `buoyancy_force` | `1e+308, 9.81, 1e-10` | ∞ | ∞ | 9.810000000000001e+298 | ρg left the range |
| `sediment_drag_force` | `1000, 1e-170, 0.4, 1e+50` | 0 | 0 | 2e-288 | v² left the range |
| `terminal_velocity` | `1e-139, 9.81, 1e+125, 1, 1e+144` | 0 | 0 | 4.4294469180700205e-204 | the divisor left the range under the root |
| `terminal_velocity` | `∞, 9.81, 1000, 0.47, 0.001` | none | NaN | ∞ | the model's limit |
| `terminal_velocity` | `0.01, 9.81, 1000, 0.47, ∞` | none | NaN | 0 | the model's limit |
| `darcy_flow` | `1e+200, 1e+200, 1e-200` | ∞ | ∞ | 1e+200 | K·i left the range |
| `cooper_jacob_drawdown` | `0.01, 0.001, 0.0001, 10, 31557600` | 12.55387940780523 | 12.55387940780523 | 12.552406015005678 | 4e^(-γ) = 2.24583793 for 2.25 (DLMF 6.6.2) |
| `cooper_jacob_drawdown` | `1, 0.001, 0.0001, 1e-160, 100000` | ∞ | ∞ | 59798.63574560011 | r² underflowed; and 4e^(-γ) for 2.25 |
| `cooper_jacob_drawdown` | `0.01, ∞, 0.0001, 10, 86400` | NaN | NaN | 0 | ln(T)/T goes to 0 |
| `radius_of_influence` | `0.001, 0.0001, 86400` | 1394.27400463467 | 1394.27400463467 | 1392.9838388176495 | 2e^(-γ/2) = 1.498612 for 1.5 (DLMF 6.6.2) |
| `radius_of_influence` | `1e-100, 1e+100, 1e-140` | 0 | 0 | 1.4986120025768981e-170 | T·t left the range; and 2e^(-γ/2) for 1.5 |
| `shields_parameter` | `1e+300, 1e+308, 1000, 1e-300, 9.81` | 0 | 0 | 1.019367991845056e+291 | the divisor overflowed |
| `critical_shields_parameter` | `1e-110, 2650, 1000, 1e-160, 9.81` | 0.055 | 0.055 | 0.29957919801881205 | ν² underflowed |

### B. Where the accurate answer is that there is none

A NaN here is a NaN from a plain function, and a `KHANIJ_ERR_*` code with a NaN from one that returns a code.

#### Minerals, crystals and maps

| Function | Arguments | Rust 1.1.1 | 2.0.0 | Accurate, and khanij 2.0.1 | Why |
|---|---|---|---|---|---|
| `porosity_to_permeability` | `1.1, 1e-6` | 5.390549999999989e-11 | NaN | NaN | the same: no such porosity |
| `porosity_to_permeability` | `0.2, -0.0005` | 1.7361111111111117e-11 | 1.7361111111111114e-11 | NaN | no grain has a negative diameter |
| `porosity_to_permeability` | `-0.1, 0.001` | 0 | NaN | NaN | no porosity is negative |
| `porosity_to_permeability` | `1, 0` | 0 | NaN | NaN | 0/0: no pores without grains |
| `grade_to_yield` | `5, 1.1` | 50 | NaN | NaN | a recovery over 100 % was held at 100 % without a word in the documentation |
| `grade_to_yield` | `150, 1` | 1500 | 1500 | NaN | more metal than ore |
| `grade_to_yield` | `-1, 1` | -10 | -10 | NaN | no grade is negative |
| `grade_to_yield` | `5, -0.1` | 0 | NaN | NaN | no recovery is negative |
| `elastic_to_p_wave_velocity` | `5e10, 0` | 0 | NaN | NaN | no rock is without density |
| `elastic_to_p_wave_velocity` | `-1, 2700` | 0 | NaN | NaN | no modulus is negative |
| `unit_cell_volume` | `5, 5, 5, 270, 90, 90` | 125 | 125 | NaN | no cell has an angle of 270 degrees |
| `unit_cell_volume` | `5, 5, 5, -60, 90, 90` | 108.25317547305482 | 108.25317547305482 | NaN | no cell has a negative angle |
| `unit_cell_volume` | `5, 5, 5, 60, 60, 120` | 0 | 1.6686226040637798e-14 | NaN | flat: gamma = alpha + beta, so the axes lie in a plane |
| `unit_cell_volume` | `-5, -5, 5, 90, 90, 90` | 125 | 125 | NaN | two negative sides made up for each other |
| `unit_cell_volume` | `0, 5, 5, 90, 90, 90` | 0 | 0 | NaN | a cell without a side is none |
| `d_spacing` | `5, 5, 5, 270, 90, 90, 1, 0, 0` | 5 | 5 | NaN | no cell has an angle of 270 degrees |
| `d_spacing` | `5, 5, 5, 60, 60, 120, 1, 0, 0` | 0 | 7.707037677056942e-16 | NaN | flat cell: rounding decided |
| `d_spacing` | `-5, 5, 5, 90, 90, 90, 1, 0, 0` | 5 | 5 | NaN | a negative side |
| `d_spacing` | `-5, 5, 5, 90, 90, 90, 0, 0, 0` | ∞ | ∞ | NaN | no cell has no planes either; infinity stays for real cells |
| `crystal_view` [5] | `5, 5, 5, 60, 60, 120` | 0 | 7.707037677056941e-16 | NaN | flat cell: refused with KHANIJ_ERR_DOMAIN |
| `crystal_view` [2] | `5, 5, 5, 270, 90, 90` | 5 | 5 | NaN | no cell has an angle of 270 degrees |
| `bragg_wavelength` | `-3, 30` | -2.9999999999999996 | -3 | NaN | a negative spacing |
| `bragg_wavelength` | `3, 120` | 5.196152422706632 | 5.196152422706632 | NaN | no Bragg angle is over 90 degrees |
| `bragg_wavelength` | `3, -30` | -2.9999999999999996 | -3 | NaN | no Bragg angle is below 0 |
| `depth_to_temperature` | `15, -100, 25` | 12.5 | 12.5 | NaN | a depth is not negative |
| `depth_to_temperature` | `-300, 1000, 25` | -275 | -275 | NaN | the surface is below absolute zero, -273.15 degrees C |
| `depth_to_temperature` | `15, 100000, -5` | -485 | -485 | NaN | the answer is below absolute zero, -273.15 degrees C |
| `conductivity_to_heat_flow` | `-3, 0.025` | -0.07500000000000001 | -0.07500000000000001 | NaN | no conductivity is negative |
| `element_to_oxide` | `-1, 10` | -2.1393 | -2.1393270429054656 | NaN | no percentage is negative |
| `element_to_oxide` [1] | `10, 150` | 283.425 | 283.4162250733635 | NaN | no percentage is over 100 |
| `strike_dip_marker` [3] | `1, 2, 30, 120` | 120 | 120 | NaN | no dip is over 90 degrees: KHANIJ_ERR_DOMAIN |
| `column_view` | `10, -4, 1, 3, 2, 1, 2, 1, 0` | 7 | 7 | NaN | no layer has a negative thickness: KHANIJ_ERR_DOMAIN |
| `column_view` | `10, 4, 1, 3, -2, 1, 2, 1, 0` | 15 | 15 | NaN | no age is negative: KHANIJ_ERR_DOMAIN |
| `mohs_to_vickers` | `0` | 0 | 0 | NaN | no Mohs hardness is below 1 |
| `mohs_to_vickers` | `0.5` | 27 | 27 | NaN | no Mohs hardness is below 1 |
| `mohs_to_vickers` | `11` | 10000 | 10000 | NaN | nor above 10 |
| `mohs_to_knoop` | `1.5` | 42.612410164176346 | 42.612410164176346 | NaN | no Knoop hardness of talc at hand |
| `mohs_to_knoop` | `11` | refused by MohsHardness::new | 10500 | NaN | no Mohs hardness is above 10 |
| `formula_molecular_weight` | `1, -4, 8, 1, 1, 0, 1, 0` | cannot be asked: its counts are u32 | 15.999 | NaN | a negative count |

#### Rocks

| Function | Arguments | Rust 1.1.1 | 2.0.0 | Accurate, and khanij 2.0.1 | Why |
|---|---|---|---|---|---|
| `porosity_from_density` | `2.65, 0` | 0 | NaN | NaN | grains without density |
| `porosity_from_density` | `1.63, 1.08` | 0 | NaN | NaN | a rock denser than its grains |
| `infinite_slope_safety_factor` | `10000, 0.5, 26500, 5, 2` | ∞ | NaN | NaN | a slope past the vertical |
| `infinite_slope_safety_factor` | `10000, 2, 20000, 5, 0.3` | -6.709433421878203 | -6.7094334218782015 | NaN | a friction angle past π/2 |
| `infinite_slope_safety_factor` | `-10000, 0.5, 20000, 5, 0.3` | 1.4118409945898216 | 1.4118409945898214 | NaN | a negative cohesion |
| `infinite_slope_safety_factor` | `0, 0, 20000, 5, 0` | ∞ | ∞ | NaN | level ground, neither cohesion nor friction: 0/0 |
| `infinite_slope_safety_factor` | `10000, 0.5, -26500, 5, 0.5` | ∞ | NaN | NaN | a negative weight |
| `infinite_slope_safety_factor` | `10000, 0.5, 26500, -5, 0.5` | ∞ | NaN | NaN | a negative depth |
| `infinite_slope_safety_factor` | `10000, 0.5, 26500, 5, -0.1` | ∞ | NaN | NaN | a negative slope |
| `bulk_density_from_minerals` | `2.65, 0.3, 2.56, 0.6, 2.8, -0.02, 0.05, 1` | 2.4772499999999993 | 2.4772499999999993 | NaN | third share 0.08 (0.1 left, less 0.02): shares sum to 0.98 |
| `bulk_density` | `2.65, 1.1, 1` | 0.8349999999999999 | 0.8349999999999999 | NaN | a porosity above 1 |
| `bulk_density` | `2.65, -0.1, 1` | 2.815 | 2.815 | NaN | a porosity below 0 |
| `bulk_density` | `-2.65, 0.1, 1` | -2.2849999999999997 | -2.2849999999999997 | NaN | a negative density |
| `p_wave_velocity` | `-50000000000, 0.25, -2700` | 4714.045207910317 | 4714.045207910317 | NaN | two impossible signs cancelled |
| `s_wave_velocity` | `50000000000, 0.7, 2700` | 2333.8001400466833 | 2333.8001400466833 | NaN | ν above 0.5: no stable solid |
| `s_wave_velocity` | `50000000000, -1, 2700` | 0 | NaN | NaN | ν = −1: no stable solid |
| `s_wave_velocity` | `-50000000000, 0.25, -2700` | 2721.655269759087 | 2721.655269759087 | NaN | two impossible signs cancelled |
| `vp_vs_ratio` | `1.5` | 0.7071067811865476 | NaN | NaN | ν above 0.5: no stable solid |
| `vp_vs_ratio` | `-1` | ∞ | NaN | NaN | ν = −1: no stable solid |
| `p_wave_at_temperature` | `50000000000, 0.25, 2700, -300, 20` | 4812.097348234851 | 4812.097348234851 | NaN | a temperature below absolute zero |
| `p_wave_at_temperature` | `50000000000, 0.25, 2700, 20, -300` | 4615.993067585782 | 4615.993067585782 | NaN | a reference below absolute zero |
| `s_wave_at_temperature` | `50000000000, 0.25, 2700, -300, 20` | 2791.3296446649197 | 2791.3296446649197 | NaN | a temperature below absolute zero |
| `s_wave_at_temperature` | `50000000000, 0.7, 2700, 100, 20` | 2318.8638191503846 | 2318.8638191503846 | NaN | ν above 0.5: no stable solid |
| `velocity_depth_profile` [1] | `50000000000, 0.25, 2700, -300, 25, 10, 10, 1` | 4706.384884447462 | 4706.384884447462 | NaN | a surface below absolute zero |
| `velocity_depth_profile` [1] | `50000000000, 0.25, 2700, 15, -30, 100, 10, 10` | 5633.284023452829 | 5633.284023452829 | NaN | a bottom below absolute zero |
| `velocity_depth_profile` | `50000000000, 0.25, 2700, 15, 25, -10, 10, 1` | -1 | -1 | NaN | a depth above the ground |
| `velocity_depth_profile` [2] | `50000000000, 0.7, 2700, 15, 25, 10, 10, 1` | 2329.13253976659 | 2329.13253976659 | NaN | ν above 0.5: no stable solid |
| `poisson_from_velocities` | `5100, 5000` | -11.876237623762378 | -11.876237623762377 | NaN | 1 < (Vp/Vs)² < 4/3 puts ν below −1: no stable solid |
| `poisson_from_velocities` | `5770, 5000` | -1.007313485029363 | -1.0073134850293626 | NaN | the same |
| `poisson_from_velocities` | `-5000, 3000` | 0.21875000000000006 | NaN | NaN | a negative velocity |
| `principal_stresses` | `inf, 0, 0, 0, 0, 0` | NaN | NaN, with KHANIJ_OK | NaN | a stress that is not finite is refused with KHANIJ_ERR_DOMAIN |
| `mohr_coulomb_strength` | `1000000, 30, 10000000` | -63053311.96646275 | -63053311.96646275 | NaN | 30 radians: the angle is outside 0 to π/2 |
| `mohr_coulomb_strength` | `1000000, -0.5, 10000000` | -4463024.898437905 | -4463024.898437905 | NaN | a negative friction angle |
| `mohr_coulomb_strength` | `-1000000, 0.5, 10000000` | 4463024.898437905 | 4463024.898437905 | NaN | a negative cohesion |
| `mohr_coulomb_safety_factor` | `-100000000, -20000000, -20000000, 0, 0, 0, 20000000, 30` | 0 | 0 | NaN | 30 radians: the angle is outside 0 to π/2 |
| `mohr_coulomb_safety_factor` | `-100000000, -20000000, -20000000, 0, 0, 0, -20000000, 0.5` | 0.2803470269611179 | 0.28034702696111813 | NaN | a negative cohesion |
| `mohr_coulomb_safety_factor` | `0, 0, 0, 0, 0, 0, 0, 0.5` | ∞ | ∞ | NaN | neither stress nor strength: 0/0 |
| `mohr_coulomb_to_drucker_prager` | `30, 1000000` | -0.28607612873061516 | -0.28607612873061516 | NaN | 30 radians: the angle is outside 0 to π/2 |
| `mohr_coulomb_to_drucker_prager` [1] | `0.5, -1000000` | -1206088.2218007217 | -1206088.2218007217 | NaN | a negative cohesion |
| `brittle_ductile_depth` | `2700, 200000000, 1000000, -0.3, 9.81` | ∞ | ∞ | NaN | a negative friction angle |
| `brittle_ductile_depth` | `2700, 200000000, 1000000, 0.5, -9.81` | ∞ | ∞ | NaN | a negative gravity |
| `brittle_ductile_depth` | `-2700, 200000000, 1000000, 0.5, 9.81` | ∞ | ∞ | NaN | a negative density |
| `brittle_ductile_depth` | `2700, -200000000, 1000000, 0.5, 9.81` | 0 | 0 | NaN | a negative yield strength |
| `brittle_ductile_depth` | `2700, 200000000, -1000000, 0.5, 9.81` | 4168.590327899017 | 4168.590327899017 | NaN | a negative cohesion |
| `weathered_material` | `50000000000, 0.25, 2700, 150000000, 12000000, 8e-06, 1.5` | 4999999999.999999 | 5000000000 | NaN | a fraction above 1 |
| `weathered_material` | `50000000000, 0.25, 2700, 150000000, 12000000, 8e-06, -0.5` | 50000000000 | 50000000000 | NaN | a fraction below 0 |
| `weathered_material` [1] | `50000000000, 0.7, 2700, 150000000, 12000000, 8e-06, 0.5` | 0.49 | 0.49 | NaN | ν above 0.5: no stable solid |
| `weathered_material` [1] | `50000000000, -0.9, 2700, 150000000, 12000000, 8e-06, 1` | -1.1700000000000002 | -1.1700000000000002 | NaN | the grown ν is below −1: no stable solid |
| `time_to_weathering_failure` | `-2700, 100000000, 1000, -9.81, 0.001` | 773.821052631579 | 773.8210526315789 | NaN | a negative density and gravity cancelled |
| `time_to_weathering_failure` | `2700, -100000000, 1000, 9.81, 0.001` | 0 | 0 | NaN | a negative yield strength |
| `time_to_weathering_failure` | `2700, -100000000, nan, 9.81, 0.001` | 0 | 0 | NaN | a NaN refuses whatever the strength |
| `time_to_weathering_failure` | `2700, 0, 0, 9.81, 0.001` | 0 | 0 | NaN | neither load nor strength: 0/0 |

#### Ore and melts

| Function | Arguments | Rust 1.1.1 | 2.0.0 | Accurate, and khanij 2.0.1 | Why |
|---|---|---|---|---|---|
| `cutoff_grade` | `10, 7, 0.7` | 1 | 1 | NaN | the double 0.7 is under 0.7, so the exact cutoff is above 1 |
| `cutoff_grade` | `10, 3, 0.3` | 1 | 1 | NaN | the same with the double 0.3 |
| `net_present_value` | `2, -1, 0.1, 10` | 18.963616764856727 | 18.963616764856727 | NaN | a negative cost |
| `net_present_value` | `-2, 1, 0.1, 10` | -18.963616764856727 | -18.963616764856727 | NaN | a negative revenue |
| `tonnage_grade_curve` [2] | `0, 10, 0, 0, 0, 0.1, 0.05, 0.05, 0.05, 0.05, 2, 1` | 0 | 0 | NaN | no tonnes above the cutoff have no mean grade |
| `tonnage_grade_curve` [2] | `0, 0, 0, 0, 0, 0.02, 0.02, 0.02, 0.02, 0.02, 5, 0` | 0.02 | 0 | NaN | the same with one grade |
| `tonnage_grade_curve` [1] | `-5, 10, 0, 0, 0, 0.2, 0.1, 0.1, 0.1, 0.1, 1, 1` | -5 | -5 | NaN | a negative tonnage refuses the curve |
| `tonnage_grade_curve` | `1, 1, 0, 0, 0, -0.5, 0.5, 0.5, 0.5, 0.5, 2, 0` | -0.5 | -0.5 | NaN | a negative grade refuses the curve |
| `mg_number` | `0, 0` | 0 | 0 | NaN | 0/0; documented as 0 by 1.1.1 |
| `mg_number` | `-5, 8` | 1.5399322673297038 | 1.5399322673297038 | NaN | a negative oxide |
| `mg_number` | `5, -1` | -0.5540269594990591 | -0.5540269594990591 | NaN | a negative oxide |
| `oxides_mg_number` | `72, 0, 14, 3, 0, 0, 0, 2, 4, 5, 0, 0` | 0 | 0 | NaN | neither FeO nor MgO |
| `oxides_mg_number` | `-1, 1, 15, 3, 8, 0, 7, 10, 3, 1, 0, 0` | 0.6093343349407516 | 0.6093343349407517 | NaN | an analysis with a negative oxide |
| `oxides_mg_number` | `500, 1, 15, 3, 8, 0, 7, 10, 3, 1, 0, 0` | 0.6093343349407516 | 0.6093343349407517 | NaN | an oxide above 102 %: 50.0 typed as 500 |
| `oxides_mg_number_total_iron` | `50, 1, 15, -2, 8, 0, 7, 10, 3, 1, 0, 0` | 0.6680420297505676 | 0.6680427632214477 | NaN | negative Fe2O3 that the sum of the iron hid |
| `oxides_mg_number_total_iron` | `500, 1, 15, 3, 8, 0, 7, 10, 3, 1, 0, 0` | 0.5383666484374415 | 0.5383659339052433 | NaN | an oxide above 102 % |
| `alumina_saturation_index` | `14, -1, 0, 0` | ∞ | ∞ | NaN | a negative oxide |
| `alumina_saturation_index` | `0, 0, 0, 0` | ∞ | ∞ | NaN | 0/0 |
| `alumina_saturation_index` | `NaN, 0, 0, 0` | ∞ | ∞ | NaN | a NaN |
| `alkalinity_index` | `14, -1, 0` | ∞ | ∞ | NaN | a negative oxide |
| `alkalinity_index` | `0, 0, 0` | ∞ | ∞ | NaN | 0/0 |
| `oxides_asi` | `50, 1, 15, 3, 8, 0, -7, 10, 3, 1, 0, 0` | 0.6198341054271876 | 0.6198386588728513 | NaN | an analysis with a negative oxide |
| `oxides_asi` | `500, 1, 15, 3, 8, 0, 7, 10, 3, 1, 0, 0` | 0.6198341054271876 | 0.6198386588728513 | NaN | an oxide above 102 % |
| `oxides_total` | `120, 0, 0, 0, 0, 0, -20, 0, 0, 0, 0, 0` | 100 | 100 | NaN | an analysis with a negative oxide |
| `oxides_total` | `500, 1, 15, 3, 8, 0, 7, 10, 3, 1, 0, 0` | 548 | 548 | NaN | an oxide above 102 % |
| `oxides_total_alkali` | `50, 1, 15, 3, 8, 0, 7, 10, -3, 5, 0, 0` | 2 | 2 | NaN | an analysis with a negative oxide |
| `oxides_total_alkali` | `500, 1, 15, 3, 8, 0, 7, 10, 3, 1, 0, 0` | 4 | 4 | NaN | an oxide above 102 % |
| `fractional_crystallization` | `100, 0.5, -1` | 400 | 400 | NaN | a negative partition coefficient |
| `fractional_crystallization` | `-100, 0.5, 0.1` | -186.60659830736148 | -186.60659830736148 | NaN | a negative concentration |
| `fractional_crystallization` | `100, 1, NaN` | 100 | 100 | NaN | a NaN that F = 1 hid |
| `ore_deposit_init` | `0.1, 100, 100, 6` | cannot be asked | 0.1 | NaN | no such deposit type; Rust's enum cannot hold one |
| `ore_contained_metal` | `-0.5, 1, 10` | -5 | -5 | NaN | a deposit filled by hand that the init refuses |
| `ore_gross_revenue` | `0.5, 1, 10, -1` | -5 | -5 | NaN | a negative price |
| `ore_stripping_ratio` | `0.5, -100, 10` | 1 | 1 | NaN | a negative depth, filled by hand |

#### Soils and basins

| Function | Arguments | Rust 1.1.1 | 2.0.0 | Accurate, and khanij 2.0.1 | Why |
|---|---|---|---|---|---|
| `sediment_delivery_ratio` | `-1` | 1 | NaN | NaN | a negative area |
| `denudation_rate` | `100, 0, 1` | 0 | NaN | NaN | no area |
| `denudation_rate` | `100, 1, 0` | 0 | NaN | NaN | no density |
| `denudation_rate` | `-1000, 1000000, 2700` | -0.3703703703703704 | -0.37037037037037035 | NaN | a negative export |
| `cation_exchange_capacity` | `-0.1, 0.05` | 5 | 5 | NaN | a negative clay fraction |
| `cation_exchange_capacity` | `0.3, 5` | 1015 | 1015 | NaN | organic matter above 1 |
| `soil_horizon_thickness` | `80, 30` | -50 | -50 | NaN | the bottom lies above the top |
| `soil_horizon_thickness` | `-5, 0` | 5 | 5 | NaN | the top lies above the surface |
| `soil_profile_depth` | `0, 30, 60, 30, 60, NaN` | 60 | 60 | NaN | the depth of one horizon is unknown |
| `soil_profile_depth` | `0, 30, 110, 30, 110, 90` | 110 | 110 | NaN | a horizon upside down |
| `sediment_production` | `1.5, 2700, 1000000, 0.001` | 4050 | 4050 | NaN | a relative rate above 1 |
| `sediment_production` | `-0.5, -2700, 1000000, 0.001` | 1350 | 1350 | NaN | two impossible signs cancelled |
| `transport_capacity` | `-10, 0.01, 0.005, 2, 1` | 157.788 | 157.78799999999998 | NaN | a negative discharge |
| `transport_capacity` | `1, 0.01, 0.005, NaN, 1` | 1.5778800000000002 | 1.57788 | NaN | 1 to the power of a NaN is 1 |
| `compute_budget` | `-200, 1000, 0, 500, 300, 0` | 800 | 800 | NaN | a negative source; KHANIJ_ERR_DOMAIN, and all four refuse |
| `compute_budget` [1] | `-100, 0, 0, 500, 300, 0` | -100 | -100 | NaN | a negative source gave a negative deposition |
| `compute_budget` [3] | `1000, 0, 0, -5, 300, 0` | 1000 | 1000 | NaN | a negative transport capacity was counted as 0 |
| `compute_budget` [1] | `1000, 0, 0, 500, 300, -5` | 300 | 300 | NaN | a negative sink was counted as 0 |
| `compute_budget` | `1000, 0, 0, NaN, 300, 0` | 1000 | 1000 | NaN | a NaN refuses the whole budget |
| `compute_budget` [3] | `∞, 0, 0, ∞, 300, 0` | NaN | 0 | NaN | ∞ − ∞; KHANIJ_ERR_DOMAIN |
| `sea_level_at` | `-50, 100000, 5000` | -15.450849718747369 | -15.450849718747373 | NaN | a negative half range |
| `sea_level_at` | `50, -100000, 5000` | -15.450849718747369 | -15.450849718747373 | NaN | a negative period |
| `sediment_supply_ratio` | `-10, -5` | 2 | 2 | NaN | a negative supply |

#### Ages

| Function | Arguments | Rust 1.1.1 | 2.0.0 | Accurate, and khanij 2.0.1 | Why |
|---|---|---|---|---|---|
| `c14_fraction_remaining` | `-5730` | 2.000021838999344 | 2 | NaN | a negative age is impossible |
| `isotope_branching_fraction` | `7` | cannot be asked | 1 | NaN | no such system; Rust's enum cannot ask |
| `parent_remaining` | `0.0001, -1000` | 1.1051709180756477 | 1.1051709180756477 | NaN | a negative elapsed time is impossible |
| `parent_remaining` | `-0.0001, 1000` | 1.1051709180756477 | 1.1051709180756477 | NaN | a negative decay constant is impossible |
| `half_life` | `-0.0001` | -6931.471805599453 | -6931.471805599453 | NaN | a negative decay constant is impossible |
| `decay_constant` | `-5730` | -0.00012096809433855938 | -0.00012096809433855938 | NaN | a negative half-life is impossible |
| `isochron_age` | `3, -0.1, 0.5, 1, 3, 0.702, 0.71, 0.72, 0.75` | 1108523537.5077982 | 1108523537.5077982 | NaN | a ratio of amounts cannot be negative |
| `isochron_age` [1] | `3, -0.1, 0.5, 1, 3, 0.702, 0.71, 0.72, 0.75` | 0.7033302583025829 | 0.703330258302583 | NaN | the same |
| `interval_duration` | `66, 143.1` | -77.1 | -77.1 | NaN | an interval cannot end before it starts |

#### Ice, volcanoes and heat

| Function | Arguments | Rust 1.1.1 | 2.0.0 | Accurate, and khanij 2.0.1 | Why |
|---|---|---|---|---|---|
| `basal_sliding_velocity` | `1e5, -1e5` | 0 | NaN | NaN | a negative effective pressure |
| `basal_sliding_velocity` | `0, 0` | 0 | NaN | NaN | 0/0: ice afloat that nothing pulls |
| `heat_flux` | `2.5, -1, 373.15, 288.15, 1000` | -0.2125 | NaN | NaN | a negative area, which its documentation refuses |
| `heat_flux` | `2.5, 1, 373.15, 288.15, -1000` | -0.2125 | NaN | NaN | a depth that is not positive, which its documentation refuses |
| `heat_flux` | `2.5, 1, -10, -20, 1000` | 0.025 | 0.025 | NaN | temperatures below absolute zero |
| `glen_rate_factor` | `20` | 2.397734247425964e-24 | 2.3974775334441345e-24 | NaN | no ice above its melting point |
| `glen_rate_factor` | `-300` | 1.5276424703782495e+104 | NaN | NaN | a temperature below absolute zero |
| `glen_flow_law` | `1, -10, NaN` | 3.5e-25 | 3.5e-25 | NaN | 1 to the power of a NaN was 1 |
| `glen_flow_law` | `1e5, 20, 3` | 2.397734247425964e-09 | 2.3974775334441346e-09 | NaN | no ice above its melting point |
| `glen_flow_law` | `1e5, -10, -1` | 3.5e-30 | 3.5e-30 | NaN | an exponent that is not positive is no creep law |
| `glen_flow_law` | `1e5, -300, 3` | 1.5276424703782495e+119 | NaN | NaN | the same |
| `mass_balance` | `-1, 0.5` | -1.5 | -1.5 | NaN | a negative accumulation |
| `mass_balance` | `1, -0.5` | 1.5 | 1.5 | NaN | a negative ablation |
| `isostatic_depression` | `-100` | -27.78787878787879 | -27.78787878787879 | NaN | a negative thickness |
| `isostatic_relaxation_time` | `-1e21, 1e6` | -12300.505221371093 | -12304.707134612781 | NaN | a negative viscosity |
| `isostatic_rebound_time` | `-1e21` | -4100.168407123698 | -4101.5690448709265 | NaN | a negative viscosity |
| `ice_surface_velocity` | `0.05, -200, -5` | 2.13994338709932 | 2.137635262531287 | NaN | a negative thickness, whose fourth power is positive |
| `ice_surface_velocity` | `2.5, 200, -5` | 3674.2356556176555 | 3670.2726565791754 | NaN | a slope past the vertical |
| `ice_surface_velocity` | `0.05, 200, 5` | 5.5014494821523625 | 5.4952269542907395 | NaN | no ice above its melting point |
| `magma_viscosity` | `50, -300` | ∞ | ∞ | NaN | a temperature below absolute zero |
| `magma_viscosity` | `150, 1200` | 138898637.4073049 | 138898637.4073052 | NaN | more than 100 % of silica |
| `magma_viscosity` | `-50, 1200` | 6305.988382396506 | 6305.988382396508 | NaN | less than none |
| `eruption_column_height` | `-1` | 0 | 0 | NaN | a negative mass flux |
| `pyroclastic_flow_runout` | `-1, 10` | 0 | 0 | NaN | a negative height |
| `pyroclastic_flow_runout` | `10, 120` | 0.1745506492821767 | 0.17455064928217587 | NaN | an angle past the vertical |
| `pyroclastic_flow_runout` | `0, 0` | 0 | 0 | NaN | 0/0 |
| `lava_flow_velocity` | `5, -1, 1, 2700` | 0 | 0 | NaN | a negative viscosity |
| `lava_flow_velocity` | `5, 100, -1, 2700` | 0 | 0 | NaN | a negative thickness |
| `lava_flow_velocity` | `5, 100, 1, -2700` | 0 | 0 | NaN | a negative density |
| `lava_flow_velocity` | `-5, 100, 1, 2700` | 0 | 0 | NaN | a negative slope |
| `lava_flow_velocity` | `170, 100, 1, 2700` | 15.326162113656617 | 15.326162113656622 | NaN | a slope past the vertical, whose sine is that of 10° |
| `lava_flow_velocity` | `200, 100, 1, 2700` | -30.18664654690202 | -30.18664654690202 | NaN | a slope past the vertical |
| `metal_solubility` | `100, -300` | 0.8646647167633873 | 0.8646647167633873 | NaN | a temperature below absolute zero |
| `precipitation_rate` | `-300, -300` | 1 | 1 | NaN | a temperature below absolute zero |
| `estimated_ore_grade` | `-1e-6, 300, 300, 0.1, 0.001` | 0.001 | 0.001 | NaN | a negative flux counted as none |
| `estimated_ore_grade` | `1e-6, 300, 300, 1.5, 0.001` | 0.006 | 0.006 | NaN | a porosity above 1 counted as 1 |
| `estimated_ore_grade` | `1e-6, 300, 300, -0.1, 0.001` | 0.001 | 0.001 | NaN | a negative porosity counted as none |
| `estimated_ore_grade` | `1e-6, 300, 300, 0.1, 1.5` | 1 | 1 | NaN | a background above 1 counted as 1 |
| `estimated_ore_grade` | `1e-6, 300, 300, 0.1, -0.001` | 0 | 0 | NaN | a negative background counted as none |
| `temperature_at_depth` | `288, -0.03, 10000` | -12 | -11.99999999999999 | NaN | a result below absolute zero |
| `temperature_at_depth` | `288, 0.03, -1000` | 258 | 258 | NaN | a negative depth |
| `temperature_at_depth` | `-5, 0.03, 1000` | 25 | 25 | NaN | a surface below absolute zero |
| `heat_stored` | `-10, 790, 5` | -39500 | -39500 | NaN | a negative mass |
| `heat_stored` | `10, -790, 5` | -39500 | -39500 | NaN | a negative specific heat |
| `lithostatic_pressure` | `-2700, 9.80665, 1000` | -26477954.999999996 | -26477954.999999996 | NaN | a negative density |
| `lithostatic_pressure` | `2700, 9.80665, -1000` | -26477954.999999996 | -26477954.999999996 | NaN | a negative depth |
| `gibbs_energy` | `1000, -300, 2` | 1600 | 1600 | NaN | a temperature below absolute zero |
| `intrusion_cooling` | `1473.15, 573.15, 50, 1e-6, -1` | 1473.15 | 1473.15 | NaN | a time before the sheet was there |
| `intrusion_cooling` | `1473.15, -5, 50, 1e-6, 1e9` | 1083.5797603332446 | 1083.579905704174 | NaN | a temperature below absolute zero |
| `intrusion_cooling_time` | `1473.15, -5, 800, 50, 1e-6` | 2243457778.122029 | 2243456420.0164733 | NaN | a temperature below absolute zero |
| `contact_aureole_temperature` | `10, -50, 1473.15, 573.15` | 573.15 | 573.15 | NaN | a negative half-width |
| `contact_aureole_temperature` | `0, 0, 1473.15, 573.15` | 573.15 | 573.15 | NaN | in a sheet of no width: 0/0 |
| `contact_aureole_temperature` | `10, 50, -5, 573.15` | 337.9372161444826 | 337.93725833876437 | NaN | a temperature below absolute zero |

#### Weathering, water and plates

| Function | Arguments | Rust 1.1.1 | 2.0.0 | Accurate, and khanij 2.0.1 | Why |
|---|---|---|---|---|---|
| `ocean_floor_age` | `100, -1` | 0 | NaN | NaN | a negative rate |
| `ocean_floor_age` | `-100, 25` | -4 | -4 | NaN | a negative distance |
| `ocean_floor_age` | `-100, 0` | 0 | -∞ | NaN | a negative distance |
| `ocean_floor_age` | `0, 0` | 0 | NaN | NaN | 0/0: the axis of a ridge that does not spread |
| `lithosphere_thickness` | `-1` | 0 | NaN | NaN | a negative age |
| `ocean_depth` | `-1` | 2500 | NaN | NaN | a negative age |
| `physical_weathering_rate` | `-5, 0.5` | 0 | 0 | NaN | a negative range of temperature |
| `physical_weathering_rate` | `20, -0.5` | 0 | 0 | NaN | a negative moisture |
| `physical_weathering_rate` | `20, 1.5` | 0.6 | 0.6 | NaN | a moisture above 1 |
| `physical_weathering_rate` | `∞, 0` | 0 | 0 | NaN | infinity times 0 |
| `chemical_weathering_rate` | `20, -1000` | 0 | 0 | NaN | a negative rainfall |
| `chemical_weathering_rate` | `-300, 1000` | 0 | 0 | NaN | below absolute zero |
| `erosion_rate` | `50, 120, 0` | 43.30127018922194 | 43.30127018922193 | NaN | a slope past the vertical |
| `erosion_rate` | `50, -15, 0` | 0 | 0 | NaN | a negative slope |
| `erosion_rate` | `-5, 15, 0` | 0 | 0 | NaN | a negative rainfall |
| `erosion_rate` | `50, 15, 1.5` | 0.6442920746712232 | 0.6442920746712231 | NaN | a cover above 1 |
| `erosion_rate` | `50, 15, -0.5` | 12.940952255126037 | 12.940952255126037 | NaN | a negative cover |
| `erosion_from_climate` | `288.15, 50, 120, 0.5` | 15.888926862352037 | 15.888926862352035 | NaN | a slope past the vertical |
| `erosion_from_climate` | `288.15, 50, 10, 1.5` | 0.2593630108037534 | 0.2593630108037534 | NaN | a cover above 1 |
| `arrhenius_weathering_rate` | `-10000000000, 50000, 288.15` | -8.637415402309173 | -8.637415405631481 | NaN | a negative pre-exponential factor |
| `dissolution_rate` | `-10000000000, 50000, 288.15` | -8.637415402309173 | -8.637415405631481 | NaN | a negative pre-exponential factor |
| `remaining_mineral_fraction` | `1, -0.001, 1000` | 2.718281828459045 | 2.718281828459045 | NaN | a negative rate constant |
| `remaining_mineral_fraction` | `1, 0.001, -1000` | 2.718281828459045 | 2.718281828459045 | NaN | a negative time |
| `remaining_mineral_fraction` | `-1, 0.001, 1000` | -0.36787944117144233 | -0.36787944117144233 | NaN | a negative amount |
| `mineral_weathering_rate/Gypsum` | `288.15` | 0.0016218100973589297 | 0.0016218100973589297 | NaN | Palandri & Kharaka 2004 determine no activation energy: known at 25 °C only |
| `stokes_settling_velocity` | `2650, 1000, -2e-05, 0.001, 9.81` | 0.0003597 | 0.0003597 | NaN | a negative diameter |
| `stokes_settling_velocity` | `2650, 1000, 2e-05, -0.001, 9.81` | -0.0003597 | -0.0003597 | NaN | a negative viscosity |
| `stokes_settling_velocity` | `-2650, 1000, 2e-05, 0.001, 9.81` | -0.0007957 | -0.0007957 | NaN | a negative density |
| `stokes_settling_velocity` | `2650, 1000, 2e-05, 0.001, -9.81` | -0.0003597 | -0.0003597 | NaN | a negative gravity |
| `buoyancy_force` | `-1000, 9.81, 1` | -9810 | -9810 | NaN | a negative density |
| `buoyancy_force` | `1000, -9.81, 1` | -9810 | -9810 | NaN | a negative gravity |
| `buoyancy_force` | `1000, 9.81, -1` | -9810 | -9810 | NaN | a negative volume |
| `sediment_drag_force` | `-1000, 1, 0.47, 0.01` | -2.35 | -2.35 | NaN | a negative density |
| `sediment_drag_force` | `1000, 1, -0.47, 0.01` | -2.35 | -2.35 | NaN | a negative drag coefficient |
| `sediment_drag_force` | `1000, 1, 0.47, -0.01` | -2.35 | -2.35 | NaN | a negative area |
| `terminal_velocity` | `-0.01, -9.81, 1000, 0.47, 0.001` | 0.6461012370446587 | 0.6461012370446587 | NaN | a negative mass and a negative gravity cancelled |
| `darcy_flow` | `-1e-06, 0.01, 100` | -1e-06 | -1e-06 | NaN | a negative conductivity |
| `darcy_flow` | `1e-06, 0.01, -100` | -1e-06 | -1e-06 | NaN | a negative area |
| `theis_drawdown` | `0.01, ∞, 0.0001, 0, 86400` | ∞ | ∞ | NaN | at the axis W is infinite and Q/(4πT) is 0: 0·∞ |
| `theis_drawdown` | `0.01, 0.001, ∞, 0, 86400` | ∞ | ∞ | NaN | the same: at the axis endless storage leaves r²S without a value |
| `cooper_jacob_drawdown` | `0.01, ∞, 0.0001, 0, 86400` | ∞ | ∞ | NaN | the same as Theis |
| `cooper_jacob_drawdown` | `0.01, 0.001, ∞, 0, 86400` | ∞ | ∞ | NaN | the same |
| `cooper_jacob_drawdown` | `0.01, 0.001, 0.0001, 1500, 86400` | 0 | 0 | NaN | past the radius of influence the approximation has no answer; Theis' has |
| `shields_parameter` | `5, 2650, 1000, 0.001, -9.81` | -0.30889939146819884 | -0.30889939146819884 | NaN | a negative gravity |
| `shields_parameter` | `5, 2650, -1000, 0.001, 9.81` | 0.1396394509376789 | 0.1396394509376789 | NaN | a negative density of the fluid |
| `critical_shields_parameter` | `0.001, 2650, 1000, 1e-06, -9.81` | -0.04643766893853981 | -0.04643766893853981 | NaN | a negative gravity |
| `critical_shields_parameter` | `0.001, 2650, -1000, 1e-06, 9.81` | -0.05911019154604239 | -0.05911019154604239 | NaN | a negative density of the fluid |
| `plate_velocity` | `0.5, 200` | -19.015452374029593 | -19.01547855392898 | NaN | no point is more than 180° from another |
| `plate_velocity` | `0.5, -30` | -27.798731661139676 | -27.798769933592187 | NaN | a negative angular distance |
| `full_spreading_rate` | `-10` | -20 | -20 | NaN | a negative rate |
| `slab_depth` | `200, 100` | 36.39702342662023 | 36.39702342662024 | NaN | a dip outside 0 to 90° |
| `slab_depth` | `-30, 100` | -57.735026918962575 | -57.735026918962575 | NaN | a negative dip |
| `slab_depth` | `100, 0` | -0 | 0 | NaN | a dip outside 0 to 90°, at the trench too |
| `slab_depth` | `30, -100` | -57.735026918962575 | -57.735026918962575 | NaN | a negative distance |
| `estimated_slab_dip` | `-10` | 30 | 30 | NaN | a negative age; Rust documents the 30 |
| `well_function` | `-1` | ∞ | NaN | NaN | its documentation asks for u > 0 |

### C. Classes, and yes or no

"None" is `KHANIJ_NONE`, −1. It is true in a bare `if`, so the answer of a yes-or-no function is compared with 1. A soil texture is asked by sand,
silt and clay.

| Function | Input | Rust 1.1.1 | 2.0.0 | khanij 2.0.1 | Why |
|---|---|---|---|---|---|
| `classify_vei` | NaN; −1 | V0; V0 | none | none | rule 1 of ADR 001, for this row and those to `classify_tas`. Rust documents V0 |
| `classify_magma` | NaN; −1 | Felsic; Ultramafic | none | none | |
| `classify_ridge` | NaN; −1 | UltraFast; UltraSlow | none | none | |
| `classify_grain_size` | NaN; −1 | Boulder; Clay | none | none | |
| `classify_sorting` | NaN; −1 | ExtremelyPoorlySorted; VeryWellSorted | none | none | |
| `classify_igneous_texture` | NaN; −1, neither glassy nor with phenocrysts | Aphanitic; Aphanitic | none | none | |
| `classify_facies` | NaN | Zeolite | none | none | |
| `classify_alteration` | NaN | Unaltered | none | none | |
| `classify_asi` | NaN | Metaluminous | none | none | |
| `classify_shand` | NaN | Metaluminous; Peralkaline when only CaO is the NaN and A/NK < 1 | none | none | |
| `classify_systems_tract` | NaN | Transgressive | none | none | |
| `classify_ph` | NaN | VeryStronglyAlkaline | none | none | a pH of −1 stays UltraAcid |
| `classify_tas` | NaN | Foidite | none | none | |
| `transport_regime` | NaN | Deposition | none | none | the same rule; Rust documents Deposition |
| `classify_tas` | `70, 12.9` | Trachyte | Rhyolite | Rhyolite | trachyte and rhyolite part at 69 % (Le Maitre et al. 2002) |
| `classify_tas` | `42.5, 7.9` | Tephrite | Foidite | Foidite | a point on a border goes to the field on one side by an exact test, not by how a product rounds |
| `unit_cell_systems` | `-5, -5, -5, 90, 90, 90` | yes | yes | none | none: no cell has negative sides |
| `mohs_scratches` | `50, 3` | refused by MohsHardness::new | yes | none | 50 is no Mohs hardness |
| `mohs_scratches` | `NaN, 5` | refused by MohsHardness::new | no | none | a NaN is no Mohs hardness |
| `mohr_coulomb_failure` | `-100000000, -20000000, -20000000, 0, 0, 0, 20000000, 30` | yes | yes | none | 30 radians: the angle is outside 0 to π/2 |
| `mohr_coulomb_failure` | `0, 0, 0, 0, 0, 0, 0, 0.5` | no | no | none | neither stress nor strength: 0/0 |
| `mohr_coulomb_failure` | `nan, 0, 0, 0, 0, 0, 1000000, 0.5` | no | no | none | a NaN has no answer |
| `mohr_coulomb_failure` | `-159851165.38479543, -7116.244919716464, -7116.244919716464, 0, 0, 0, 35146251.510152906, 0.7420533562950515` | no | no | yes | the exact factor is 7.4e-17 below 1; its double is 1 |
| `mohr_coulomb_failure` | `1000000, 1000000, 1000000, 0, 0, 0, 309336.2496096232, 0.3` | no | no | yes | tension past the envelope's apex by less than a double shows |
| `mohr_coulomb_failure` | `1000000, 1000000, 1000000, 0, 0, 0, 365028.49483042455, 0.35` | no | yes | no | tension short of the apex by less than a double shows |
| `mohr_coulomb_failure` | `-100000000, 0, 0, 0, 0, 0, 0, 1.5707963267948966` | no | no | yes | the factor is sin φ, 1.9e-33 below 1 |
| `mohr_coulomb_failure` | `-100000000, 0, 0, 1e-09, 0, 0, 50000000, 0` | no | no | yes | on the envelope but for a trace of shear |
| `mohr_coulomb_failure` | `94875671.46086842, 3.6369868796541915e-34, 3.6369868796541915e-34, 0, 0, 0, 47437835.73043421, 3.8334241261778805e-42` | no | no | yes | nearly no friction: the exact factor is 4e-58 below 1 |
| `classify_failure_mode` | `nan, 100000000, 10000000, 0.5, 100000000` | Stable | Stable | none | a NaN has no class; Rust documents Stable, the terms overrule it |
| `classify_failure_mode` | `inf, 1, 1, 0, 2` | Stable | Stable | none | an infinite pressure without friction: ∞·0 |
| `classify_failure_mode` | `10000000, 100000000, 10000000, 30, 100000000` | Brittle | Brittle | none | 30 radians: the angle is outside 0 to π/2 |
| `classify_failure_mode` | `10000000, 100000000, -10000000, 0.5, 100000000` | Brittle | Brittle | none | a negative cohesion |
| `classify_failure_mode` | `10000000, 100000000, 10000000, 0.5, -100000000` | Ductile | Ductile | none | a negative yield strength |
| `classify_failure_mode` | `0, 4985312.190420202, 1430629.2960865898, 0.5287251994965467, 19941248.761680808` | Brittle | Brittle | Stable | the stress is below the exact strength |
| `is_economically_viable` | `1, 65536, 1, 65532.72330922393` | yes | no | yes | a hair above break-even, compared without rounding |
| `is_economically_viable` | `-0.05, 1000000, -5000, 100000000` | yes | yes | none | a negative grade and price; none |
| `is_economically_viable` | `5, 1000000, 60, 299000000` | yes | yes | none | a grade above 1; none |
| `is_economically_viable` | `0.05, 1000, 1, -1` | yes | yes | none | a negative cost; none |
| `is_economically_viable` | `NaN, 1, 1, 1` | no | no | none | a NaN; none |
| `is_economically_viable` | `-0.5, -1000, 100, 10` | no | no | none | a negative grade and tonnage; none |
| `is_economically_viable` | `0.05, inf, 1, 1` | no | no | yes | the limit for endless ore |
| `is_economically_viable` | `0.05, inf, 1, 1e307` | no | no | yes | the same against any finite cost |
| `is_economically_viable` | `0, 1000, inf, 1` | no | no | none | an endless price of no metal; none |
| `is_economically_viable` | `0.05, inf, 1, inf` | no | no | none | endless ore at an endless cost; none |
| `is_economically_viable` | `1e-200, 1e250, 1e-150, 1e-110` | no | no | yes | grade times price left the range |
| `oxides_is_valid` | `120, 0, 0, 0, 0, 0, -20, 0, 0, 0, 0, 0` | yes | yes | no | a negative oxide; 1.1.1 documents the total alone |
| `oxides_is_valid` | `46.00000000000001, 1, 15, 3, 8, 1, 8, 11, 3, 2, 1, 3` | yes | yes | no | the exact sum is above 102 |
| `classify_asi` | `-1` | Metaluminous | Metaluminous | none | a negative index |
| `classify_shand` | `0, 0, 0, 0` | Peraluminous | Peraluminous | none | none of the four oxides |
| `classify_shand` | `14, -1, 0.1, 0.1` | Peraluminous | Peraluminous | none | a negative oxide |
| `classify_shand` | `-14, 1, 3, 1` | Peralkaline | Peralkaline | none | a negative oxide |
| `classify_shand` | `NaN, 0, 0, 0` | Peraluminous | Peraluminous | none | a NaN |
| `classify_shand` | `inf, inf, 1, 1` | Metaluminous | none | none | endless alumina and lime have no ratio |
| `oxides_shand` | `-1, 1, 15, 3, 8, 0, 7, 10, 3, 1, 0, 0` | Metaluminous | Metaluminous | none | an analysis with a negative oxide |
| `oxides_shand` | `500, 1, 15, 3, 8, 0, 7, 10, 3, 1, 0, 0` | Metaluminous | Metaluminous | none | an oxide above 102 % |
| `classify_tas` | `38, 1` | Picrite | Picrite | Foidite | a picrite is known by its MgO (IUGS 2002, 2.12.2) |
| `classify_tas` | `74.5, 2.6` | Dacite | Dacite | Rhyolite | the line drawn from (69, 8) to (76.5, 0.5) points at (77, 0) |
| `classify_tas` | `50, 15.5` | Foidite | Foidite | Phonolite | line through (57.6,11.7), (52.5,14) carried on straight |
| `classify_tas` | `62.9, 15` | Trachyte | Trachyte | Phonolite | line through (57.6,11.7), (61,13.5) carried on straight |
| `classify_tas` | `62, 7.8` | Trachyte | Trachyte | Trachyandesite | straight line (57.6,11.7)-(63,7); the double 7.8 is under it |
| `classify_tas` | `60, 6.45` | Andesite | Andesite | Trachyandesite | the double 6.45 is over the printed line |
| `classify_tas` | `69.3, 15` | Trachyte | Trachyte | Rhyolite | the 69 % line is carried on past 13 % alkalis |
| `classify_tas` | `19.9, 5` | Foidite | Foidite | none | under 20 % SiO2: carbonatites have their own diagram |
| `classify_tas` | `-5, 2` | Picrite | Picrite | none | a negative share |
| `classify_tas` | `90, 15` | Rhyolite | Rhyolite | none | 105 % in all |
| `classify_tas` | `95, 5.000000000000001` | Rhyolite | Rhyolite | none | the exact sum is above 100 |
| `oxides_tas` | `47, 1, 11, 0, 11, 0, 18, 10, 1.6, 0.4, 0, 0` | Basalt | Basalt | Picrite | MgO over 12 %, alkalis under 3 % (IUGS 2002, 2.12.2) |
| `oxides_tas` | `46, 0.4, 5, 0, 11.6, 0, 30, 6.5, 0.4, 0.1, 0, 0` | Basalt | Basalt | none | a komatiite, which has no class here |
| `oxides_tas` | `57, 0.3, 13, 0, 8.7, 0, 12, 7, 1.5, 0.5, 0, 0` | Andesite | Andesite | none | a boninite, which has no class here |
| `oxides_tas` | `40, 3, 14, 0, 16, 0, 7, 18, 1.5, 0.5, 0, 0` | Picrite | Picrite | Foidite | MgO of 7 % is no picrite |
| `oxides_tas` | `2, 0, 0, 0, 3, 0, 5, 90, 0, 0, 0, 0` | Picrite | Picrite | none | a carbonatite |
| `oxides_tas` | `0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0` | Picrite | Picrite | none | an analysis of nothing |
| `oxides_tas` | `50, 1, 15, 3, 8, 0, 7, 10, -3, 5, 0, 0` | BasalticAndesite | BasalticAndesite | none | a negative oxide |
| `oxides_tas` | `51, 1, 16, 2, 7, 0.2, 6, 9.8, 3, 0.8, 0.2, inf` | Basalt | BasalticAndesite | none | endless water |
| `oxides_tas` | `500, 1, 15, 3, 8, 0, 7, 10, 3, 1, 0, 0` | Rhyolite | Rhyolite | none | an oxide above 102 %: 50.0 typed as 500 |
| `systems_tract_at` | `-50, 100000, 5000` | TransgressiveST | Transgressive | none | a negative half range |
| `systems_tract_at` | `0, 100000, 50000` | FallingStageST | FallingStage | none | a sea that stands still has no tracts |
| `systems_tract_at` | `50, -100, 10` | TransgressiveST | Transgressive | none | a negative period |
| `classify_sorting` | `4` | ExtremelyPoorlySorted | ExtremelyPoor | VeryPoor | "over 4.00" is extremely poor: Folk 1980, p. 42 |
| `classify_igneous_texture` | `NaN, 1, 0` | Porphyritic | Porphyritic | none | a NaN refuses whatever the flags |
| `classify_igneous_texture` | `-1, 0, 1` | Glassy | Glassy | none | a negative size refuses whatever the flags |
| `soil_texture` | `0.47, 0.19, 0.35` | SandyClay | SandyClay | SandyClayLoam | 34.7 % clay as a share of the sum, 1.01 |
| `soil_texture` | `0.45, 0.14, 0.4` | Clay | Clay | SandyClay | 45.5 % sand as a share of the sum, 0.99 |
| `soil_texture` | `0.2, 0.4, 0.39` | SiltyClayLoam | SiltyClayLoam | ClayLoam | 20.2 % sand as a share of the sum, 0.99 |
| `soil_texture` | `0.06, 0.83, 0.12` | SiltLoam | SiltLoam | Silt | 11.9 % clay as a share of the sum, 1.01 |
| `soil_texture` | `0.702, 0.296, 0.002` | LoamySand | SandyLoam | SandyLoam | silt + 2 clay is 30 %, on the limit; Rust's products round below it |
| `soil_texture` | `0.852, 0.144, 0.004` | Sand | LoamySand | LoamySand | silt + 1.5 clay is 15 %, on the limit; the same rounding |
| `soil_texture` | `0.5, 0.5, 0.5` | refused by new | SiltyClay | none | a struct filled by hand with fractions that sum to 1.5 |
| `soil_profile_classify` | `A 0-10 cm, 2 %, pH 6; B 30-90 cm, pH 5.5, silty clay or sandy clay` | Inceptisol | Inceptisol | Alfisol | these hold more clay than the clay loams that count |
| `soil_profile_classify` | `A 0-10 cm, 2 %, pH 6; B 30-90 cm, pH 5.4, clay loam, silty or sandy clay loam` | Inceptisol | Inceptisol | Ultisol | the textures that make an Alfisol at pH 5.5 |
| `soil_profile_classify` | `O 24.1-64.1 cm, 60 %` | Entisol | Entisol | Histosol | 40 cm of peat; the doubles' difference is 39.99999999999999 |
| `soil_profile_classify` | `A 7.2-32.2 cm, 3.1 %, pH 5.6, loam` | Mollisol | Mollisol | Entisol | 25 cm is not more than 25 |
| `soil_profile_classify` | `B 28.3-128.3 cm, pH 5.4, clay` | Oxisol | Oxisol | Ultisol | 100 cm is not more than 100 |
| `soil_profile_classify` | `no horizons` | Entisol | Entisol | none | nothing is known of the soil |
| `soil_profile_classify` | `A 0-NaN cm, 4 %, pH 6.8, loam` | Entisol | Entisol | none | a NaN that the key reads |
| `soil_profile_classify` | `A 0-30 cm, organic matter 1.5, pH 6, loam` | Histosol | Histosol | none | a fraction above 1 |
| `soil_profile_classify` | `A -5-0 cm, 2 %, pH 6, loam` | Entisol | Entisol | none | the top lies above the surface |
| `interval_contains` | `66, 143.1, 100` | no | no | none | no interval, so none |
| `interval_contains` | `143.1, 66, -1` | no | no | none | an age in the future: none |
| `interval_contains` | `143.1, 66, NaN` | no | no | none | a NaN refuses: none |
| `is_spontaneous` | `NaN, 300, 100` | no | no | none | a NaN is no answer |
| `is_spontaneous` | `1000, -300, 2` | no | no | none | a temperature below absolute zero |
| `is_spontaneous` | `0, 1e-200, 1e-200` | no | no | yes | T·ΔS was rounded to 0, and its sign lost |
| `classify_facies` | `600, -1` | ContactHornfels | ContactHornfels | none | a negative pressure |
| `classify_facies` | `-300, 0.1` | Zeolite | Zeolite | none | a temperature below absolute zero |
| `facies_at_depth` | `-5, 25, 15, -2700` | Zeolite | Zeolite | none | a negative depth and density, whose product is positive |
| `facies_at_depth` | `20, 25, -300, 2700` | Zeolite | Zeolite | none | a surface below absolute zero |
| `facies_at_depth` | `1.3190930580673785e-307, 49, 35, 1.3698116171733803e308` | Blueschist | Blueschist | Zeolite | ρ·g overflowed |
| `classify_magma` | `150` | Felsic | Felsic | none | more than 100 % of silica |
| `classify_magma` | `∞` | Felsic | Felsic | none | more than 100 % of silica |
| `classify_alteration` | `-300` | Unaltered | Unaltered | none | a temperature below absolute zero |
| `flow_regime` | `1e-200, 1e-200, 1e+200, 1e-300` | Laminar | Laminar | Turbulent | ρv·d left the range: Re is 1e100 |
| `flow_regime` | `1000, ∞, 1, 0.001` | none | none | Turbulent | the Reynolds number has no end |
| `transport_regime` | `0.001, -5` | Deposition | Deposition | none | a negative speed: rule 1 of ADR 001 |
| `transport_regime` | `-0.001, 5` | Deposition | none | none | a negative diameter: rule 1 of ADR 001 |
| `transport_regime` | `1e+110, 1` | Transport | Transport | Deposition | d³ left the range |
| `transport_regime` | `1e-200, 0` | Transport | Transport | Deposition | still water lays every grain down; the settling velocity underflowed |
| `transport_regime` | `∞, ∞` | Erosion | Erosion | none | infinity beside infinity |
| `is_grain_mobile` | `1, 600, 1000, 0.01, 9.81` | no | no | none | a grain that floats does not lie on the bed; Rust documents false |
| `is_grain_mobile` | `NaN, 2650, 1000, 0.001, 9.81` | no | no | none | a NaN: rule 1 of ADR 001 |
| `is_grain_mobile` | `5, 2650, 1000, 0, 9.81` | no | no | none | a grain without a size |
| `is_grain_mobile` | `-5, 2650, 1000, 0.001, 9.81` | no | no | none | a negative shear stress |
| `is_grain_mobile` | `5, 2650, 1000, 0.001, -9.81` | no | no | none | a negative gravity |
| `is_grain_mobile` | `5, 2650, -1000, 0.001, 9.81` | no | no | none | a negative density of the fluid |
| `is_grain_mobile` | `1e+300, 1e+308, 1000, 1e-300, 9.81` | no | no | yes | the Shields number's divisor overflowed |
| `classify_ridge` | `160` | UltraFast | UltraFast | Fast | fast ridges end at 180 mm/yr (Seton et al. 2020, doi:10.1029/2020GC009214) |
| `SoilComposition::new` | `0.33, 0.33, 0.33` | refused | accepted | accepted | the documented tolerance on the sum is ±0.01, and 0.99 is within it |
| `SoilComposition::new` | `0.34, 0.34, 0.33` | refused | accepted | accepted | the same, at 1.01 |

How often the classes of ordinary rocks and soils change:

- **TAS**, on a grid of 0.1 wt% from 35 to 80 % SiO₂ and 0 to 16 % alkalis, 72 611 points: 4 435 have another field than in Rust 1.1.1. Of these
  1 800 are picrite that is now foidite, since only MgO tells a picrite; 1 623 trachyte that is now rhyolite; 456 foidite and 373 trachyte that
  are now phonolite; 130 dacite, now rhyolite; 40 trachyte, now trachyandesite; 13 others. 2.0.0 differed from Rust in 1 410, and 2.0.1 differs
  from 2.0.0 in 3 025.
- **Soil texture**, in whole percents: of the soils that Rust accepted, 7 of 434 that sum to 99 and 9 of 98 that sum to 101 have another class,
  because the classes are taken from shares of the sum; none of the 5 151 that sum to 100 has. In tenths of a percent, 20 of 501 501 that sum to
  100 have: they lie on a sloping limit, where Rust rounds to the class below. Rust refused 4 616 of the 5 050 soils that sum to 99, and 5 155 of
  the 5 253 that sum to 101.
- **Facies**: none of 18 144 points changes, though gravity there is 9.80665 and was 9.81.

### D. Tables and constants

| What | Rust 1.1.1 | 2.0.0 | khanij 2.0.1 | Source |
|---|---|---|---|---|
| halite, a | 5.64 Å | 5.6401 Å | 5.6401 Å | Walker et al. 2004 (COD 9003308) |
| quartz, a and c | 4.913, 5.405 Å | 4.9137, 5.4047 Å | 4.9137, 5.4047 Å | Kihara 1990 (COD 9005017) |
| calcite, a and c | 4.989, 17.062 Å | 4.9896, 17.061 Å | 4.9896, 17.061 Å | Effenberger et al. 1981 (COD 9017359) |
| diamond, a | 3.567 Å | 3.56672 Å | 3.56672 Å | Straumanis & Aka 1951 (COD 9012290) |
| talc, crystal system | Monoclinic | Monoclinic | Triclinic | Rayner & Brown 1973; Akizuki & Zussman 1978 |
| magnetite, density | 5.17 g/cm³ | 5.17 g/cm³ | 5.18 g/cm³ | measured 5.175 (Handbook of Mineralogy), to the preset's two decimals |
| corundum, molar mass | 101.961 g/mol | 101.9600768 | 101.9600768 | CIAAW 2024, for this row and those to fluorite |
| muscovite | 398.303 | 398.3019152 | 398.3019152 | |
| feldspar (KAlSi₃O₈) | 278.327 | 278.3268384 | 278.3268384 | |
| halite | 58.443 | 58.43976928 | 58.43976928 | chlorine was 35.453; the abridged value is now 35.45 |
| fluorite | 78.07400000000001 | 78.074806324 | 78.074806324 | |
| olivine, (Mg,Fe)₂SiO₄ | 252.38100000000003 | 252.381 | `KHANIJ_ERR_DOMAIN` | the mass of both alternatives together; an end member has one: Mg₂SiO₄ 140.691 |
| apatite, Ca₅(PO₄)₃(F,Cl,OH) | 556.758 | 556.75468916 | `KHANIJ_ERR_DOMAIN` | the same |
| topaz, Al₂SiO₄(F,OH)₂ | 218.05500000000004 | 218.054883124 | `KHANIJ_ERR_DOMAIN` | the same |
| elements without a standard atomic weight (Tc, Pm, Po to Ac, Np and beyond) | a mass number | `KHANIJ_ERR_NOT_FOUND` | `KHANIJ_ERR_NOT_FOUND` | the CIAAW gives none |
| granite, tensile strength | 170 MPa | 170 MPa | 12 MPa | GEO5 11 to 21, GEOL 615 7 to 25 MPa |
| basalt, tensile strength | 250 MPa | 250 MPa | 14 MPa | GEO5 3 to 18, GEOL 615 10 to 30 MPa |
| limestone, tensile strength | 80 MPa | 80 MPa | 5 MPa | GEO5 3 to 5, GEOL 615 5 to 25 MPa |
| sandstone, tensile strength | 50 MPa | 50 MPa | 6 MPa | GEO5 5 to 11, GEOL 615 4 to 25 MPa |
| marble, tensile strength | 100 MPa | 100 MPa | 10 MPa | GEO5 7 to 12 MPa, GEOL 615 has 15 |
| shale, tensile strength | 40 MPa | 40 MPa | 5 MPa | GEOL 615 2 to 10 MPa |
| quartzite, tensile strength | 300 MPa | 300 MPa | 15 MPa | GEO5 4 to 23, GEOL 615 10 to 30 MPa |
| gneiss, tensile strength | 200 MPa | 200 MPa | 10 MPa | GEO5 7 to 16, GEOL 615 5 to 20 MPa |
| conglomerate, density | 2.5 g/cm³ | 2.5 g/cm³ | 2.4 g/cm³ | Manger 1963: 2.28 dry, 2.41 saturated at 12.9 % porosity |
| shale, porosity | 0.05 | 0.05 | 0.10 | the density of 2.4 g/cm³ is dry shale's: Manger 1963 has 2.40 at 9.2 % and 2.54 at 5.2 % |
| schist, porosity | 0.01 | 0.01 | 0.02 | the medians of 62 schists of mica and quartz: 2.655 g/cm³ dry, 1.85 % (Ponce 2021) |
| least useful age, Sm–Nd | 100 Ma | 100 Ma | 10 Ma | garnet ages of 13 Ma (Farrell et al. 2024) |
| least useful age, Lu–Hf | 100 Ma | 100 Ma | 10 Ma | Lu-Hf garnet ages of the same rocks |
| closure temperature, U–Pb in monazite | 700 °C | 700 °C | 900 °C | above 900 at 10 µm (Cherniak et al. 2004) |
| closure temperature, U–Pb in titanite or sphene | 600 °C | 600 °C | 750 °C | a lower bound, 100 µm: natural crystals point to more than 750 (Moser et al. 2022; Smye et al. 2018); the experiments of Cherniak 1993 give 603 |
| closure temperature, U–Pb in apatite | 450 °C | 450 °C | 500 °C | Dodson's equation, 100 µm cylinder, diffusion of Cherniak et al. 1991 |
| closure temperature, K–Ar in hornblende | 530 °C | 530 °C | 553 °C | 500 µm, 10 °C/Ma (Reiners & Brandon 2006) |
| closure temperature, K–Ar in muscovite | 350 °C | 350 °C | 405 °C | 100 µm, 5 kbar (Harrison et al. 2009) |
| closure temperature, K–Ar in biotite | 310 °C | 310 °C | 348 °C | 500 µm, 10 °C/Ma (Reiners & Brandon 2006) |
| closure temperature, K–Ar in feldspar or k-feldspar or orthoclase | 150 °C | 150 °C | 223 °C | orthoclase, 10 µm domain (Reiners & Brandon 2006), for all three names |
| closure temperature, K–Ar in microcline or sanidine | 150 °C | 150 °C | `KHANIJ_ERR_NOT_FOUND` | no source was read for these two |
| closure temperature, Rb–Sr in biotite | 310 °C | 310 °C | 300 °C | top of Dodson 1973's 280-300, about 0.5 mm, no rate stated; others 350-450 |
| closure temperature, Rb–Sr in any K-feldspar | 200 °C | 200 °C | `KHANIJ_ERR_NOT_FOUND` | no source gives 200; diffusion data are far higher |
| closure temperature, Lu–Hf in garnet | 700 °C | 700 °C | 900 °C | hafnium, 0.5-1 mm, low pressure: 880 to 930 (Bloch et al. 2020) |
| VEI 8, greatest volume | 10¹³ m³ | 10¹³ m³ | ∞ | the scale is open (Newhall & Self 1982) |
| fresh water, density | 1000 kg/m³ | 1000 kg/m³ | 998.2 kg/m³ | water at 20 °C and 0.1 MPa, not at 4 °C (IAPWS SR6-08(2011)) |
| fresh water, viscosity | 0.001 Pa·s | 0.001 Pa·s | 0.0010016 Pa·s | IAPWS SR6-08(2011), 20 °C |
| fresh water, surface tension | 0.072 N/m | 0.072 N/m | 0.07274 N/m | IAPWS R1-76(2014), 20 °C; 0.072 is the value at 25 °C |
| fresh water, speed of sound | 1480 m/s | 1480 m/s | 1482 m/s | IAPWS SR6-08(2011), 20 °C |
| lava, speed of sound | 2000 m/s | 2000 m/s | 2600 m/s | basalt melt of 2.7 g/cm³ without bubbles (Manghnani, Sato & Rai 1986) |
| clay, specific yield | 0.03 | 0.03 | 0.02 | average specific yield of clay, 2 % (Johnson 1967, USGS WSP 1662-D) |
| weathering of feldspar: the solid; what it leaves; what dissolves | SiO2(s); Kaolinite (clay),Quartz; K⁺,HCO₃⁻ | SiO2(s); Kaolinite (clay),Quartz; K⁺,HCO₃⁻ | KAlSi3O8(s); Kaolinite (clay); K⁺,HCO₃⁻,H₄SiO₄ | feldspar's own formula; its silica leaves in solution (mass balance) |
| weathering of pyrite: the solid; what it leaves; what dissolves | Fe2O3(s) | Fe2O3(s) | FeS2(s) | pyrite's own formula, not its product's |
| weathering of olivine: the solid; what it leaves; what dissolves | MgO(s); Serpentine,Silica; Mg²⁺,HCO₃⁻ | MgO(s); Serpentine,Silica; Mg²⁺,HCO₃⁻ | Mg2SiO4(s); Goethite,Smectite; Mg²⁺,HCO₃⁻,H₄SiO₄ | olivine's own formula; iddingsite (Smith, Milnes & Eggleton 1987) |
| weathering of gypsum: the solid; what it leaves; what dissolves | CaCO3(s) | CaCO3(s) | CaSO4·2H2O(s) | gypsum's own formula, not calcite's |
| surface water, gravity | -9.81 m/s² | -9.81 m/s² | -9.80665 m/s² | pravash's preset has −9.81; standard gravity is 9.80665 (CGPM 1901) |

Quartz, calcite, talc, pyrite, magnetite, gypsum and diamond keep their molar masses to all printed digits, but for sums that Rust rounded on the
way. The values of the Vickers and Knoop tables, of the soils' available water and of the hydraulic conductivities are among the rows of A.

### E. The bridge to kimiya

An index is kimiya's of a substance; the arguments of a reaction are substance and amount by turns, two products and then two reactants. An amount of 0
leaves its substance out. Those of `equilibrium_of_an_amount` are the amount of CaCO₃ that comes apart, then the amount and the index of a substance
that stands on both sides.

The four rows that burn calcite (28, 10 and 25), the two of NO (19), and those with butane (74) and HBr (65) have the values of 2.0.2. 2.0.1 had the
same sums right with kimiya's substances: 1109.935 K and 1.144712898e307 kJ; 428.2121844752325 K; 8.916463059458599e-302 K; 9.641179160605838e307 kJ.

| Function | Arguments | Rust 1.1.1 | 2.0.0 | Accurate, and khanij 2.0.2 | Why |
|---|---|---|---|---|---|
| `lattice_energy` | `1.74756, 1, 1, 2.82e-10, 8` | -753362.7387120815 | -753362.7387120815 | -753362.7381983142 | kimiya's Coulomb constant is CODATA 2018's; now from CODATA 2022's eps0 = 8.8541878188e-12 |
| `lattice_energy` | `1.747565, 1, 1, 2.81e-10, 8` | -756045.908040691 | -756045.908040691 | -756045.9075250939 | the same constant |
| `ionic_radius` | `30` | 122 | 122 | NaN | Sn2+ (kimiya's row 30): not in Table 1 of Shannon 1976, who writes that "it is not meaningful to define an ionic radius" for it (p. 758) |
| `equilibrium_temperature` | `28, 1e-13, 10, 1e-13, 25, 1e-13, 1, 0` | NaN | NaN | 1116.1121168612274 | CaCO3 to CaO + CO2, 1e-13 mol: refused for a dS below 1e-10 J/K |
| `equilibrium_temperature` | `19, 0.1, 19, 0.2, 19, 0.3, 1, 0` | NaN | NaN | 432.6810844665446 | 0.1 + 0.2 - 0.3 is 3e-17 as doubles, and the doubles decide |
| `equilibrium_temperature` | `14, 3.5, 3, 1.611029325848775e305, 74, 5.3, 63, 5.2` | 8.916463059458597e-302 | NaN | 8.905302971710327e-302 | thousandths of a large amount overflowed |
| `equilibrium_temperature` | `19, ∞, 1, 1, 1, 1, 1, 0` | NaN | NaN | 432.6810844665446 | one infinite amount: the limit is that substance's own dH/S |
| `equilibrium_of_an_amount` | `1e-10, 1e20, 8` | NaN | 1113.654304955154 | 1116.1121168612274 | water on both sides used up the sum's digits; the sum is now exact |
| `equilibrium_of_an_amount` | `7.519198971420367e-13, 978026897156.7584, 69` | NaN | 1109.9352599548668 | 1116.1121168612274 | the same |
| `reaction_entropy` | `11, 5.2775704830728812e303, 52, 3.4, 72, 3.8, 2, 5.4` | 1.0432173573890164e306 | ∞ | 1.0432173573890164e+306 | thousandths of a large amount overflowed |
| `reaction_enthalpy` | `41, 5, 67, 2, 65, 2.6567040949588971e306, 28, 3` | 9.641179160605836e307 | ∞ | 9.481776914908303e+307 | the same |
| `reaction_gibbs` | `28, 8.7778e304, 10, 8.7778e304, 25, 8.7778e304, 1, 0` | 1.1447128979999997e307 | NaN | 1.150242912e+307 | the same; 2.0.0 gave the NaN with KHANIJ_OK |
| `reaction_gibbs` | `28, NaN, 10, 1, 25, 1, 1, 0` | NaN | NaN | NaN | the NaN now comes with KHANIJ_ERR_DOMAIN; 2.0.0 gave KHANIJ_OK |
| `is_reaction_spontaneous` | `28, NaN, 10, 1, 25, 1, 1, 0` | 0 | 0 | -1 | a NaN amount has no answer: KHANIJ_ERR_DOMAIN, and KHANIJ_NONE beside it as beside every error |
| `gibbs_at_temperature` | `-100, 50, -298.15` | -85.0925 | -85.0925 | NaN | below absolute zero |
| `gibbs_at_temperature` | `306.5, 1.2058707591681459e308, 1005.09` | -∞ | -∞ | -1.2120086413323119e+308 | T·dS overflowed before the division by 1000 |
| `gibbs_at_temperature` | `-1.1096057513810018e308, 5.9975503095530725e-308, 1726.36` | -1.1096057513810018e308 | -∞ | -1.1096057513810018e+308 | 1000·dH overflowed |
| `stable_polymorph` | `25, 8, 298.15` | 0 | 0 | -1 | CaCO3(s) and H2O(l): Rust documents the comparison as meaningless for two compositions |
| `stable_polymorph` | `8, 9, -300` | 0 | 0 | -1 | water and steam below absolute zero |
| `stable_polymorph` | `8, 9, nan` | 1 | -1 | -1 | no temperature: KHANIJ_ERR_DOMAIN; Rust named the second phase |

35 of kimiya's 76 substances were settled in 2.0.2. A row of kimiya gave way where it misses its own ΔG_f° by more than 0.2 kJ/mol; where a later
value is about half a kJ/mol or J/(mol·K) away or more, outside its uncertainty, and has the experiments on its side; or where it stands on the same
ion or element as such a row, or in a measured reaction with it. Methane, tenorite and butane do not meet this fully; their items say why they gave
way too. Most of the old rows are from NBS's tables of 1982 (Wagman et al., J. Phys. Chem. Ref. Data 11, suppl. 2), whose pages of nitrogen are headed
"Prepared 1964" and those of carbon 1966. "NEA" is the OECD Nuclear Energy Agency's Chemical Thermodynamics, volume 15 (Rand et al. 2024, No. 7626) or
14 (Grenthe et al. 2020, No. 7500); "USGS" is Bulletin 2131 (Robie & Hemingway 1995); "ATcT" is the Active Thermochemical Tables 1.228 (Ruscic & Bross
2026, doi 10.17038/CSE/3703591); "CODATA" is its key values of 1989 as NEA prints them. A row changes as a whole, with its own ΔG_f° = ΔH_f° −
T·ΔS_f°, worked out here with CODATA's elements where the source has none.

- **Magnesite** (NEA, p. 46). A fit to the solubility, the calorimetry, the decomposition and the measured entropy together (pp. 233–240). By it
  magnesite decomposes near 706 °C at 500 bar and 765 °C at 1000 bar, where Johannes & Metz (1968) measured 705 ± 5 and 765 ± 5 °C; by Holland &
  Powell's row (1998) near 701 and 759, by USGS's near 717 and 776, by kimiya's near 560 and 610. Against it: these temperatures are among its data,
  and two measurements of ΔG_f° agree with none of the rows, −1033.60 ± 0.40 from solubilities (Königsberger et al. 1992) and −1007.47 from
  electrochemical cells (Rock et al. 2001, work in progress).
- **Na₂CO₃ and nahcolite** (NEA, p. 47). kimiya's rows miss their own ΔG_f° by 2.55 and 1.92 kJ/mol; NBS marks them "G-H-S constraint has been
  relaxed". The new ones follow from Berg & Vanderzee's heats of solution (1978) with CODATA's ions; those of Rupert et al. (1965) agree within 0.05
  kJ/mol. USGS's are at most 0.15 kJ/mol away. The heat of decomposition does not decide, since it holds both pairs. (NEA, p. 550, has ΔH_f° = −949.07
  from it; its own numbers, 67.36 kJ at 473 K and a correction of 58 J, give −949.59.) Against them: the pressure of CO₂ and steam over nahcolite that
  Caven & Sand (1911) measured is twice what the new rows give, worked out here; kimiya's are further from it. Lescoeur's (1892), which Caven & Sand
  took for no true equilibrium, are 0.6 to 1.0 times the new rows' and a little nearer to kimiya's. NEA finds a factor of about 3 for Caven & Sand and
  suspects an impurity (p. 419), but it sets the pressure of both gases against that of each: its line in figure A-1 is half of what its own values
  give. That Na₂CO₃·3NaHCO₃ forms first could explain the rest.
- **K₂O** (NEA 14, p. 612). kimiya joins NBS's ΔH_f° to JANAF's ΔG_f° and S°, 1.39 kJ/mol apart. The tables that name a measurement rest on Rengade's
  calorimetry of 1907 and 1908, and every S° is an estimate, so this row is a repair and not a better measurement. USGS and JANAF have −363.2, which
  still carries the heat of formation of water of that time.
- **Potassium, KCl and KNO₃.** S° of potassium is CODATA's 64.68 ± 0.20 (NEA 15, p. 70); Hultgren and Gurvich have the same, JANAF 64.67, and NBS
  alone 64.18. The two salts are NEA's (14, p. 610) and fit it, as K₂O does. By the measured potential of K⁺/K, −2.9284 V (Giordano et al. 1977),
  ΔG_f° of KCl is −408.58; kimiya's would need −2.934 V. KNO₃ stands on CODATA's nitrate ion, NO₃⁻ −206.850 ± 0.400, where NBS had −207.36: with
  Parker's heat of solution (1965, NSRDS-NBS 2, p. 66) the ions give ΔH_f° = −493.88, and its solubility ΔG_f° = −393.90, worked out here. Against
  them: the heat of potassium in water puts ΔH_f° of KCl at −436.63, between the two rows, so that its Gibbs energy decides; and NEA took KNO₃ from
  Glushko's tables "not reviewed", ± 0.5.
- **Na₂O and NaOH** (NEA 14, p. 611; Gurvich et al. 1996, J. Phys. Chem. Ref. Data 25, p. 1260, where the minus sign of ΔG_f° is missing) stand on the
  same sodium ion as the new Na₂CO₃. 2 NaOH + CO₂ → Na₂CO₃ + H₂O takes −169.97 kJ with them, and −169.86 ± 0.4 by the heats of solution from which the
  two were made; with kimiya's NaOH beside the new carbonate −170.35. O'Hare's hydrolysis of Na₂O (1972, read in the abstract) gave −414.82 ± 0.28.
  Against them: the changes are about as small as the uncertainties. NaCl stays kimiya's, though it stands on the old ion: NEA's row (15, p. 70:
  −384.221, −411.260, 72.150) is only 0.08 and 0.11 kJ/mol away, and the measurements disagree. NaOH + HCl → NaCl + H₂O takes −179.05 kJ by the heats
  of solution; kimiya's rows gave −179.06, the new NaOH gives −178.87, and NEA's NaCl would give −178.98. But the solubility of NaCl with CODATA's
  ions gives ΔG_f° = −384.14, kimiya's value, worked out here.
- **Calcite, lime and calcium** (USGS, pp. 25, 15 and 6). The three go together, since the energies are printed for calcium's entropy of 42.90,
  measured from 8 K up by Hemingway, Robie & Chase (1997). What refutes the old rows is the entropies: 92.9 for calcite against 91.7 ± 0.2, and 39.75
  for lime against 38.1 ± 0.4. The pressure of CO₂ does not decide: calcite burns at 1 atm at 890 °C by the new rows and at 883 by kimiya's, and the
  sixteen studies of it that Ko, Ahmad & Chang (1982, pp. 4 and 5) accept of twenty-four have a mean of 890 and reach from 872 to 909, worked out here
  from their heats. Against them: CODATA (1989) and NEA (2024) keep 41.59 ± 0.40 for calcium, from heat capacities of 1930; from the newer measurement
  as it stood before 1997 Alcock, Chase & Itkin (1993, J. Phys. Chem. Ref. Data 22, p. 44) have 42.54 ± 0.3, and an integration of its points here
  gives 42.5, or 42.8 without four that stand off the curve, which would move ΔG_f° of both by 0.1 kJ/mol; and the solution calorimetry of the
  burning, 178.42 ± 0.10 kJ, is nearer to kimiya's 178.30 than to the new 178.79. On CODATA's scale NEA has −1128.983, −1207.500 and 91.710 for
  calcite, −603.296, −634.920 and 38.100 for lime: the same but for 0.1 to 0.2 kJ/mol, once calcium's entropy is made equal.
- **Hematite** (Hemingway 1990, Am. Mineral. 75, 781–790, table 6, p. 788). It rests on O'Neill's (1988) cells of magnetite and hematite. NEA's review
  of iron (Lemire et al. 2013, No. 6355, p. 44) prefers these to eleven other studies and has −744.448, −826.290 and 87.400. Against it: most other
  cells would make ΔH_f° about 1 kJ/mol less negative; the calorimetry of Laberty & Navrotsky (1998) gives −823.4 ± 1.2 with Hemingway's magnetite,
  which NEA sets aside for a possible oxidation of the samples' surface (p. 169); and NEA gives its row ± 2.63, which holds kimiya's value too.
- **Witherite** (Parker 1995, J. Phys. Chem. Ref. Data 24, 1023–1036, table 11, p. 1033) **and barite** go together, since both follow from Ba²⁺,
  which NBS has 3.2 kJ/mol too low by the newer calorimetry of barium. No source was found that prints a whole row for barite on the new ion, so it is
  worked out: Parker's Ba²⁺ (−557.60) and CODATA's SO₄²⁻, less the solubility, log K = −9.98 (Blount 1977, p. 950); USGS's S° (p. 28); and ΔH_f° from
  the two. Gurvich et al. (1996, by NASA/TP-2002-211556, p. 33) have −1470.0 and 132.1 for barite and −1214.0 and 112.1 for witherite, without Gibbs
  energies. BaSO₄ + CO₃²⁻ → BaCO₃ + SO₄²⁻ then takes 8.10 kJ, where Meyerhoffer's equilibrium (1905) gives 8.1 to 8.35, worked out here with Pitzer's
  equations; one new row with one old would give 4.9 or 11.7. kimiya's two old rows give 8.5, so this ties the two together and does not choose
  between the pairs; only the level of Ba²⁺ does. Against them: the level of Ba²⁺ hangs on one calorimetry (Fitzgibbon et al. 1973), two older ones
  stand nearer to NBS's, and a third lies 11 kJ/mol to the other side. Parker's witherite is itself adjusted: calorimetry by way of BaO gives −1210.79
  ± 2.0 (p. 1028), and he moved it by 2.24 to fit the other data. The latest papers on barite prefer Nordstrom & Munoz's row (1994: −1356.3, −1468.3,
  128.6), which has another Ba²⁺ and an entropy below the measured one. One of them (Majzlan, Navrotsky & Neil 2002, p. 1845) measured ΔH_f° of
  natural barite as −1464.2 and −1464.9 ± 3.7, by way of USGS's witherite; by way of the new witherite that is −1466.3 and −1467.0, which holds the
  new row.
- **Tenorite, zincite and sulfur.** CuO is JANAF's (p. 1019), from eleven studies of its equilibria with a mean of −37.32 kcal/mol; O'Neill's cells
  (1988), which it could not use, miss kimiya's row by 1.0 to 1.2 kJ/mol between 800 and 1200 K and this one by 0.1 to 0.25. kimiya's also misses
  itself by 0.16. Against it: JANAF gives its ΔH_f° ± 2.1, which holds kimiya's value too, so it is the later cells that decide. Zincite keeps
  CODATA's ΔH_f° and takes the S° of an adiabatic calorimeter, 43.16 ± 0.09 from 9 K up (Robie, Haselton & Hemingway 1989, J. Chem. Thermodyn. 21,
  743), with which Ma et al. (2013) agree, 43.1 ± 0.4; the old 43.64 rests on heat capacities of the 1920s. Against it: NEA still prints 43.65 ± 0.40
  (15, p. 64). Sulfur has CODATA's S° (NEA 15, p. 56), on which barite above stands; JANAF has 32.056 from the same measurements. kimiya's SO₂, SO₃
  and H₂SO₄ were made with 31.80 and now miss themselves by 0.08 or 0.09, which is left, being below the limit above; the ΔG_f° that would fit are
  −300.11, −370.97 and −689.92.
- **The gases and liquids of carbon**: acetylene, methane, ethane, propane, butane, formaldehyde, methanol, ethanol, acetic acid. ΔH_f° is ATcT's. S°
  is of NBS for acetylene (p. 2-92); of Gurvich, Veyts & Alcock (1991, by NASA/TP-2002-211556, p. 14) for methane, where NBS's 186.264 is 0.11 too low
  and does not go with the enthalpy function in ATcT's ΔH_f°; of Chao, Wilhoit & Zwolinski (1973, J. Phys. Chem. Ref. Data 2, pp. 433 and 436: 54.76
  and 64.58 cal/(mol·K) at 1 atm, here at 1 bar) for ethane and propane; of Chen, Wilhoit & Zwolinski (1975, the same journal 4, p. 863: 74.07) for
  butane; of Chao et al. (1986, 15, p. 1395) for formaldehyde; of Carlson & Westrum (1971), Haida, Suga & Seki (1977) and Martin & Andon (1982), by
  Domalski & Hearing (1996, pp. 24, 52 and 45), for the three liquids. The old values of acetylene, ethane and propane go back to combustions of 1934
  to 1945.
  - Ethane is decided by C₂H₄ + H₂ → C₂H₆, −136.3 ± 0.3 kJ by its heat (Kistiakowsky et al. 1935) and −136.2 and −136.3 by its equilibrium (1951): the
    new row gives −136.28, the old −136.94.
  - Methane differs by only 0.31, and goes with ethane: C₂H₆ + H₂ → 2 CH₄ takes −64.98 kJ by the two new rows and −64.94 by the two old, but −65.60
    with the new ethane beside the old methane. The reaction itself was not measured; that both pairs agree on it ties the two together and does not
    choose between the pairs. What sets the level is the equilibrium of graphite, hydrogen and methane, ΔG° = 37.521 ± 0.068 kJ at 1165 K (Smith 1946,
    by ATcT), which gives ΔH_f° = −74.56 ± 0.07, worked out here with the functions of the same NASA report. Burning it was measured as −890.578 ±
    0.078 kJ (Schley et al. 2010): −890.67 with the new row, −890.36 with the old. Against it: the same calorimeter, rebuilt, later gave 890.202 ±
    0.053 kJ for the real gas, about 890.19 for the ideal one (Kurzeja & Span 2019, J. Phys. Chem. Ref. Data 48, 043103, read in the abstract). That
    is the most precise of all and nearer to the old row; it asks for −74.98, or −74.87 with ATcT's CO₂ and H₂O. ATcT does not name it among its
    twenty main contributors.
  - Formaldehyde: the light that breaks HCHO and HCO apart gives CO + H₂ → HCHO as 1.30 ± 0.15 kJ, worked out here; the new row 1.30, the old 1.96.
    Against it: the one good combustion (Fletcher & Pilcher 1970) is the old row's.
  - Methanol: kimiya joins a ΔH_f° to NBS's other two numbers and misses by 0.28. Ethanol: its entropy was measured again from 14 K up; the heats of
    combustion do not choose. Against it: Green (1961) has 161.21 from Kelley's data of 1929, on the other side of the old 160.7.
  - Butane, the normal one, is the weakest, since the experiments do not choose: burning it was measured as −2877.52 ± 0.63 kJ (Pittam & Pilcher 1972)
    and −2876.2 ± 0.63 (Prosen et al. 1951), where the new row gives −2877.69 and the old −2877.04. It gave way so that it is on one scale with ethane
    and propane, and because the later of the two is on its side. Five other evaluations since 1974 lie between the two rows, −125.7 to −125.9.
    Against it: one of 1972 that was never published has −126.69; ATcT itself moved it from −125.94 ± 0.27 in version 1.122 to −125.50 ± 0.18; and
    0.32 of the change is only ATcT's CO₂ and H₂O, as said below.
  - Acetic acid: the mean of three combustions, weighted by their uncertainties, hangs on Lebedeva's (1964). As the NIST WebBook gives it, −874.2 ±
    0.2 kJ, the mean is −484.24, nearer to the old value, and the three do not agree; as ATcT lists it, −874.98 ± 0.23, the mean is −483.79, nearer to
    the new one, and they agree. The original was not read.
  - ΔH_f° and S° are from two sources each. ATcT's CO₂ and H₂O are 0.033 and 0.037 kJ/mol above the table's, so a combustion comes out more negative
    than ATcT means, by 0.32 kJ for butane.
- **NO and NO₂** (ATcT; S° of JANAF, p. 1603, and of Gurvich et al. 1989, by JPL Publication 25-1, p. 7-3). The old level is a flow calorimetry of
  1962. The dissociation limit of NO, 52400 ± 10 cm⁻¹ (Callear & Pilling 1970 and others), with the bond energies of N₂ and O₂ puts it at 91.18,
  worked out here; two others that ATcT lists, 52408 ± 10 and 52420 ± 12, put it at 91.09 and 90.94; the old row would need 52478. Gurvich et al.
  (1989, by NASA/TP-2002-211556) have 91.271, and NASA's panel (2025) 91.090. NO₂ is NO and an oxygen atom less a sharp threshold of light, 25128.57
  cm⁻¹, so the two move together. Against them: that calorimetry was given ± 0.17, and nothing that was read says what was wrong with it; and ATcT
  itself moved NO by 0.07 since version 1.122.
- **Ammonia and NH₄Cl.** Ammonia is ATcT's, with CODATA's S°. The equilibrium of its synthesis decides: the constants of Larson & Dodge (1923) at 325
  to 500 °C, taken to no pressure, are met at 1.00 on the average by the new row, at 1.07 by kimiya's and at 1.08 by CODATA's −45.940 ± 0.350, which
  NEA keeps. Against it: ATcT rests on the same constants; calorimetry of the synthesis gives −45.9 to −46.4, and JANAF chose −45.898. The salt goes
  with it: NH₃ + HCl → NH₄Cl takes −177.08 to −177.21 ± 0.3 kJ by the heats of solution, −177.02 by the new rows, −176.58 with kimiya's salt. No
  source prints the row. It is worked out from ATcT's ions and the heat of solution, 14.82 kJ; the table's HCl and KCl stand on CODATA's chloride ion,
  which is 0.09 lower. ATcT's own −314.700 would need 14.65, where the four calorimetries that it lists give 14.78 to 14.98; it follows the
  solubility, ΔG = −7.092 ± 0.020. On the row's ions that gives ΔG_f° = −203.23, worked out here, 0.10 from the row and within the uncertainty of the
  ions' entropies. ATcT 1.122 had −314.886; NEA has −315.120 ± 0.500, JANAF −314.553, USGS −314.4. Against it: the pressure over the salt measures the
  same reaction. Six studies of 1914 to 1962 give −176.36 ± 0.42 kJ by the third law (JANAF, p. 765), nearer to kimiya's salt. That needs the salt's
  entropy, which JANAF gives ± 4.2, so the heats of solution were preferred.
- **Nitric acid** is worked out as well, from CODATA's nitrate ion and Parker's heat of solution, −33.28 kJ; so it stands on one ion with KNO₃. Beside
  the new NO and NO₂ kimiya's would make 3 NO₂ + H₂O → 2 HNO₃ + NO take −73.54 kJ, where −71.5 ± 1.1 was measured; the new row gives −72.48. ATcT's
  −173.20 ± 0.18 was not taken: 39 % of it is one calorimetry of NH₄NO₃ (Becker & Roth 1934), and its list lacks a later one (Cox, Harrop & Head
  1979), whose nitrate ion is −206.81 ± 0.41, read in an extract of the abstract. Against the row: in the reaction above ATcT's value gives −71.74,
  nearer to the measurement; and the same equilibria of the gases, measured from 1937 to 1943, give −173.2 to −173.4 ± 0.25 for the liquid without the
  calorimetry of 1934, worked out here. The row's ± 0.41 holds both. With the heat of solution, 25.544 kJ, Cox's ion gives **NH₄NO₃** as −365.61 on
  CODATA's ammonium ion and −365.41 on ATcT's, within about ± 0.4, so it stays kimiya's, −365.56; ATcT has −365.09 ± 0.18.
- **HF** (ATcT; S° of CODATA). CODATA's −273.300 ± 0.700 is as good as the calorimetry of fluorine was. The bond energies of HF and F₂, measured since
  from their ion pairs, give −272.58 to −272.72, worked out here; Ruscic, Feller & Peterson (2014, Theor. Chem. Acc. 133, table 2) print −272.691.
- **HBr** is the least certain of all. The ΔH_f° is Paulechka & Kazakov's (2024, J. Phys. Chem. A 128, table 4), who took ATcT 1.130's. What moved it
  is the light that breaks HBr⁺ apart, which asks for −35.26 ± 0.24, and outdated heats of dilution in the loop through SO₂ on which CODATA rests.
  Dixon-Lewis et al. (2012) have −35.85 ± 0.15. Against it: without HBr⁺ Paulechka & Kazakov's fit gives −35.85 ± 0.28, and −36.12 if neither of the
  two heats of solution of bromine is refused; the bromination of hydrogen (Lacher et al. 1956) gives −36.47 ± 0.45 and a loop through As₂O₃ −36.17 ±
  0.33. ATcT's latest, −35.32 ± 0.12, was not taken, since it rests on a heat of solution of SO₂ that is 3 kJ/mol from calorimetry. The three
  measurements, −35.26, −36.47 and −36.17, have a weighted mean of −35.72, worked out here, but do not agree with one another. The other choice is
  CODATA's own row, −53.361, −36.290 and 198.700 (NEA 15, p. 55); kimiya's joins NBS's ΔG_f° to CODATA's ΔH_f°.
- **Glucose**, the α-D form (Goldberg et al. 2015, J. Chem. Thermodyn. 81, 184–226, p. 221): one paragraph with the three numbers. No equilibrium was
  found that tests its ΔG_f°.

These were weighed and stay kimiya's:

- **Quartz**, −910.7 (CODATA ± 1.0; NEA 2024 looked again and kept it, 15, pp. 44, 128 and 129). ATcT has −911.65 ± 0.62, from the same experiments
  and from loops through aqueous HF. The two overlap. The new HF supports part of those loops, so quartz is the first to look at again.
- **Octane**, −250.1. ATcT's −249.32 ± 0.51 rests on the same old combustions, and 0.60 of the difference is only its CO₂ and H₂O: with the table's,
  the row gives −5470.45 kJ where the three combustions have a mean of −5470.40 ± 0.75. The row misses its own ΔG_f° by 0.16. Butane's difference
  shrinks in the same way, but octane has no neighbour in the table that moved.
- **PCl₅**, 15 kJ/mol from JANAF, whose value does not follow from its own text. Gurvich et al. (1989, by NASA/TP-2002-211556, p. 26) have −376.0, 1.1
  away, but an S° of 367.2, 2.6 from kimiya's. **PCl₃**: 1.70 from JANAF's, which has ± 5.4, and 2.5 from Gurvich's −289.5, which has ± 2.0 by
  Burcat's tables, so that kimiya's lies outside. The original was not read, and no measurement was found that decides. PCl₅ → PCl₃ + Cl₂ takes 87.90
  kJ with kimiya's pair and 87.38 by its equilibrium (JANAF), so one of the two cannot move alone. **TiO₂, NaCl, HCl, HI, AgCl** and sodium's entropy
  lie within 0.3 of the later values, or no measurement chooses between them. TiO₂ misses itself by 0.12, because its S° is 50.33 where CODATA, whose
  ΔH_f° it has, has 50.62; PCl₃ by 0.14.

| Function | Arguments | Rust 1.1.1 | 2.0.0 and 2.0.1 | Accurate, and khanij 2.0.2 | Why |
|---|---|---|---|---|---|
| `gibbs_formation` | `54` | -1012.1 | -1012.1 | -1028.409 | MgCO3(s), magnesite, kJ/mol: ± 1.313 |
| `enthalpy_formation` | `54` | -1095.8 | -1095.8 | -1112.2 | the same: ± 1.3 |
| `standard_entropy` | `54` | 65.7 | 65.7 | 65.1 | J/(mol·K): measured from 13 K up as 65.09 ± 0.13 (Hemingway et al. 1977) |
| `gibbs_formation` | `60` | -1044.4 | -1044.4 | -1045.45 | Na2CO3(s): ± 0.345 |
| `enthalpy_formation` | `60` | -1130.7 | -1130.7 | -1129.25 | the same: ± 0.3 |
| `gibbs_formation` | `59` | -851 | -851 | -851.175 | NaHCO3(s), nahcolite: ± 0.365 |
| `enthalpy_formation` | `59` | -950.81 | -950.81 | -949 | the same: ± 0.2 |
| `standard_entropy` | `59` | 101.7 | 101.7 | 102 | the same: ± 1 |
| `gibbs_formation` | `49` | -322.09 | -322.09 | -321.171 | K2O(s): ± 4.383 |
| `enthalpy_formation` | `49` | -361.5 | -361.5 | -361.7 | the same: ± 4 |
| `standard_entropy` | `49` | 94.1 | 94.1 | 96 | the same: an estimate, ± 6 |
| `gibbs_formation` | `25` | -1128.8 | -1128.8 | -1128.5 | CaCO3(s), calcite: ± 1.4 |
| `enthalpy_formation` | `25` | -1206.9 | -1206.9 | -1207.4 | the same: ± 1.3 |
| `standard_entropy` | `25` | 92.9 | 92.9 | 91.7 | the same: ± 0.2 (Staveley & Linford 1969) |
| `gibbs_formation` | `28` | -604.03 | -604.03 | -603.1 | CaO(s), lime: ± 0.9 |
| `enthalpy_formation` | `28` | -635.09 | -635.09 | -635.1 | the same: ± 0.9 |
| `standard_entropy` | `28` | 39.75 | 39.75 | 38.1 | the same: ± 0.4, from heat capacities of 1969; 39.75 is from those of 1926 and before |
| `standard_entropy` | `38` | 41.42 | 41.42 | 42.9 | Ca(s): ± 0.1 |
| `gibbs_formation` | `26` | -742.2 | -742.2 | -744.273 | Fe2O3(s), hematite: ± 1.25 |
| `enthalpy_formation` | `26` | -824.2 | -824.2 | -826.23 | the same: ± 1.25 |
| `gibbs_formation` | `55` | -1137.6 | -1137.6 | -1134.37 | BaCO3(s), witherite |
| `enthalpy_formation` | `55` | -1216.3 | -1216.3 | -1213.03 | the same: ± 2 |
| `gibbs_formation` | `57` | -1362.2 | -1362.2 | -1358.57 | BaSO4(s), barite: about ± 1.9; worked out |
| `enthalpy_formation` | `57` | -1473.2 | -1473.2 | -1469.67 | the same |
| `gibbs_formation` | `15` | 209.2 | 209.2 | 210.7 | C2H2(g), acetylene: worked out from ΔH_f° and S° |
| `enthalpy_formation` | `15` | 226.73 | 226.73 | 228.23 | the same: ± 0.12 |
| `gibbs_formation` | `73` | -23.4 | -23.4 | -24.59 | C3H8(g), propane: worked out from ΔH_f° and S° |
| `enthalpy_formation` | `73` | -103.85 | -103.85 | -104.98 | the same: ± 0.14 |
| `standard_entropy` | `73` | 270.02 | 270.02 | 270.31 | the same |
| `gibbs_formation` | `71` | -389.9 | -389.9 | -388.17 | CH3COOH(l), acetic acid: worked out from ΔH_f° and S° |
| `enthalpy_formation` | `71` | -484.5 | -484.5 | -483.58 | the same: ± 0.18 |
| `standard_entropy` | `71` | 159.8 | 159.8 | 158 | the same; 159.8 is from heat capacities of 1929, extrapolated below 90 K |
| `gibbs_formation` | `16` | -910.3 | -910.3 | -907.87 | C6H12O6(s), α-D-glucose: ± 0.88 |
| `enthalpy_formation` | `16` | -1274.4 | -1274.4 | -1273.04 | the same: ± 0.87 |
| `standard_entropy` | `16` | 212.1 | 212.1 | 209.2 | the same: ± 0.4 (Boerio-Goates 1991) |
| `gibbs_formation` | `58` | -409.14 | -409.14 | -408.539 | KCl(s), sylvite: ± 0.151 |
| `enthalpy_formation` | `58` | -436.75 | -436.75 | -436.461 | the same: ± 0.129 |
| `standard_entropy` | `58` | 82.59 | 82.59 | 82.57 | the same: ± 0.17 |
| `gibbs_formation` | `61` | -394.86 | -394.86 | -394.027 | KNO3(s), niter: ± 0.517 |
| `enthalpy_formation` | `61` | -494.63 | -494.63 | -494 | the same: ± 0.5 |
| `standard_entropy` | `61` | 133.1 | 133.1 | 132.9 | the same: ± 0.4 |
| `standard_entropy` | `37` | 64.18 | 64.18 | 64.68 | K(s): ± 0.2 |
| `gibbs_formation` | `48` | -375.46 | -375.46 | -375.77 | Na2O(s): ± 0.344 |
| `enthalpy_formation` | `48` | -414.22 | -414.22 | -414.57 | the same: ± 0.3 |
| `standard_entropy` | `48` | 75.06 | 75.06 | 75.04 | the same: ± 0.4 |
| `gibbs_formation` | `31` | -379.49 | -379.49 | -379.651 | NaOH(s): ± 0.2 |
| `enthalpy_formation` | `31` | -425.61 | -425.61 | -425.8 | the same: ± 0.2 |
| `standard_entropy` | `31` | 64.46 | 64.46 | 64.43 | the same: ± 0.2 |
| `gibbs_formation` | `51` | -129.7 | -129.7 | -128.292 | CuO(s), tenorite |
| `enthalpy_formation` | `51` | -157.3 | -157.3 | -156.063 | the same: ± 2.1 |
| `standard_entropy` | `51` | 42.63 | 42.63 | 42.594 | the same: ± 0.4 |
| `gibbs_formation` | `50` | -320.48 | -320.48 | -320.33 | ZnO(s), zincite: worked out from ΔH_f° and S° |
| `standard_entropy` | `50` | 43.64 | 43.64 | 43.16 | the same: ± 0.09, measured from 9 K up |
| `standard_entropy` | `32` | 31.8 | 31.8 | 32.054 | S(rhombic): ± 0.05 |
| `gibbs_formation` | `12` | -50.72 | -50.72 | -50.431 | CH4(g), methane: worked out from ΔH_f° and S° |
| `enthalpy_formation` | `12` | -74.81 | -74.81 | -74.5 | the same: ± 0.042 |
| `standard_entropy` | `12` | 186.26 | 186.26 | 186.371 | the same; the older functions of NBS have 186.264 |
| `gibbs_formation` | `13` | -32.82 | -32.82 | -32.06 | C2H6(g), ethane: worked out from ΔH_f° and S° |
| `enthalpy_formation` | `13` | -84.68 | -84.68 | -84.02 | the same: ± 0.11 |
| `standard_entropy` | `13` | 229.6 | 229.6 | 229.23 | the same; printed as 54.76 cal/(mol·K) at 1 atm |
| `gibbs_formation` | `74` | -17.03 | -17.03 | -16.28 | C4H10(g), n-butane: worked out from ΔH_f° and S° |
| `enthalpy_formation` | `74` | -126.15 | -126.15 | -125.5 | the same: ± 0.18 |
| `standard_entropy` | `74` | 310.23 | 310.23 | 310.02 | the same; printed as 74.07 cal/(mol·K) at 1 atm |
| `gibbs_formation` | `76` | -102.53 | -102.53 | -103.193 | HCHO(g), formaldehyde: worked out from ΔH_f° and S° |
| `enthalpy_formation` | `76` | -108.57 | -108.57 | -109.226 | the same: ± 0.078 |
| `standard_entropy` | `76` | 218.77 | 218.77 | 218.76 | the same: ± 0.04 |
| `gibbs_formation` | `70` | -166.27 | -166.27 | -166.25 | CH3OH(l), methanol: worked out from ΔH_f° and S° |
| `enthalpy_formation` | `70` | -238.4 | -238.4 | -238.55 | the same: ± 0.15 |
| `standard_entropy` | `70` | 126.8 | 126.8 | 127.19 | the same; 126.8 is from heat capacities of 1929 |
| `gibbs_formation` | `17` | -174.78 | -174.78 | -174.12 | C2H5OH(l), ethanol: worked out from ΔH_f° and S° |
| `enthalpy_formation` | `17` | -277.69 | -277.69 | -277.35 | the same: ± 0.2 |
| `standard_entropy` | `17` | 160.7 | 160.7 | 159.86 | the same; 160.7 is from heat capacities of 1929 |
| `gibbs_formation` | `19` | 86.55 | 86.55 | 87.501 | NO(g): worked out from ΔH_f° and S° |
| `enthalpy_formation` | `19` | 90.25 | 90.25 | 91.191 | the same: ± 0.062 |
| `standard_entropy` | `19` | 210.76 | 210.76 | 210.758 | the same; 210.76 is this number rounded |
| `gibbs_formation` | `20` | 51.31 | 51.31 | 52.242 | NO2(g): worked out from ΔH_f° and S° |
| `enthalpy_formation` | `20` | 33.18 | 33.18 | 34.119 | the same: ± 0.062 |
| `standard_entropy` | `20` | 240.06 | 240.06 | 240.17 | the same |
| `gibbs_formation` | `18` | -16.45 | -16.45 | -16.004 | NH3(g), ammonia: worked out from ΔH_f° and S° |
| `enthalpy_formation` | `18` | -46.11 | -46.11 | -45.537 | the same: ± 0.029 |
| `standard_entropy` | `18` | 192.45 | 192.45 | 192.77 | the same: ± 0.05 |
| `gibbs_formation` | `30` | -80.71 | -80.71 | -80.17 | HNO3(l), nitric acid: worked out from ΔH_f° and S° |
| `enthalpy_formation` | `30` | -174.1 | -174.1 | -173.57 | the same: about ± 0.41, worked out |
| `gibbs_formation` | `62` | -202.87 | -202.87 | -203.33 | NH4Cl(s), salammoniac: worked out from ΔH_f° and S° |
| `enthalpy_formation` | `62` | -314.43 | -314.43 | -314.87 | the same: about ± 0.1, worked out |
| `gibbs_formation` | `64` | -275.4 | -275.4 | -274.795 | HF(g): worked out from ΔH_f° and S° |
| `enthalpy_formation` | `64` | -273.3 | -273.3 | -272.695 | the same: ± 0.027 by its source, about ± 0.12 by the bond energies of F2 |
| `standard_entropy` | `64` | 173.78 | 173.78 | 173.779 | the same: ± 0.003 |
| `gibbs_formation` | `65` | -53.45 | -53.45 | -52.76 | HBr(g): worked out from ΔH_f° and S° |
| `enthalpy_formation` | `65` | -36.29 | -36.29 | -35.69 | the same: ± 0.13 by its source, about ± 0.4 by the spread of the measurements |
| `reaction_gibbs` | `28, 1, 10, 1, 25, 1, 1, 0` | 130.40999999999997 | 130.41 | 131.04 | CaCO₃ → CaO + CO₂, kJ. Rust's last digits are its rounding: kimiya's entries are decimals and are summed as decimals |
| `reaction_enthalpy` | `28, 1, 10, 1, 25, 1, 1, 0` | 178.30000000000018 | 178.3 | 178.79 | the same; 178.86 ± 1.63 is the mean of sixteen studies of the CO₂ pressure, 178.42 ± 0.10 by solution calorimetry (Ko, Ahmad & Chang 1982) |
| `reaction_entropy` | `28, 1, 10, 1, 25, 1, 1, 0` | 160.64 | 160.64 | 160.19 | the same, J/K |
| `equilibrium_temperature` | `28, 1, 10, 1, 25, 1, 1, 0` | 1109.9352589641446 | 1109.9352589641435 | 1116.1121168612274 | the same, K, with ΔH° and ΔS° of 25 °C |
| `reaction_gibbs` | `47, 1, 10, 1, 54, 1, 1, 0` | 48.430000000000064 | 48.43 | 64.739 | MgCO₃ → MgO + CO₂, kJ |
| `reaction_enthalpy` | `47, 1, 10, 1, 54, 1, 1, 0` | 100.68999999999994 | 100.69 | 117.09 | the same; 116.68 ± 0.47 from the decomposition at 715 °C (Koziol & Newton 1995) |
| `reaction_entropy` | `47, 1, 10, 1, 54, 1, 1, 0` | 175.03999999999996 | 175.04 | 175.64 | the same, J/K |
| `equilibrium_temperature` | `47, 1, 10, 1, 54, 1, 1, 0` | 575.2399451553929 | 575.239945155393 | 666.6476884536552 | the same, K |
| `reaction_enthalpy` | `60, 1, 10, 1, 59, 2, 9, -1` | 135.58999999999992 | 135.59 | 133.42 | 2 NaHCO₃ → Na₂CO₃ + CO₂ + H₂O(g), kJ; 134.60 ± 1.34 from the heat measured at 473 K (Thomasson & Cunningham 1964), which holds the old value too |
| `reaction_enthalpy` | `14, 1, 1, 0, 15, 1, 1, 1` | -174.47 | -174.47 | -175.97 | C₂H₂ + H₂ → C₂H₄, kJ; −175.7 ± 0.7 by hydrogenation (Conn et al. 1939; Kistiakowsky et al. 1935) |
| `reaction_enthalpy` | `13, 1, 1, 0, 14, 1, 1, 1` | -136.94 | -136.94 | -136.28 | C₂H₄ + H₂ → C₂H₆, kJ; −136.3 ± 0.3 by the heat of hydrogenation (Kistiakowsky et al. 1935) |
| `reaction_enthalpy` | `13, 1, 1, 0, 15, 1, 1, 2` | -311.40999999999997 | -311.41 | -312.25 | C₂H₂ + 2 H₂ → C₂H₆; −312.0 ± 0.63 (Conn et al. 1939) |
| `reaction_enthalpy` | `10, 1, 8, 2, 12, 1, 2, 2` | -890.3599999999999 | -890.36 | -890.67 | CH₄ + 2 O₂ → CO₂ + 2 H₂O; −890.578 ± 0.078 (Schley et al. 2010), about −890.19 ± 0.05 (Kurzeja & Span 2019) |
| `reaction_enthalpy` | `76, 1, 1, 0, 11, 1, 1, 1` | 1.960000000000008 | 1.96 | 1.304 | CO + H₂ → HCHO; 1.30 ± 0.15 from the thresholds of photodissociation |
| `reaction_enthalpy` | `19, 2, 1, 0, 3, 1, 2, 1` | 180.5 | 180.5 | 182.382 | N₂ + O₂ → 2 NO; 182.36 ± 0.25 from the dissociation limit of NO |
| `reaction_enthalpy` | `30, 2, 19, 1, 20, 3, 8, 1` | -71.66 | -71.66 | -72.476 | 3 NO₂ + H₂O → 2 HNO₃ + NO; −71.5 ± 1.1 from the equilibrium of the gases and the heats of evaporation, which holds the old value too |
| `reaction_enthalpy` | `62, 1, 1, 0, 18, 1, 23, 1` | -176.01 | -176.01 | -177.023 | NH₃ + HCl → NH₄Cl; −177.08 to −177.21 ± 0.3 from the heats of solution, −176.36 ± 0.42 from the pressure over the salt (JANAF) |
| `reaction_enthalpy` | `63, 1, 1, 0, 18, 1, 30, 1` | -145.35000000000002 | -145.35 | -146.453 | NH₃ + HNO₃ → NH₄NO₃; −146.26 to −146.39 ± 0.3 from the heats of solution |
| `reaction_enthalpy` | `60, 1, 8, 1, 31, 2, 10, 1` | -171.79999999999995 | -171.8 | -169.97 | 2 NaOH + CO₂ → Na₂CO₃ + H₂O; −169.86 ± 0.4 from the heats of solution, of which the two new rows are made |
| `reaction_enthalpy` | `24, 1, 8, 1, 31, 1, 23, 1` | -179.05999999999995 | -179.06 | -178.87 | NaOH + HCl → NaCl + H₂O; −179.05 from the heats of solution, nearer to the old value: NaCl stays kimiya's |
| `reaction_enthalpy` | `23, 2, 34, 1, 33, 1, 65, 2` | -112.04 | -112.04 | -113.24 | Cl₂ + 2 HBr → 2 HCl + Br₂; −111.9 to −112.1 ± 0.7 through As₂O₃, which is nearer to the old value, and −113.8 to −114.6 through SO₂ |

### F. Behaviour

| Where | Rust 1.1.1 | 2.0.0 | khanij 2.0.1 |
|---|---|---|---|
| ten beds of 0.1 m in a column | 0.9999999999999999 m thick | 1 m | 1 m |
| an isochron whose ratios spread over 1e-7 | none | an age | an age |
| a tonnage–grade curve of grades 1e-17 and 2e-17 | one point, as if the grades were one | a point for each cutoff | a point for each cutoff |
| a new map: `nx, ny, cell_size_m` of `2, 2, -5`: no cell has a negative size; nor 0, NaN or infinity | a map | a map | `KHANIJ_ERR_DOMAIN` |
| a unit of age −1 set in a map: `x, y, age_ma` of `0, 0, -1`: x, y, age in Ma: no age is negative, NaN or infinite | a unit | a unit | `KHANIJ_ERR_DOMAIN` |
| the view of a map made as 2 by 2, after writing `nx, ny` of `5, 5`: nx and ny written to a map made as 2 by 2 | 25 cells | reads past the cells | `KHANIJ_ERR_DOMAIN` |
| the view of a map with a rock called `empty`, the name that cells without a unit have in the list of types | the type 0, as if there were no unit | 0 | a type of its own |
| a deposit, a unit or a layer with 0 for a name or a rock | cannot be asked: a string is no pointer | taken, and `null` in the JSON | `KHANIJ_ERR_DOMAIN` |
| the atoms of `H4294967295O4294967295`: the sum itself, not held at a u32 | 4294967295 | 4294967295 | 8589934590 |
| the formula `NaCl.2H2O`: a full stop before a digit may be a decimal point | H4 O2 Na Cl | H4 O2 Na Cl | `KHANIJ_ERR_INVALID_MINERAL` |
| the formula `Fe.95S`: the same; it is Fe0.95S | Fe S95, 96 atoms | Fe S95, 96 atoms | `KHANIJ_ERR_INVALID_MINERAL` |
| the formula `SiO2,Al2O3`: a comma stands only between alternatives in brackets | Al2 O5 Si, 8 atoms | Al2 O5 Si, 8 atoms | `KHANIJ_ERR_INVALID_MINERAL` |
| the formula `(Mg,)2SiO4`: no alternative after the comma | Mg2 O4 Si, 7 atoms | Mg2 O4 Si, 7 atoms | `KHANIJ_ERR_INVALID_MINERAL` |
| the formula `CaSO4·`: an empty part | Ca O4 S, 6 atoms | Ca O4 S, 6 atoms | `KHANIJ_ERR_INVALID_MINERAL` |
| the formula SiO2 and U+00A0: Rust trims Unicode white space at a part's ends; khanij takes ASCII's only | O2 Si, 3 atoms | `KHANIJ_ERR_INVALID_MINERAL` | `KHANIJ_ERR_INVALID_MINERAL` |
| the formula Ca, a vertical tab, CO3: one set of white space, bytes 9 to 13 and 32, everywhere | none | `KHANIJ_ERR_INVALID_MINERAL` | C Ca O3, 5 atoms |
| the JSON of the formula (Mg,Fe)2SiO4: the document could not tell that Mg and Fe are alternatives | `{"elements":{"Fe":2,"Mg":2,"O":4,"Si":1}}` | `{"elements":{"Fe":2,"Mg":2,"O":4,"Si":1}}` | `KHANIJ_ERR_DOMAIN` |
| the JSON of a unit cell with a = NaN: neither library reads the null back | `"a":null` | `"a":null` | `KHANIJ_ERR_DOMAIN` |
| the JSON of a mineral of hardness 50: khanij_from_json refuses the document | cannot be asked: MohsHardness::new refuses 50 | `"hardness":50.0` | `KHANIJ_ERR_INVALID_HARDNESS` |
| the JSON of a Miller index with h = 3000000000: khanij_from_json refuses the document | cannot be asked: h is an i32 | `"h":3000000000` | `KHANIJ_ERR_DOMAIN` |
| the JSON of a weathering reaction with the solid product say "x": names in a list are escaped | `["say \"x\""]` | ["say "x""], which is no JSON | `["say \"x\""]` |
| the JSON of a map with cell_size_m = -1: no cell has a negative size | `"cell_size_m":-1.0` | `"cell_size_m":-1.0` | `KHANIJ_ERR_DOMAIN` |
| the JSON of a map with a unit of age_ma = -5: no age is negative; khanij_grid_set refuses the unit | `"age_ma":-5.0` | `"age_ma":-5.0` | `KHANIJ_ERR_DOMAIN` |
| the JSON of a column whose first depth_top_m was set to -0.0: a depth that its layers do not give | cannot be asked: the layers are private | "depth_top_m":-0.0, read back as 0.0 | `KHANIJ_ERR_DOMAIN` |
| reading the JSON of a map, {"nx":0,"ny":0,"cell_size_m":-1.0,"cells":[]}: no cell has a negative size, as in khanij_grid_new | the map | the map | `KHANIJ_ERR_DOMAIN`, 0 |
| reading the JSON of a map of 1 x 1 whose unit has "age_ma":-5.0: no age is negative, as in khanij_grid_set | the map | the map | `KHANIJ_ERR_DOMAIN`, 0 |
| reading the JSON of an era, "Nonesuch": 0 is the first era, Paleozoic | an error | `KHANIJ_ERR_DESERIALIZE`, 0 | `KHANIJ_ERR_DESERIALIZE`, `KHANIJ_NONE` |
| reading the JSON of a Mohs hardness, 11: beside a code stands no number | an error | `KHANIJ_ERR_INVALID_HARDNESS`, 0 | `KHANIJ_ERR_INVALID_HARDNESS`, NaN |
| the topsoil's organic matter in an A with a NaN: a NaN is no measurement; outside 0 to 1 too | Some(NaN) | `KHANIJ_OK` with a NaN | `KHANIJ_ERR_DOMAIN` with a NaN |
| the units of an age of `-1`: no age is negative; a NaN gives the same | a position with no units | `KHANIJ_OK`, no units | `KHANIJ_ERR_DOMAIN`, no units |
| a reaction with −1 products | cannot be asked | the reactants alone | `KHANIJ_ERR_DOMAIN` |
| the molecule of a formula whose counts were set to H₋₂O | cannot be asked | a lone O | `KHANIJ_ERR_DOMAIN` |

The bridge to dravya came with 2.1.0. A rock breaks without yielding, and dravya 2.2.0 asks for such a solid's tensile strength in both places; Rust
put the compressive strength in the first, and in the second a figure above it that is no rock's:

| Yield and ultimate tensile strength of dravya's material | Rust 1.1.1 | khanij 2.1.0 |
|---|---|---|
| granite | 150, 170 MPa | 12, 12 MPa |
| basalt | 200, 250 MPa | 14, 14 MPa |
| limestone | 60, 80 MPa | 5, 5 MPa |
| sandstone | 40, 50 MPa | 6, 6 MPa |
| marble | 80, 100 MPa | 10, 10 MPa |
| shale | 30, 40 MPa | 5, 5 MPa |
| quartzite | 250, 300 MPa | 15, 15 MPa |
| gneiss | 160, 200 MPa | 10, 10 MPa |

## Consequences

- **Positive** — whoever moves from 1.1.1, 2.0.0 or 2.0.1 finds each number that changes, and why.
- **Negative** — the register is kept by hand. A new conflict needs a row, and the rows of C, D and F are held by the suites, not by the
  register's check.
