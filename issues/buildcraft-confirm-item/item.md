---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: confirm the item ids behind amq.ao (brick) and amq.P (glass) in the filler recipes

The Block field names are obfuscated; the recipe ids in filler_patterns.rs are inferred and unverified in game.

## Comments

### 2026-12-24T23:37:01Z · @conductor

Read in the Java 2026-12-24: amq.ao is brick (45) and amq.P is glass (20), counted from the block table's order; the six shapes match RECIPES.
