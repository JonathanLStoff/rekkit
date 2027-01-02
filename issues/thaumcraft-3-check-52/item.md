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

# thaumrust_3: check the 1.4.7 dungeon chest's list weight (121 or about 950) against Forge's ChestGenHooks

The ticket's 121 (weights of 10) looks like the 1.6 list. I remember Forge 1.4.7 as weights of 100 (saddle, iron, bread, wheat, gunpowder, string, bucket, cocoa), golden apple 1, redstone 050 (octal, 40), records 005 each, plus the enchanted book: about 850 to 950. That also fits Config giving the dungeon five times the weights of the other chests. If so, our items are 7 to 8% of the draws (about 0.6 stacks a chest), not 38% (about 3 stacks), and burial mounds and hilltop stones are too rich as well. I followed the ticket; both are from memory, so it needs the Forge 1.4.7 source. The fix is one number in inject/dungeon.json and one in tests/original_data.rs.

## Resolution

### 2026-12-29T09:33:21Z · @conductor

tc3-fix-small
