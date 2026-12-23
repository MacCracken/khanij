# khanij — Current State

> Refreshed every release. `CLAUDE.md` has the process; this file has the state.

- **Version**: `VERSION` says 1.1.1, the last Rust release. The tree is 2.0.0, not yet released.
- **Toolchain**: Cyrius 6.7.24, pinned in `cyrius.cyml`.
- **Source**: 33 modules in `src/`, 280 public functions of Rust 1.1.1 all carried over. `rust-old/` is the crate, as text.
- **Dependencies**: the standard library. For the bridges: hisab 3.6.0, kimiya 2.0.3, pravash 2.0.1.

## What is checked

`bash scripts/gates.sh` runs all of it; its parts are the jobs of CI.

| | |
|---|---|
| Truth | 163 cases against 800-bit arithmetic, limit 16. Worst 2.9, on 223 533 rows of the core; 2.1 on the bridge to kimiya |
| Bits | the same rows byte for byte on x86_64, aarch64 (qemu) and Windows (wine) |
| Suites | 10, on the three targets, plain and with logging |
| Fuzzing | 40 000 formulas and documents; every numerical function on arbitrary bits |
| Register | the 69 rows of ADR 003 that a case covers, against the library |
| Documents | links, names, and the code in the guides |

qemu and wine are not an ARM board or a Windows machine: the library has not been run on either.

## Next

The [roadmap](roadmap.md): better models first, then what waits on dravya and badal.
