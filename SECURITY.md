# Security Policy

## Supported Versions

| Version | Supported |
|---------|-----------|
| 2.x     | Yes, in its latest release |
| 1.x (Rust) | No: 1.1.1 is its final release |

## Reporting a Vulnerability

Please report security vulnerabilities through
[GitHub Security Advisories](https://github.com/MacCracken/khanij/security/advisories/new).

**Do not** open a public issue for security vulnerabilities.

Include:
- Description of the vulnerability
- Steps to reproduce
- Potential impact assessment

## Response Timeline

| Stage | Target |
|-------|--------|
| Acknowledgement | 48 hours |
| Initial assessment | 5 business days |
| Critical severity fix | 14 days |
| High severity fix | 30 days |
| Moderate/Low severity | Next scheduled release |

## Scope

This policy covers the khanij library, its bundles and its published API. Vulnerabilities in the vendored
libraries (the Cyrius standard library, hisab, kimiya, pravash, dravya and badal) should be reported to their maintainers; we will
track and update our dependency pins as fixes become available.

Security concerns for this library primarily involve:

- **Text from outside**: formulas and JSON documents that crash the parsers or make them read or write out of bounds
- **Denial of service**: Inputs that cause excessive computation or memory usage
- **Numerical overflow**: Calculations that produce incorrect results silently
- **Dependency vulnerabilities**: Issues in the vendored libraries in `lib/`
- **The build**: anything that lets someone else change what CI builds or releases

CI fuzzes the parsers, the numerical functions and three of the bridges with bounds checks and poisoned memory, checks every
vendored library in `lib/` against `cyrius.lock` and against the tags it came from, and holds the toolchain it downloads to a
sha256 in the repository. Only the job that publishes a release has a token that writes.

A pointer or a count that a program passes is trusted, unless a function's comment says that it refuses 0. Text from outside
belongs in `khanij_formula_parse` and `khanij_from_json`, which take any bytes.

## Disclosure

We follow coordinated disclosure. Reporters will be credited in the release
notes unless they prefer to remain anonymous.
