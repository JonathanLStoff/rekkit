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

# thaumrust_3: the spec gives the arcane door a resistance of 999

planning/mods/thaumrust_3.md, section "Arcane Door block entity", per the report of tc3-review-blocks (not reread here). BlockArcaneDoor:19 is setResistance(999), which is 599.4; the content now has 599.4.

## Resolution

### 2026-12-28T22:55:59Z · @conductor

Taken into the contract, or noted.
