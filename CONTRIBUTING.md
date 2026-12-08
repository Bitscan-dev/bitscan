# Contributing to Bitscan

## Run locally

```bash
cargo run -- scan ./examples
cargo test
```

## Adding a rule

1. Open an issue describing the pattern and severity
2. Implement detection in `src/main.rs` (or a future `rules/` module)
3. Add a fixture under `examples/` that triggers the rule
4. Document the rule in the README table

## Wave issues

See ISSUES.md for Trivial / Medium / High ready-made tasks.
