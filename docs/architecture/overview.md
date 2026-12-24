# Architecture

khanij is a library of functions over `f64`s and plain structs: nothing runs in the background and nothing is shared, but for the log level.
Maps, columns and their views keep the caller's strings, not copies, so those must stay as they are for as long as the map or the column is used.
The core is one bundle, `dist/khanij.cyr`; the four bridges have a bundle each ([ADR 004](../adr/004-bridges.md)).

## Modules

In the order of the bundle, where each may use those above it. The manifest's `[lib]` is that list; no file in `src/` includes another.

| Module | What it has |
|---|---|
| `special`, `special_data` | erf and erfc, correctly rounded, from pramana ([generated](../../scripts/vendor_pramana.py)) |
| `mathx` | double-double sums, products, quotients and roots; numbers as m·2^e, so that no step leaves the range; angles in degrees; e^x and ln for a double-double; Arrhenius factors; E₁ |
| `error` | the codes `KHANIJ_ERR_*` and their texts |
| `text` | lists of words inside a string: element symbols, minerals, log levels |
| `logging` | `khanij_log_init`, `KHANIJ_LOG`, and a warning of what a map or a column refuses to take, only with `-D KHANIJ_LOGGING` |
| `crystal`, `crystallography` | the seven systems; unit cells, Miller indices, d-spacings, Bragg's law |
| `mineral` | 15 minerals; Mohs, Vickers and Knoop hardness |
| `formula` | formulas with subscripts, hydrates and solid solutions; atomic weights and molar masses |
| `rock` | 13 rocks; densities, porosity, the rock cycle |
| `ore` | deposits, cutoff grade, present value, tonnage–grade curves |
| `geochemistry` | oxide analyses, the TAS diagram, alumina saturation, Mg number, fractional crystallisation |
| `soil` | the USDA triangle, horizons, orders, pH, conductivity |
| `dating` | seven isotope systems, radiocarbon, isochrons, closure temperatures |
| `glaciology`, `volcanic`, `hydrothermal`, `geothermal` | ice; magma and eruptions; alteration and ore grade; heat, facies, intrusions |
| `weathering`, `hydrology`, `sediment`, `stratigraphy` | weathering and climate; grains, wells and flow; budgets; sea level and systems tracts |
| `tectonics`, `texture`, `timescale` | plates and slabs; grain sizes and sorting; the ICS chart v2026/06 |
| `rock_mechanics` | eight materials; seismic velocities, Mohr–Coulomb, slopes, weathered rock |
| `grid`, `soorat` | maps and columns; what soorat needs to draw them, crystals and strike–dip marks |
| `bridge` | conversions between quantities of other libraries |
| `json` | every type of data to and from JSON |
| `chemistry` (bridge) | reactions, polymorphs, lattice energy and ions, on kimiya |
| `fluids` (bridge) | khanij's fluids and a surface-water run, for pravash |
| `mechanics` (bridge) | rocks and stresses as dravya's materials and stresses, and back |
| `weather` (bridge) | badal's state of the air as khanij's, and back |

## How a number is computed

1. An argument that has no answer is refused before any arithmetic: a code with a NaN, or a NaN where the function has no code.
2. A constant that a source gives in decimals, and that takes part in a difference, a quotient or an exponent, has a low part beside it.
3. Sums that can cancel are taken in double-double and rounded once; those of an isochron, and the borders of the failure envelope, are exact
   integers. Angles in degrees are reduced before π enters, so sin 180° is 0.
4. Elementary functions are ganita's correctly rounded ones, and a fused multiply-add is written as one, so that every target does the same.

3 and 4 are what makes the results the same on every target. [ADR 002](../adr/002-truth-and-bits.md) says how both claims are checked.

## Things that are not obvious

- A class is an `i64`, and `KHANIJ_NONE` is −1. Do not index a table with one before checking it. A yes-or-no function gives it too, and −1 is
  true in a bare `if`: compare the answer with 1.
- Every pointer must be valid, unless the function's comment says that it refuses 0.
- Soil horizons have depths counted down from the top of the soil, organic layers included.
- Lengths are in the unit the parameter's name ends in: `_m`, `_km`, `_mm`, `_cm`. Angles are in degrees where the name says `deg` and in
  radians where it says `rad`.
- A material's `yield_strength` is its strength in compression, which dravya's record has no place for: the bridge gives it the tensile one.
- Stresses in a `KhanijStress` are positive in tension; a normal stress or confining pressure given as one number is positive in
  compression.
- A struct has only 8-byte slots, so an array of them is an array of words; a pointer to a struct steps by whole structs (`p + 1`).
- `lib/` is vendored by `cyrius deps` and never edited.

## Who uses it

kiran (terrain, textures) and joshua (tectonics, erosion, eruptions). kimiya, pravash, dravya and badal are what the bridges stand on.
