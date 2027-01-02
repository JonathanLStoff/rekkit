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

# thaumrust_3: check whether a 1.4.7 mineshaft chest draws 3 to 6 times, not 3 to 7

I remember ChestGenHooks giving 3, 7 with the upper bound excluded (3 + nextInt(4)), which is 3 to 6. The ticket's ranges for the other chests already leave the bound out (2, 7 is 2 to 6). I followed the ticket's 3 to 7; check it together with the dungeon weight.

## Resolution

### 2026-12-29T09:33:21Z · @conductor

tc3-fix-small
