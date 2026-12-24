# 004 — Optional bridges, and what stands in for a library

**Status**: Accepted
**Date**: 2026-12-22, amended 2026-12-23

## Context

Rust 1.1.1 always depended on hisab, and by feature on kimiya, pravash, dravya, ushma and badal. In Cyrius a dependency's bundle becomes part
of every program that takes the library. When this was decided, hisab, kimiya, pravash and ushma had Cyrius releases, and dravya and badal
did not. So 2.0.0 had two bridges, ushma needing none (below), and 2.1.0 added those to dravya and badal.

## Decision

- **The core has no dependency but the standard library.** What Rust took from hisab and ushma is a few lines each, and is in the core with
  its own truth cases.
- **Four bridges, a bundle each**, named as Rust's features: `dist/khanij-chemistry.cyr` stands on kimiya (and hisab under it),
  `dist/khanij-fluids.cyr` on pravash, `dist/khanij-mechanics.cyr` on dravya and `dist/khanij-weather.cyr` on badal (and hisab under it). A
  program that wants one includes the library's bundle, khanij's, then the bridge.
- **A bridge is for the other library's types.** What plain numbers can say needs none: the caller passes them on. dravya has decided the same, and
  that the bridge between its materials and khanij's rocks is khanij's (its ADR 004): of two libraries at most one depends on the other.
- **The bridges to dravya and badal convert, and compute nothing**: a material, a stress and a state of the air, each way. khanij keeps its own
  three types, since the core uses them and needs no library.
- **A rock's tensile strength is both of dravya's strengths.** dravya refuses an ultimate strength below the yield strength, and asks for a brittle
  solid's tensile strength in both places. The compressive strength, which khanij has as `yield_strength`, does not cross; coming back it is an
  argument. Rust had the compressive strength as dravya's yield strength and a made-up figure above it as the tensile one
  ([ADR 003, part F](003-divergences.md#f-behaviour)).
- **No bridge to ushma.** Rust gave it plain numbers only, and those formulas are in the core. A rock as a `UsMaterial` comes by way of dravya,
  whose own bridge to ushma takes the conductivity and the specific heat that khanij has.
- **Molar masses are in the core**, on the CIAAW's table of 2024: the standard value with all its digits, or the abridged one where the
  weight is an interval. kimiya's have three decimals at most (helium's and beryllium's four), which would give corundum 101.961 g/mol beside the
  101.9600768 of khanij's own oxide table.
- **Stand-ins are marked** `UPSTREAM(Ln)` in the source, to be replaced by the library's own:

| Mark | Stands in for | Where |
|---|---|---|
| L1 | erf and erfc: ganita has no correctly rounded ones; copied from pramana 2.0.2 by `scripts/vendor_pramana.py` | `src/special.cyr` |
| L2, L3 | nothing any more: dravya's `Material` and `StressTensor`, and badal's `AtmosphericState`, until 2.1.0 had bridges to both | |
| L4 | nothing that is copied: khanij sets 9.80665 m/s² in pravash's 2-D water preset, which has −9.81. pravash has 9.81 in three more places and no constant for it; one is asked for | `src/fluids.cyr`, without a mark |
| L5 | the Coulomb constant in the lattice energy, from CODATA 2022's ε₀; kimiya's is from 2018's. khanij's is not rounded, so it goes only when the truth case takes kimiya's rounded value. The same mark is on khanij's own rows for 35 of kimiya's 76 substances, each from a later evaluation ([ADR 003, part E](003-divergences.md#e-the-bridge-to-kimiya)). Also asked of kimiya: the standard atomic weights with all their digits, and a correction of the note that credits the 122 pm of Sn²⁺ to Shannon (1976), who writes that such a radius is not meaningful | `src/chemistry.cyr` |

## Consequences

- **Positive** — a program that classifies soils compiles no chemistry.
- **Negative** — `cyrius distlib --all` ends with status 1: it compiles each bundle alone, and a bridge's needs the core's.
  `cyrius distlib --check` ends with 0, and an example of each bridge builds and runs in the gates.
- **Negative** — a program with dravya or badal has two types for one thing, and a call between them.
- **Neutral** — each stand-in is to be deleted once a release of its library has the thing; L5's
  constant also needs the truth case on the same value, and each of its 35 rows goes together with its line of `OWN` in
  `scripts/oracle/cases_chemistry.py`.
