# Contributing to Khanij

Thank you for your interest. khanij is written in Cyrius; `cyrius.cyml` pins the version.

## Set up

1. Fork and clone the repository, and install the pinned [Cyrius](https://github.com/MacCracken/cyrius).
2. `cyrius deps --features chemistry,fluids,mechanics,weather`
3. `cyrius test`

The full check, `bash scripts/gates.sh`, also needs Python 3, MPFR, qemu-aarch64 and wine. Its parts can run alone: `files`, `truth`,
`suites`, `foreign`, `last`.

## Rules

- **Accuracy.** Every numerical function has a case in `scripts/oracle/cases.py`, its formula written from the source and not from the code. It
  passes the one limit, also with `--range`, or it is repaired. The limit does not change ([ADR 002](docs/adr/002-truth-and-bits.md)). Every
  other public function is called by a suite.
- **Sources.** A constant, a table or a formula names where it is from, or says that it is a typical figure. No value is taken from another
  program's output.
- **Refusals.** A question without an answer gets a `KHANIJ_ERR_*` with a NaN, a NaN, or `KHANIJ_NONE` ([the rules](docs/adr/001-cyrius-port.md)).
  Library code never stops the program, also when memory runs out.
- **Same bits.** Only ganita's correctly rounded functions (the `_cr` ones and `ganita_f64_cbrt`), `f64_fma`, `f64_sqrt`, the exact `f64_fmod`,
  `f64_floor` and `f64_round`, and plain arithmetic. A NaN is returned as `F64_NAN`.
- **Units** in names: `depth_m`, `temperature_k`, `pressure_pa`.
- `#must_use` on what only computes, a comment on every function, lines of at most 120 characters, `cyrius fmt`.
- A type of data has a row in `src/json.cyr` and a document in `tests/json_documents.cyr`.
- A result that changes gets a line in `CHANGELOG.md`; one that differs from Rust 1.1.1, a row in
  [ADR 003](docs/adr/003-divergences.md).

[Getting started](docs/guides/getting-started.md#work-on-it) has the commands for a new function.

A new toolchain is the pin in `cyrius.cyml`, then `bash scripts/toolchain.sh --pin`, which writes the sum that CI holds the download to.

## Issues

Open one on [GitHub](https://github.com/MacCracken/khanij/issues) with what you called, what you got, what you expected and from which
source, and `cyrius version`.

## License

By contributing, you agree that your contributions are licensed under GPL-3.0-only, as the project is.
