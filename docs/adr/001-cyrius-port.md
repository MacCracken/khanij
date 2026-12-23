# 001 — Port to Cyrius: Rust 1.1.1 says what, accuracy says how much

**Status**: Accepted; the rules on impossible input were made stricter in 2.0.1
**Date**: 2026-12-22, amended 2026-12-23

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
| `Result<T, KhanijError>`, `Option<T>` | `(code, value)`: `KHANIJ_OK` and the value, or a `KHANIJ_ERR_*` and a NaN (0 for a pointer or a count, `KHANIJ_NONE` for an enum). A NaN never comes with `KHANIJ_OK`, but for an element of an array or a field of a record that alone has no value, such as the mean grade above a cutoff with no ore; the function's comment says so. |
| `Option<&T>` | a pointer alone, 0 for none: `khanij_grid_get`, `khanij_column_layer_at_depth`, `khanij_soil_profile_horizon` |
| a struct returned by value | filled through a pointer, `out`, the last argument, and left as it was when the call refuses. A constructor, `khanij_*_init`, takes the struct first. The unit cells of the presets are returned as pointers, and the bridge to pravash returns pravash's structs by value |
| an enum | an `i64` named by `KHANIJ_*`; a classifier that has no class to give gives `KHANIJ_NONE` (−1) |
| `bool` | 1 or 0, and `KHANIJ_NONE` for a question without an answer. −1 is true in a bare `if`, so such an answer is compared with 1 |
| `serde` | `khanij_to_json` and `khanij_from_json`, which write and read 1.1.1's documents for every type of data. What could not be read back is refused. An error is a number and has no document |
| `tracing` behind `logging` | sakshi, compiled in by `-D KHANIJ_LOGGING` |

These rules decide the answers, also where 1.1.1 documents another one:

1. **A classifier, or a yes-or-no function, given a NaN or something impossible gives `KHANIJ_NONE`**: a negative size, rate, volume or share, a
   share above 100 %, a temperature below absolute zero. Rust's comparisons fell through to whatever class came last. A pH may be negative.
2. **An impossible input gives a NaN or a code, not a plausible number.** Two impossible signs do not cancel. A NaN refuses even where another
   argument would make it irrelevant. A clamp stays only where it is the model's own, on a possible input: a delivery ratio of at most 1, a dip of
   at most 80°.
3. **A true limit is an answer.** W(0) is infinite, and so is the alumina saturation of a rock without bases. An infinite argument gives the
   model's limit where it has one, with `KHANIJ_OK` from a function that has a code. 0/0, 0·∞ and ∞ − ∞ refuse. Two exceptions: dating refuses an
   infinite ratio, a fraction of 0 and a decay constant of 0 or ∞, since without a parent there is only a least age; and what is stored in a struct
   is finite, since JSON has no infinity.
4. **A decimal constant is that decimal.** 273.15 or 8.31446261815324 carries its low part where a difference or a quotient would show it.
5. **A constant whose source has been replaced takes the new one**, even where 1.1.1 documents the old.

2.0.0 kept every answer that Rust's documentation states. The maintainer settled those conflicts for 2.0.1: accuracy wins there too. The
[register](003-divergences.md) has all three values.

Names follow the house style: `khanij_*` functions, `Khanij*` types, `KHANIJ_*` constants, `_khanij_*` for what is private.

## Consequences

- **Positive** — every number the library gives has a stated distance from the exact one, and the same bits everywhere.
- **Negative** — it is slower than Rust, up to several hundred times where an angle in degrees or a boundary is worked out in double-double
  ([benchmarks](../benchmarks-rust-v-cyrius.md)). The API is new, so this is a major version.
- **Neutral** — a constant that a source gives to four digits is still known to four digits. The gate says how well the formula is computed, not
  how well the formula describes a rock.

## Alternatives considered

- **Reproduce Rust bit for bit.** Rejected by the terms above: by the first count, 43 of the 144 numerical functions of 1.1.1 miss the limit, most of them on
  ordinary inputs.
- **Compare against Rust within a tolerance.** Rejected: it would certify shared mistakes, and it needs a tolerance for each function.
