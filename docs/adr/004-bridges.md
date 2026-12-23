# 004 — Two optional bridges, and what stands in for the libraries not yet ported

**Status**: Accepted
**Date**: 2026-12-22, amended 2026-12-23

## Context

Rust 1.1.1 always depended on hisab, and by feature on kimiya, pravash, dravya, ushma and badal. In Cyrius a dependency's bundle becomes part
of every program that takes the library. When this was decided, kimiya, hisab and pravash had Cyrius releases, and dravya, ushma and badal did
not. They have since: dravya and ushma 2.0, and badal 2.0.0. Bridges to them add public functions, so they wait for a minor release
([roadmap](../development/roadmap.md#4-upstream)).

## Decision

- **The core has no dependency but the standard library.** What Rust took from hisab and ushma is a few lines each, and is in the core with
  its own truth cases.
- **Two bridges, a bundle each.** `dist/khanij-chemistry.cyr` stands on kimiya (and hisab under it), `dist/khanij-fluids.cyr` on pravash. A
  program that wants one includes the library's bundle, khanij's, then the bridge.
- **Molar masses are in the core**, on the CIAAW's table of 2024 in full. kimiya's weights are rounded to five digits, which would give
  corundum 101.961 g/mol beside the 101.9600768 of khanij's own oxide table.
- **Stand-ins are marked** `UPSTREAM(Ln)` in the source, to be replaced by the library's own:

| Mark | Stands in for | Where |
|---|---|---|
| L1 | erf and erfc: ganita has no correctly rounded ones; copied from pramana 2.0.2 by `scripts/vendor_pramana.py` | `src/special.cyr` |
| L2 | dravya's `Material` and `StressTensor`. dravya refuses a tensile strength below the yield strength; a rock's is far below its compressive strength, which khanij has as `yield_strength`, so a bridge must convert | `src/rock_mechanics.cyr` |
| L3 | badal's `AtmosphericState` | `src/weathering.cyr` |
| L4 | standard gravity in pravash's 2-D water preset, which has −9.81 m/s². khanij sets 9.80665 itself | `src/fluids.cyr` |
| L5 | the Coulomb constant of CODATA 2022 in the lattice energy; kimiya's is CODATA 2018's. Also asked of kimiya: atomic weights in full, chlorine's 35.45 of today (it has 35.453), the source of the 122 pm of Sn²⁺, which is not in Shannon (1976), and energies of Na₂CO₃, NaHCO₃ and K₂O that agree with their entropies | `src/chemistry.cyr` |

## Consequences

- **Positive** — a program that classifies soils compiles no chemistry.
- **Negative** — `cyrius distlib --all` ends with status 1: it compiles each bundle alone, and a bridge's needs the core's.
  `cyrius distlib --check` ends with 0, and the two bridge examples build and run in the gates.
- **Neutral** — each stand-in is to be deleted once its library is released.
