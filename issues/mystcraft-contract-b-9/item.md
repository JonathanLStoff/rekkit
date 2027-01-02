---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:other_b1-contract_b-symbol-modifiers
- mod:mystcraft
- role:test-smith
- step:2
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contract B: symbol modifiers

Write the second contract for symbol_modifiers, independent of the first, covering the no-wrap cases and the colour, gradient and sunset kinds. Done: make contract-check clean for symbol_modifiers.

Size: ~60k tokens.
Covers: symbol_modifiers
Read first: spec 5. World generation & resources
Java: ModifierWest#registerLogic, ModifierSetting#registerLogic
Files: planning/mods/mystcraft.contract_b/symbol_modifiers.json

## Resolution

### 2026-12-31T20:44:30Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
