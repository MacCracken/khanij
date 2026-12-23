# Rust 1.1.1 and Cyrius 2.0.0, timed

The port was allowed to be slower, and it is: accuracy and the same bits on every target were worth more. This says by how much.

| Bench | Rust, ns | Cyrius, ns | |
|---|---:|---:|---:|
| `mohs_to_vickers` | 7 | 28 | 4.0× |
| `unit_cell_volume` | 24 | 9,023 | 376× |
| `d_spacing_quartz_101` | 43 | 15,518 | 361× |
| `soil_texture_classify` | 2 | 190 | 95× |
| `physical_weathering_rate` | 1 | 14 | 14× |
| `chemical_weathering_rate` | 19 | 83 | 4.4× |
| `erosion_rate` | 14 | 7,620 | 544× |
| `formula_parse_simple` | 176 | 1,661 | 9.4× |
| `formula_parse_unicode` | 553 | 2,884 | 5.2× |
| `classify_tas` | 13 | 2,619 | 201× |
| `alumina_saturation_index` | 3 | 8 | 2.7× |
| `c14_age` | 5 | 21 | 4.2× |
| `isotope_system_age` | 13 | 79 | 6.1× |
| `glen_flow_law` | 19 | 314 | 17× |
| `net_present_value` | 12 | 72 | 6.0× |
| `tonnage_grade_curve_100_blocks` | 1,832 | 156,400 | 85× |
| `hjulstrom_erosion_velocity` | 15 | 111 | 7.4× |
| `well_function` | 12,683 | 25,078 | 2.0× |
| `theis_drawdown` | 12,050 | 24,664 | 2.0× |
| `intrusion_cooling` | 36 | 39 | 1.1× |
| `mohr_coulomb_strength` | 17 | 141 | 8.3× |
| `mineral_weathering_rate` | 25 | 597 | 24× |

22 December 2026, AMD Ryzen 7 5800H, x86_64 Linux. The benches are those of the crate's `benches/benchmarks.rs` that have a twin with the same
arguments in `tests/twins.bcyr`. Rust is the release build of Rust 1.100 under criterion, the least of its estimates over four runs; Cyrius is the least of
three runs of `cyrius bench`. The computer was busy with other work (load about 20), which is why the least is shown and not the mean. Read the
ratios as sizes, not as measurements to two digits. An empty bench takes 2 ns in Cyrius, which is included.

## Where the time goes

- **Angles in degrees.** A unit cell's volume and d-spacing take several sines and cosines in double-double, each a series, so that they keep their
  digits near 0°, 90° and 180°. `erosion_rate` has a slope in degrees.
- **Borders.** The TAS diagram and the soil triangle decide on which side of a line a point is with exact products, and a tonnage curve rounds
  each cutoff exactly.
- **Correctly rounded functions.** ganita's `exp`, `ln` and `pow` give the one right result on every target, and cost more than a C library's.
- **Wells.** 1.1.1 already spent its time on a quadrature here; the series and continued fraction in double-double take twice that and have every digit.

The first is the one to work on: a table-driven sine is in the [roadmap](development/roadmap.md#5-backlog).

To measure again: `cyrius bench`, or `./scripts/bench-history.sh "label"`, which keeps a history on your computer.
