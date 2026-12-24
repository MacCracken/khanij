# Khanij — Claude Code Instructions

## Project Identity

**Khanij** (Hindi/Sanskrit: खनिज — mineral) — Geology and mineralogy engine for AGNOS

- **Type**: Flat library (Cyrius), ported from the Rust crate 1.1.1 as 2.0.0
- **License**: GPL-3.0-only
- **Language**: Cyrius. The toolchain is pinned in `cyrius.cyml` `[package].cyrius`
- **Version**: `VERSION` is the source of truth; `cyrius.cyml` reads it
- **State**: what changes with each release (version, checks, dependencies) is in [`docs/development/state.md`](docs/development/state.md), not here
- **Functional spec**: the Rust crate in `rust-old/`. It says *what* the library has. It is read as text, never built by anything here

## Consumers

AGNOS science stack, kiran (game engine), joshua (simulation), any app needing geological/mineral data.

**Depends on**: the Cyrius standard library only, for the core. The bridges stand on kimiya (with hisab), pravash, dravya and
badal (with hisab), and are bundles of their own ([ADR 004](docs/adr/004-bridges.md)).

## Accuracy

The goal of this library is accuracy. These terms were set for the port and hold for new work:

- **Accuracy wins.** Where Rust 1.1.1 and the accurate result differ, the accurate one is right. Each conflict gets a row with both values in
  [ADR 003](docs/adr/003-divergences.md), and is brought to the user
- **Truth comes from exact mathematics and cited sources**, never from an implementation's output, neither Rust's nor khanij's own
- **One error limit for every function, never raised**: K = 16 ([ADR 002](docs/adr/002-truth-and-bits.md)). A function that misses it is repaired;
  it gets no exemption, and its case in `scripts/oracle/` is not bent to fit
- **Results are identical on every target.** Slower is acceptable
- **Models documented as simplified stay as they are.** A better one is a new function beside it, from the [roadmap](docs/development/roadmap.md)

## Commands

```sh
cyrius deps --features chemistry,fluids,mechanics,weather    # lib/, with the bridges' libraries
cyrius test                                # the suites
./scripts/bench-history.sh "label"         # the benches, with a history on this computer
bash scripts/gates.sh                      # everything CI runs; parts: files truth suites foreign last
```

### Cleanliness check

```sh
bash scripts/gates.sh files                # lock, tags, generated files, coverage, bundles, format, lint, comments, documents
cyrius vet dist/khanij.cyr                 # include dependencies
```

Both must be clean. The gates verify and never repair, so regenerate first:

```sh
cyrius distlib --all                       # dist/, after a change in src/. Ends with 1 because of the bridges (ADR 004)
python3 -I -B scripts/oracle/truth.py --probe tests/probe_core.cyr      # these two after a change in cases.py
python3 -I -B scripts/oracle/truth.py --golden tests/golden_core.cyr
```

For the bridge to kimiya, add `--cases cases_chemistry` and name `tests/probe_chemistry.cyr` and `tests/golden_chemistry.cyr`.

- Work is done when all of `bash scripts/gates.sh` passes, not only its first part
- After a change of the toolchain's pin in `cyrius.cyml`: `bash scripts/toolchain.sh --pin` writes the sum that CI holds the download to
- Run one `cyrius` build at a time in a checkout: builds share `lib/` and `build/`
- `cyrius lint` ends with 0 even when it warns, so read its output

## Development Process

### P(-1): Scaffold Hardening (before any new features)

0. Read roadmap, CHANGELOG, and open issues — know what was intended before auditing what was built
1. Test + benchmark sweep of existing code
2. Cleanliness check (above)
3. Get baseline benchmarks (`./scripts/bench-history.sh`)
4. Internal deep review — gaps, optimizations, security, logging/errors, docs
5. External research — domain completeness, missing capabilities, best practices, world-class accuracy
6. Cleanliness check — must be clean after review
7. Additional tests/benchmarks from findings
8. Post-review benchmarks — prove the wins
9. Repeat if heavy

### Work Loop / Working Loop (continuous)

1. Work phase — new features, roadmap items, bug fixes
2. Cleanliness check (above)
3. Test + benchmark additions for new code; a numerical function also gets its case in `scripts/oracle/cases.py`, written from the source and not
   from the code
4. Run benchmarks (`./scripts/bench-history.sh`)
5. Internal review — performance, memory, security, throughput, correctness
6. Cleanliness check — must be clean after review
7. Deeper tests/benchmarks from review observations
8. Run benchmarks again — prove the wins
9. If review heavy → return to step 5
10. Documentation — update CHANGELOG, roadmap, docs
11. Version check — `VERSION`, `dist/` (`./scripts/version-bump.sh X.Y.Z` sets both, and the tags in
    the guides), `CHANGELOG.md` and `state.md` (by hand) and the zugot recipe all in sync
12. Return to step 1

### Task Sizing

- **Low/Medium effort**: Batch freely — multiple items per work loop cycle
- **Large effort**: Small bites only — break into sub-tasks, verify each before moving to the next. Never batch large items together
- **If unsure**: Treat it as large. Smaller bites are always safer than overcommitting

### Refactoring

- Refactor when the code tells you to — duplication, unclear boundaries, performance bottlenecks
- Never refactor speculatively. Wait for the third instance before extracting an abstraction
- Refactoring is part of the work loop, not a separate phase. If a review (step 5) reveals structural issues, refactor before moving to step 6
- Every refactor must pass the same cleanliness + benchmark gates as new code

### Key Principles

- Never skip benchmarks
- Own the domain — khanij IS the geology/mineralogy vocabulary
- Enums are append-only `KHANIJ_*` integers, never renumbered (forward compatibility). A classifier with no class to give gives `KHANIJ_NONE`
- `#must_use` on all pure functions, and a comment on every function
- Every type of data goes to JSON and back (`src/json.cyr`), with a round-trip test (`tests/json_documents.cyr`)
- What needs another library is a bridge with its own bundle — consumers pull only what they need
- Library code never stops the program. What fails gives a `KHANIJ_ERR_*` code, with a NaN for a number; a failed allocation is a code too
- A question without an answer gets a code, a NaN or `KHANIJ_NONE`, never a plausible number, also where Rust documents one
  ([the rules](docs/adr/001-cyrius-port.md)). Every NaN that leaves a function is `F64_NAN`; every finite input is held to the limit (`--range`)
- Names: `khanij_*` functions, `Khanij*` structs, `KHANIJ_*` constants, `_khanij_*` for what is private; units in parameter names (`depth_m`)
- No `src/` file includes another; the order is `[lib] modules` in `cyrius.cyml`
- For the same bits everywhere, only ganita's correctly rounded functions (`_cr`, `ganita_f64_cbrt`), `f64_fma`, `f64_sqrt`, the exact `f64_fmod`,
  `f64_floor` and `f64_round`, and plain arithmetic

[CONTRIBUTING.md](CONTRIBUTING.md) has these for people from outside; keep the two in step.

## DO NOT

- **Do not commit or push** — the user handles all git operations
- **NEVER use `gh` CLI** — use `curl` to GitHub API only
- Do not add unnecessary dependencies
- Do not break backward compatibility without a major version bump
- Do not skip benchmarks before claiming performance improvements
- Do not raise the error limit, or exempt a function from it
- Do not edit `rust-old/`, or add Rust to the scripts and gates
- Do not edit by hand what is generated: `lib/` (`cyrius deps`), `dist/` (`cyrius distlib`), `src/special*.cyr` (`scripts/vendor_pramana.py`),
  `tests/{probe,golden}_{core,chemistry}.cyr` (`truth.py`)

## Documentation Structure

```
Root files (required):
  README.md, CHANGELOG.md, CLAUDE.md, CONTRIBUTING.md, SECURITY.md, CODE_OF_CONDUCT.md, LICENSE

docs/:
  architecture/overview.md — module map, how a number is computed, consumers
  development/roadmap.md — the open work by release, upstream, consumers
  development/state.md — live state, refreshed every release
  adr/NNN-title.md — architectural decision records; 003 is the register of conflicts with Rust
  audit/YYYY-MM-DD-audit.md — what an audit found, and what became of it
  guides/ — getting-started, bridges, migration-2.0
  examples/ — runnable programs, each with the output it must print
  benchmarks-rust-v-cyrius.md — both timed side by side
```

## CHANGELOG Format

Follow [Keep a Changelog](https://keepachangelog.com/). Performance claims MUST include benchmark numbers. Breaking changes get a **Breaking** section with migration guide.
