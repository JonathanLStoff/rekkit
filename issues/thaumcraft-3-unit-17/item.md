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

# thaumrust_3: unit test that each spawn switch removes only its own spawn

Config#initEntitySpawns:781-787. No agreed command or scenario step changes the config, so the attribute 'a config switch turns each of the two spawns off' cannot be proven in play. A test command or a harness step that sets an option would also do.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

In ticket tc3-unit-tests.
