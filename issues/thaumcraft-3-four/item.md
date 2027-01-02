---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: four wizard_villager scenarios send {x} {y} {z} to the game unreplaced

planning/mods/thaumrust_3.contract/wizard_villager.json, e.g. line 700: 'execute positioned {x} {y} {z} run summon' reaches the game as written and is refused, so no wizard is summoned. Affects '160 wizards...', 'a new wizard stays one...', 'four wizards' offers...' and 'the wizard skin covers...'. The reload one also has distance twice in one selector. For the test-smith: the contract is not ours to edit.

## Resolution

### 2026-12-28T23:28:24Z · @conductor

Settled 2026-12-28: fixed in the code or the contract and replayed, or a duplicate of another open issue.
