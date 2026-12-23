# Security Policy

## Supported Versions

| Version | Supported |
|---------|-----------|
| 2.0.x   | Yes       |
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

This policy covers the khanij library, its bundles and its published API. Vulnerabilities in
upstream dependencies should be reported to the respective maintainers; we will
track and update our dependency pins as fixes become available.

Security concerns for this library primarily involve:

- **Text from outside**: formulas and JSON documents that crash the parsers or make them read or write out of bounds
- **Denial of service**: Inputs that cause excessive computation or memory usage
- **Numerical overflow**: Calculations that produce incorrect results silently
- **Dependency vulnerabilities**: Issues in upstream crates

CI fuzzes both parsers with bounds checks and poisoned memory, and checks every
vendored library in `lib/` against `cyrius.lock`.

## Disclosure

We follow coordinated disclosure. Reporters will be credited in the release
notes unless they prefer to remain anonymous.
