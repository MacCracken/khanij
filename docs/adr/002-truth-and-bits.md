# 002 — Two gates, the truth and the bits, under one limit

**Status**: Accepted; since 2.0.1 it holds over all of binary64
**Date**: 2026-12-22, amended 2026-12-23

## Context

A single tolerance such as 1e-12 is too loose for a sum and impossible for sin near π, where half an ulp of the input moves the result by
more. A tolerance chosen for each function invites raising it whenever one fails.

## Decision

**The truth gate.** For a result whose exact value is T, the error may be at most

> K · (1 ulp of T + S), K = 16,

where S is what the inputs carry: the sum over the inputs of how far T moves when that input moves half an ulp, on the side where it moves
less. K was fixed before the first measurement, holds for every function, and is never raised. A function that misses it is repaired.
An integer result, such as a class, must be T, or T at an input moved half an ulp.

The exact values come from `scripts/oracle/cases.py` and `cases_chemistry.py`: each formula written again from its source and evaluated in MPFR with
800 bits, or 2400 for rows from all of binary64, whose sums cancel further. No Rust and no Cyrius takes part, but for one table: 41 of kimiya's 76
substances are taken as given, as the decimals that its source writes; khanij's own 35 are written, or worked out, from their sources. An infinity or a
NaN must be one.

The gate asks each case three kinds of question:

- **ordinary rows**, at least 300, from the range that the case states, or every value where there are fewer;
- **special rows**: a NaN, both infinities, 0 and the other sign in the place of each input. A NaN has one answer, a NaN or `KHANIJ_NONE`. For the
  rest the truth says the limit or the refusal;
- **`--range` rows**, from all of binary64, with half as many again that put several inputs at its ends at once. A finite answer must come out
  right for every finite input, so no step on the way may overflow or underflow: `mathx` carries numbers as m·2^e where one could.

**The bits gate.** The same rows give the same bytes from an x86_64 ELF, an aarch64 ELF and an x86_64 PE. The library calls only correctly
rounded elementary functions (ganita's `_cr` tier and its `ganita_f64_cbrt`), fused multiply-adds by name, IEEE 754's five operations, and the
exact `f64_fmod`, `f64_floor` and `f64_round`. The processors make NaNs of different sign, so every NaN that leaves a function is `F64_NAN` to the bit.

`tests/golden_core.cyr` keeps a few rows a case with their least and greatest allowed answers, so `cyrius test` checks the truth without
Python. `truth.py --cover` asks for a case or a suite for every public function. Fuzzers give every function of the core and of the bridge to
kimiya arbitrary bits, and check that it returns and that a code and a NaN go together. Another gives the bridges to dravya and badal materials,
stresses and air of arbitrary numbers: each goes over as it was, or is refused and changes nothing.

## Consequences

- **Positive** — the worst figure, over two million rows and a search that started from the worst of them, is 3.6 of 16. A new function has no
  tolerance to argue about, and none has an exemption.
- **Negative** — the gate needs Python and MPFR, and formulas exist twice. A function that holds over all of binary64 costs more code and time
  than one that holds where rocks are.
- **Neutral** — the limit bounds how well a formula is worked out. What a source's constant is worth is another matter, and the source's.

## Alternatives considered

- **K = 1, correct rounding everywhere.** It would mean interval arithmetic for formulas whose constants have three digits.
- **A relative tolerance of 1e-14.** It fails sound functions at their zeros, and passes a loss of 40 ulp elsewhere.
