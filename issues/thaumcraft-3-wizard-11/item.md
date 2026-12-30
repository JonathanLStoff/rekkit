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

# thaumrust_3: wizard_villager scenarios send {x} {y} {z} and a doubled distance= to the game

In target/e2e-only, 'execute positioned {x} {y} {z} run ...' in a 'command' step reaches the game unfilled, and 'distance=..40' gets a second 'distance=..32'. This breaks '160 wizards offer every trade', 'a new wizard stays one', 'four wizards' offers' and 'the wizard skin covers every biome's robe'. Test-smith or harness: the placeholders are filled in only for some steps.

## Resolution

### 2026-12-28T23:28:25Z · @conductor

Settled 2026-12-28: fixed in the code or the contract and replayed, or a duplicate of another open issue.
