---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3 spec: bonus aspects of gear and potions merge to the larger amount

'Bonus aspects of gear' and the potion rule read as sums; getBonusTags:479-598 and getObjectTags:417-474 use merge, so Sharpness V on an iron sword gives Weapon 10, not 18.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
