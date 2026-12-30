---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# fleet: agent-gate and check-mods pass a hooks crate that does not compile

make agent-gate MOD=thaumrust_3 and make check-mods MOD=thaumrust_3 both passed while water.rs had a borrow error (E0502) that cargo clippy --manifest-path mods/thaumrust_3/hooks/Cargo.toml then reported.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
