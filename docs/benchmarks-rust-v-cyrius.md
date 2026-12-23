# Rust 1.1.1 and Cyrius 2.0.1, timed

The port was allowed to be slower, and it is: accuracy and the same bits on every target were worth more. This says by how much.

| Bench | Rust, ns | Cyrius, ns | |
|---|---:|---:|---:|
| `mohs_to_vickers` | 7 | 32 | 4.6× |
| `unit_cell_volume` | 24 | 1,197 | 50× |
| `d_spacing_quartz_101` | 43 | 4,704 | 109× |
| `soil_texture_classify` | 2 | 99 | 50× |
| `physical_weathering_rate` | 1 | 13 | 13× |
| `chemical_weathering_rate` | 19 | 95 | 5.0× |
| `erosion_rate` | 14 | 154 | 11× |
| `formula_parse_simple` | 176 | 1,339 | 7.6× |
| `formula_parse_unicode` | 553 | 2,412 | 4.4× |
| `classify_tas` | 13 | 831 | 64× |
| `alumina_saturation_index` | 3 | 96 | 32× |
| `c14_age` | 5 | 22 | 4.4× |
| `isotope_system_age` | 13 | 117 | 9.0× |
| `glen_flow_law` | 19 | 326 | 17× |
| `net_present_value` | 12 | 95 | 7.9× |
| `tonnage_grade_curve_100_blocks` | 1,832 | 27,550 | 15× |
| `hjulstrom_erosion_velocity` | 15 | 122 | 8.1× |
| `well_function` | 12,683 | 1,430 | 0.11× |
| `theis_drawdown` | 12,050 | 1,563 | 0.13× |
| `intrusion_cooling` | 36 | 242 | 6.7× |
| `mohr_coulomb_strength`, see below | 17 | 185 | 11× |
| `mineral_weathering_rate` | 25 | 393 | 16× |

23 December 2026, AMD Ryzen 7 5800H, x86_64 Linux. The benches are those of the crate's `benches/benchmarks.rs` that have a twin with the same
arguments in `tests/twins.bcyr`. Rust is the release build of Rust 1.100 under criterion, the least of its estimates over four runs, on 22 December;
Cyrius is the least of twelve runs of `cyrius bench`. The computer was busy with other work (load 10 to 20), which is why the least is shown and not
the mean. Read the ratios as sizes, not as measurements to two digits. An empty bench takes 2 ns in Cyrius, which is included.

`mohr_coulomb_strength` is no pair: the crate's bench has the angle where the cohesion belongs and takes the tangent of 10⁷ radians, which 2.0.1
refuses. The twin asks for 10 MPa, 30° and 50 MPa, and has four runs.

## Where the time goes

- **Impossible input.** Every function looks at its arguments first: a NaN, a negative mass, a share over 1. That is some tens of nanoseconds, and most of
  the ratio where Rust takes 2 to 20.
- **Correctly rounded functions.** ganita's `exp`, `ln` and `pow` give the one right result on every target, and cost more than a C library's.
- **Sums that cancel.** A unit cell, a d-spacing, a tonnage curve and the stresses are worked out in double-double, or in whole numbers of any size where
  that is not enough: 1 to 15 µs.
- **Borders.** The TAS diagram and the classes of rock by their alumina decide on which side of a line a point is with exact products.

The well function is faster than Rust's quadrature, with every digit. The dearest calls are an isochron through points above each other, the principal
stresses and a failure beside the envelope, at 10 to 15 µs.

To measure again: `cyrius bench`, or `./scripts/bench-history.sh "label"`, which keeps a history on your computer.
