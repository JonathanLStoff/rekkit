---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: play the new firebat experience scenario and the straw golem replanting scenario in the harness

firebat.json's 'a cow killed only by summoned firebats leaves experience, one killed by wild ones none' was only written, and harvest.rs now finds seeds by Host::item_block instead of a list, so straw_golem.json's 'with the intelligence core replants what it harvests' should be played again.

## Resolution

### 2026-12-29T20:10:53Z · @conductor

Played in the full run P and again in R on the new attribute rows: pass.
