# Suggested GitHub Issues for Bitscan

---

### [Trivial] Add --version flag consistency and help text polish
**Acceptance**
- `bitscan --help` and `bitscan version` look clean and mention Soroban.

---

### [Trivial] Add example output to README
**Acceptance**
- README shows a short sample of human-readable scan output.

---

### [Medium] Add SARIF output option for GitHub code scanning
**Acceptance**
- `bitscan scan . --sarif findings.sarif` produces valid SARIF 2.1.0.

---

### [Medium] Improve require_auth detection (look for require_auth on the specific Address variable)
**Acceptance**
- Reduce false positives when a different Address is authenticated.

---

### [Medium] Detect missing auth on functions that call token.transfer
**Acceptance**
- New rule: if a public function calls token transfer and does not require_auth on an obvious authority, flag it.

---

### [High] Add a Guardrail-specific rule pack
**Acceptance**
- When scanning a contract that looks like a policy vault, check for presence of per-tx cap, daily cap, and pause. Report missing pieces as warnings.

---

### [Trivial] Add GitHub Action example workflow
**Acceptance**
- `.github/workflows/bitscan.yml` that runs on pull requests and comments or uploads results.

---

### [Medium] Config file support (.bitscan.toml) to enable/disable rules
**Acceptance**
- Users can turn individual rules on/off.
