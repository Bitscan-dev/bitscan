# Bitscan

**A fast security linter for Soroban smart contracts. Catch missing auth and unbounded agent spending before your users do.**

Most contract exploits are not clever. They are a forgotten `require_auth()`, an unbounded loop, or a spend path with no limits. Bitscan reads your Soroban source in milliseconds and flags exactly those patterns, with a file, a line and a fix.

It is built for a world where contracts are increasingly driven by autonomous AI agents, so it also checks whether token-moving contracts have spend caps, pause switches and allowlists.

## Why Bitscan

- **Seconds, not days.** A first-pass review you can run on every commit.
- **Agent-aware.** Checks token-moving contracts for agent-policy controls (caps, pause, allowlists).
- **CI-native.** JSON output and severity filters; a GitHub Action ships in the repo.
- **Zero setup.** One Rust binary. No config, no account, no network.

## Rules

| Rule | Severity | Catches |
|------|----------|---------|
| `missing-require-auth` | High | Public function takes an `Address` but never calls `require_auth()` |
| `no-agent-policy` | Warning | Contract moves tokens with no caps, pause or allowlist |
| `unwrap-or-expect` | Warning | `unwrap()`/`expect()` where a typed `contracterror` belongs |
| `persistent-storage` | Info | Persistent keys that need bounds and TTL management |
| `loop-detected` | Info | Loops that must stay bounded to fit Soroban's budget |
| `agent-policy-patterns` | Info | Positive signal: good agent controls detected |

## Install

```bash
git clone https://github.com/Devcyprian/bitscan
cd bitscan
cargo install --path .
```

## Use

```bash
bitscan scan ./contracts                     # human-readable
bitscan scan ./contracts --json              # for CI and tooling
bitscan scan ./contracts --min-severity high # only what blocks a merge
```

Try it on the bundled vulnerable example:

```
$ bitscan scan examples
HIGH [missing-require-auth] Public function `withdraw` accepts Address but no require_auth() found
    --> examples/vulnerable/lib.rs:10
    suggestion: Call address.require_auth() early in the function for every Address that should authorize the action.

WARN [no-agent-policy] Contract moves tokens but no obvious spend caps / pause / allowlist patterns found.
    --> examples/vulnerable/lib.rs

Summary: 1 high, 1 warning, 0 info
```

## GitHub Action

`.github/workflows/bitscan.yml` builds Bitscan and scans on every pull request. Copy it into your repo and point it at your contracts folder.

## Where it fits

Bitscan is a fast pattern-based first pass. It complements, and does not replace, deeper tools like Scout, fuzzing, formal verification and a human audit.

## Roadmap

- [ ] SARIF output for GitHub code scanning
- [ ] Ignore comments for accepted findings
- [ ] AST-based analysis (via `syn`) to cut false positives
- [ ] Rules for storage TTL bumps and arithmetic overflow
- [ ] Published binary releases

See [Issues](https://github.com/Devcyprian/bitscan/issues). New rule ideas and false-positive reports are very welcome.

## Related

- [Guardrail](https://github.com/Devcyprian/guardrail-contract): an on-chain policy vault for AI agents, and the reference for what Bitscan's agent-policy rules look for.

## License

MIT. See [LICENSE](./LICENSE).
