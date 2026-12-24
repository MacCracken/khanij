# khanij — Current State

> Refreshed every release. `CLAUDE.md` has the process; this file has the state.

- **Version**: 2.0.2, which gives the bridge to kimiya its own numbers for 35 of 76 substances. 2.0.0 was the port to Cyrius; 1.1.1 was the last Rust
  release.
- **Toolchain**: Cyrius 6.7.24, pinned in `cyrius.cyml`.
- **Source**: 33 modules in `src/`, 299 public functions; all 280 of Rust 1.1.1 are carried over. `rust-old/` is the crate, as text.
- **Dependencies**: the standard library. For the bridges: hisab 3.6.0, kimiya 2.0.3, pravash 2.0.1.
- **Last audit**: [2026-12-23](../audit/2026-12-23-audit.md), of 2.0.0.

## What is checked

`bash scripts/gates.sh` runs all of it; its parts are the jobs of CI.

| | |
|---|---|
| Truth | 246 cases against arithmetic of 800 bits, and 2400 for the rows from all of binary64, limit 16. A run of the gate has 2.1 at worst, on ordinary inputs, special ones and all of binary64; 3.6 is the worst that a search found |
| Bits | the same rows byte for byte on x86_64, aarch64 (qemu) and Windows (wine) |
| Suites | 20 with 11,404 checks, on the three targets; all of them again with logging on x86_64 (the logging suite always has it) |
| Coverage | every public function has a truth case or a suite that calls it |
| Fuzzing | formulas, documents, every numerical function and the bridge to kimiya on arbitrary bits; bounds checked, memory poisoned |
| Register | the values of sections A, B and E of ADR 003, against the library and the exact values |
| Documents | links, names, versions, and the code in the guides with what it prints |

qemu and wine are not an ARM board or a Windows machine: the library has not been run on either.

## Next

The [roadmap](roadmap.md): better models first, then bridges to dravya and badal, which have Cyrius releases now.
