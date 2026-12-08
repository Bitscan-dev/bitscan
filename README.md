<div align="center">

# Bitscan

### A fast security linter for Soroban smart contracts

**Catch missing auth and unbounded agent spending before your users do.**

![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)
![Rust](https://img.shields.io/badge/Rust-stable-orange)
![Soroban](https://img.shields.io/badge/target-Soroban-7D00FF)
![CI](https://img.shields.io/badge/GitHub%20Action-included-2088FF)

</div>

---

## Table of contents

- [Why Bitscan](#why-bitscan)
- [Rules](#rules)
- [Install](#install)
- [Usage](#usage)
- [Example](#example)
- [Use it in CI](#use-it-in-ci)
- [How it works](#how-it-works)
- [Where it fits](#where-it-fits)
- [Roadmap](#roadmap)
- [Contributing](#contributing)

## Why Bitscan

Most smart contract losses are not clever exploits. They are a forgotten `require_auth()`, an `unwrap()` that panics in production, a loop that blows the resource budget, or a spend path with no limits. These are easy to miss in review and cheap to catch with a tool.

Bitscan reads your Soroban source in milliseconds and points at exactly those patterns, with a file, a line and a suggested fix.

It is also built for where Stellar is heading: contracts driven by **autonomous AI agents**. Bitscan checks whether contracts that move tokens have the controls an agent needs around it (spend caps, a pause switch, allowlists) and tells you when they are missing.

| | Manual review | Full audit | **Bitscan** |
|---|---|---|---|
| Time | Hours | Weeks | **Milliseconds** |
| Cost | Reviewer time | High | **Free** |
| Runs on every PR | Rarely | No | **Yes** |
| Agent-policy checks | Depends | Sometimes | **Built in** |

## Rules

| Rule | Severity | Catches | Why it matters |
|------|----------|---------|----------------|
| `missing-require-auth` | High | Public function takes an `Address` but never calls `require_auth()` | Anyone can act on behalf of that address |
| `no-agent-policy` | Warning | Contract moves tokens with no caps, pause or allowlist | An agent or stolen key can drain it in one call |
| `unwrap-or-expect` | Warning | `unwrap()` or `expect()` in contract code | Opaque panics instead of typed `contracterror`s |
| `persistent-storage` | Info | Persistent storage use | Keys must be bounded and TTLs managed |
| `loop-detected` | Info | Loops | Unbounded iteration can exceed Soroban's budget |
| `agent-policy-patterns` | Info | Caps, pause or allowlist detected | Positive signal for reviewers |

## Install

```bash
git clone https://github.com/Bitscan-dev/bitscan
cd bitscan
cargo install --path .
bitscan --help
```

## Usage

```bash
bitscan scan ./contracts                       # human-readable report
bitscan scan ./contracts --json                # machine-readable, for CI and tooling
bitscan scan ./contracts --min-severity high   # only findings that should block a merge
```

| Flag | Default | Meaning |
|------|---------|---------|
| `--json` | off | Print findings as a JSON array |
| `--min-severity` | `info` | Hide findings below `info`, `warning` or `high` |

## Example

Run it on the deliberately vulnerable contract that ships in `examples/`:

```
$ bitscan scan examples
HIGH [missing-require-auth] Public function `withdraw` accepts Address but no require_auth() found
    --> examples/vulnerable/lib.rs:10
    suggestion: Call address.require_auth() early in the function for every Address that should authorize the action.

WARN [no-agent-policy] Contract moves tokens but no obvious spend caps / pause / allowlist patterns found.
    --> examples/vulnerable/lib.rs
    suggestion: If this contract can be driven by an autonomous agent, consider adding per-tx and daily caps plus a guardian pause.

Summary: 1 high, 1 warning, 0 info
```

JSON output (first finding shown):

```json
[
  {
    "severity": "high",
    "rule": "missing-require-auth",
    "message": "Public function `withdraw` accepts Address but no require_auth() found in body window",
    "file": "examples/vulnerable/lib.rs",
    "line": 10,
    "suggestion": "Call address.require_auth() early in the function for every Address that should authorize the action."
  }
]
```

## Use it in CI

A ready-made workflow lives in [`.github/workflows/bitscan.yml`](./.github/workflows/bitscan.yml). It builds Bitscan and scans on every pull request. Copy it into your repository and point the scan at your contracts folder.

## How it works

```mermaid
flowchart LR
    S[".rs files"] --> W[walk the source tree]
    W --> R[run each rule]
    R --> F[findings: severity, rule, file, line, suggestion]
    F --> H[human report]
    F --> J[JSON]
```

Bitscan is a single Rust binary with no network access and no configuration. It walks the directory you give it, applies each rule to every `.rs` file, and prints each finding with its severity, location and a suggested fix.

## Where it fits

Bitscan is the fast first pass. It complements, and does not replace, deeper tools such as Scout, fuzzing, formal verification and a human audit. Run Bitscan on every commit; run the heavy tools before release.

## Roadmap

- [ ] SARIF output for GitHub code scanning
- [ ] Non-zero exit code on findings at or above a chosen severity
- [ ] Inline `// bitscan-ignore` comments
- [ ] AST-based analysis with `syn` to cut false positives
- [ ] Rules for TTL extension and unchecked arithmetic
- [ ] Skip test files by default
- [ ] Release binaries for Linux, macOS and Windows

## Contributing

New rules, false-positive reports and fixture contracts are all welcome. Start with an issue tagged `good first issue`, or read [CONTRIBUTING.md](./CONTRIBUTING.md). Run `cargo fmt` and `cargo build` before opening a PR.

## Related

- [Guardrail](https://github.com/Guardrail-protocol/guardrail-contract): an on-chain policy vault for AI agents on Stellar, and the reference for what Bitscan's agent-policy rules look for.

## License

MIT. See [LICENSE](./LICENSE).
