# Architecture Decision Records

Decisions about khanij: what we chose, the context, and the consequences we accept.

- **Filename**: `NNN-kebab-case-title.md`, zero-padded to three digits. Never renumber.
- **One decision per ADR.** A later decision gets a new ADR, and the old one's status becomes `Superseded by NNN`.
- **Status**: `Proposed` → `Accepted` → (optionally) `Superseded` or `Deprecated`. Start from [`template.md`](template.md).

| ADR | Title | Status |
|---|---|---|
| [001](001-cyrius-port.md) | Port to Cyrius: Rust 1.1.1 says what, accuracy says how much | Accepted |
| [002](002-truth-and-bits.md) | Two gates, the truth and the bits, under one limit | Accepted |
| [003](003-divergences.md) | The register of divergences: Rust 1.1.1, khanij 2.0.0 and 2.0.1 | Accepted; a row for each kind of difference |
| [004](004-bridges.md) | Two optional bridges, and what stands in for the libraries not yet ported | Accepted |

What is non-obvious about the code is in [`../architecture/`](../architecture/overview.md); how to do something is in
[`../guides/`](../guides/getting-started.md).
