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
- **Molar masses are in the core**, on the CIAAW's table of 2024: the standard value with all its digits, or the abridged one where the
  weight is an interval. kimiya's have three decimals at most (helium's and beryllium's four), which would give corundum 101.961 g/mol beside the
  101.9600768 of khanij's own oxide table.
- **Stand-ins are marked** `UPSTREAM(Ln)` in the source, to be replaced by the library's own:

| Mark | Stands in for | Where |
|---|---|---|
| L1 | erf and erfc: ganita has no correctly rounded ones; copied from pramana 2.0.2 by `scripts/vendor_pramana.py` | `src/special.cyr` |
| L2 | dravya's `Material` and `StressTensor`. dravya refuses a tensile strength below the yield strength; a rock's is far below its compressive strength, which khanij has as `yield_strength`, so a bridge must convert | `src/rock_mechanics.cyr` |
| L3 | badal's `AtmosphericState` | `src/weathering.cyr` |
| L4 | nothing that is copied: khanij sets 9.80665 m/s² in pravash's 2-D water preset, which has −9.81. pravash has 9.81 in three more places and no constant for it; one is asked for | `src/fluids.cyr`, without a mark |
| L5 | the Coulomb constant in the lattice energy, from CODATA 2022's ε₀; kimiya's is from 2018's. khanij's is not rounded, so it goes only when the truth case takes kimiya's rounded value. The same mark is on magnesite's three numbers, from Holland & Powell (1998): kimiya's row is NBS's of 1982, 16 kJ/mol from the experiments. Also asked of kimiya: the standard atomic weights with all their digits; a correction of the note that credits the 122 pm of Sn²⁺ to Shannon (1976), who writes that such a radius is not meaningful; and one source each for the rows of Na₂CO₃, NaHCO₃ and K₂O, whose energies do not agree with their entropies | `src/chemistry.cyr` |

## Consequences

- **Positive** — a program that classifies soils compiles no chemistry.
- **Negative** — `cyrius distlib --all` ends with status 1: it compiles each bundle alone, and a bridge's needs the core's.
  `cyrius distlib --check` ends with 0, and the two bridge examples build and run in the gates.
- **Neutral** — each stand-in is to be deleted once a release of its library has the thing; L5's
  constant also needs the truth case on the same value, and magnesite's row goes together with `OWN` in `scripts/oracle/cases_chemistry.py`.
