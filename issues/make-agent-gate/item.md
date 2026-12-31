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

# make agent-gate and check-mods pass while the hooks crate does not compile

Both passed for thaumrust_3 while attack_wands.rs had error E0599; only cargo clippy/test on mods/thaumrust_3/hooks showed it. The gate should build the hooks crate.

## Resolution

### 2026-12-28T21:15:17Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
