# 002 — Two gates, the truth and the bits, under one limit

**Status**: Accepted
**Date**: 2026-12-22

## Context

A single tolerance such as 1e-12 is too loose for a sum and impossible for sin near π, where half an ulp of the input moves the result by
more. A tolerance chosen for each function invites raising it whenever one fails.

## Decision

**The truth gate.** For a result whose exact value is T, the error may be at most

> K · (1 ulp of T + S), K = 16,

where S is what the inputs carry: the sum over the inputs of how far T moves when that input moves half an ulp, on the side where it moves
less. K was fixed before the first measurement, holds for every function, and is never raised. A function that misses it is repaired.
An integer result, such as a class, must be T, or T at an input moved half an ulp.

The exact values come from `scripts/oracle/cases.py` and `cases_chemistry.py`: each formula written again from its source and
evaluated in MPFR with 800 bits. No Rust and no Cyrius takes part. An infinity or a NaN must be one.

**The bits gate.** The same rows give the same bytes from an x86_64 ELF, an aarch64 ELF and an x86_64 PE. The library calls only correctly
rounded elementary functions (ganita's `_cr` tier), fused multiply-adds by name, and IEEE 754's five operations.

`tests/golden_core.cyr` keeps up to eight rows a case with their least and greatest allowed answers, so `cyrius test` checks the truth
without Python. A fuzzer gives every function arbitrary bits and checks that it returns, and that a code and a NaN go together.

## Consequences

- **Positive** — the worst figure, over 220,000 rows, is 2.9 of 16. A new function has no tolerance to argue about.
- **Negative** — the gate needs Python and MPFR, and formulas exist twice.
- **Neutral** — the ranges are physical and wide, not the whole of binary64. Widened by 150 decades at both ends, 16 of the 152 cases then written overflow or
  underflow on the way to a finite answer: a stress of 1e137 Pa, for one. No range in the tables is near that.

## Alternatives considered

- **K = 1, correct rounding everywhere.** It would mean interval arithmetic for formulas whose constants have three digits.
- **A relative tolerance of 1e-14.** It fails sound functions at their zeros, and passes a loss of 40 ulp elsewhere.
