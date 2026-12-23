# 001 — Port to Cyrius: Rust 1.1.1 says what, accuracy says how much

**Status**: Accepted
**Date**: 2026-12-22

## Context

khanij 1.1.1 is a Rust crate. AGNOS's science libraries are moving to Cyrius, and the maintainer set the terms of this port:

- The goal of the library is accuracy.
- The Rust crate says which features to carry over. Where its results and the accurate ones differ, accuracy wins.
- Truth comes from exact mathematics and cited sources, never from an implementation's output.
- One error limit holds for every function, and it is never raised ([ADR 002](002-truth-and-bits.md)).
- Models that are documented as simplified are ported as they are, and better ones are listed for later
  ([roadmap](../development/roadmap.md)).
- Slower is acceptable. Results are identical on every target.
- Each conflict is brought to the maintainer with both values ([ADR 003](003-divergences.md)).

## Decision

Every public item of Rust 1.1.1 has a counterpart. `rust-old/` keeps the crate as text; nothing in this repository compiles or runs it.
What Cyrius has no equal for is settled by these rules:

| Rust | khanij in Cyrius |
|---|---|
| `Result<T, KhanijError>`, `Option<T>` | `(code, value)`: `KHANIJ_OK` and the value, or a `KHANIJ_ERR_*` and a NaN (0 for a pointer or a count). A NaN never comes with `KHANIJ_OK`. |
| a struct returned by value | filled through a pointer, `out`, the last argument; left as it was when the call refuses |
| an enum | an `i64` named by `KHANIJ_*`; a classifier that has no class to give gives `KHANIJ_NONE` (−1) |
| `serde` | `khanij_to_json` and `khanij_from_json`, which write and read 1.1.1's documents |
| `tracing` behind `logging` | sakshi, compiled in by `-D KHANIJ_LOGGING` |

Three rules decide answers that 1.1.1 did not document:

1. **A classifier given a NaN, or a negative size, rate, volume or share, gives `KHANIJ_NONE`.** Rust's comparisons fell through to whatever
   class came last. A pH may be negative.
2. **An impossible input gives a NaN, not a plausible number.** Where Rust's documentation states an answer, that answer stays.
3. **A decimal constant is that decimal.** 273.15 or 8.31446261815324 carries its low part where a difference or a quotient would show it.

Names follow the house style: `khanij_*` functions, `Khanij*` types, `KHANIJ_*` constants, `_khanij_*` for what is private.

## Consequences

- **Positive** — every number the library gives has a stated distance from the exact one, and the same bits everywhere.
- **Negative** — it is slower than Rust, up to several hundred times where an angle in degrees or a boundary is worked out in double-double
  ([benchmarks](../benchmarks-rust-v-cyrius.md)). The API is new, so this is a major version.
- **Neutral** — a constant that a source gives to four digits is still known to four digits. The gate says how well the formula is computed, not
  how well the formula describes a rock.

## Alternatives considered

- **Reproduce Rust bit for bit.** Rejected by the terms above: 43 of the 144 numerical functions of 1.1.1 miss the limit, most of them on
  ordinary inputs.
- **Compare against Rust within a tolerance.** Rejected: it would certify shared mistakes, and it needs a tolerance for each function.
