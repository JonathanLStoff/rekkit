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

# thaumrust_3: clippy::precedence in src/flux_goo.rs:131 fails agent-gate

`at - REACH >> 4` and `at + REACH >> 4` need parentheses: (at - REACH) >> 4, (at + REACH) >> 4. With -D warnings the gate stops there for every ticket of the mod.

## Resolution

### 2026-12-28T21:15:17Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
