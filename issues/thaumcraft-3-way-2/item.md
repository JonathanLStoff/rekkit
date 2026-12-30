---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: a way to set a config option in a test (regeneration switches, regen_key)

No agreed test command or harness step changes the config, so 'with a switch on, a chunk without the current regen_key gets that step, once' has no proof in play. Add a command or a harness config preset, then have the test-smith write the real scenario.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
