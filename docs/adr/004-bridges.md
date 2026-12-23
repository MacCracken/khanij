# 004 — Two optional bridges, and what stands in for the libraries not yet ported

**Status**: Accepted
**Date**: 2026-12-22

## Context

Rust 1.1.1 always depended on hisab, and by feature on kimiya, pravash, dravya, ushma and badal. In Cyrius a dependency's bundle becomes part
of every program that takes the library. kimiya, hisab and pravash have Cyrius releases; dravya, ushma and badal do not.

## Decision

- **The core has no dependency but the standard library.** What Rust took from hisab and ushma is a few lines each, and is in the core with
  its own truth cases.
- **Two bridges, a bundle each.** `dist/khanij-chemistry.cyr` stands on kimiya (and hisab under it), `dist/khanij-fluids.cyr` on pravash. A
  program that wants one includes the library's bundle, khanij's, then the bridge.
- **Molar masses are in the core**, on the CIAAW's table of 2024 in full. kimiya's weights are rounded to five digits, which would give
  corundum 101.961 g/mol beside the 101.9600768 of khanij's own oxide table.
- **Stand-ins are marked** `UPSTREAM(Ln)` in the source, to be replaced when the library has a release. L4 and L5 are requests to the
  libraries, with nothing here to replace:

| Mark | Stands in for | Where |
|---|---|---|
| L1 | erf and erfc: ganita has no correctly rounded ones; copied from pramana 2.0.2 by `scripts/vendor_pramana.py` | `src/special.cyr` |
| L2 | dravya's `Material` and `StressTensor` | `src/rock_mechanics.cyr` |
| L3 | badal's `AtmosphericState` | `src/weathering.cyr` |
| L4 | nothing: pravash's 2-D water preset, which the bridge starts from, has a gravity of −9.81 m/s² where khanij's is 9.80665 | `src/fluids.cyr` |
| L5 | nothing: kimiya's atomic weights have five digits, chlorine's 35.453 is no longer the CIAAW's 35.45, and its Coulomb constant, in the lattice energy, is CODATA 2018's | `src/chemistry.cyr` |

## Consequences

- **Positive** — a program that classifies soils compiles no chemistry.
- **Negative** — `cyrius distlib --all` ends with status 1: it compiles each bundle alone, and a bridge's needs the core's.
  `cyrius distlib --check` ends with 0, and the two bridge examples build and run in the gates.
- **Neutral** — each stand-in is to be deleted once its library is released.
