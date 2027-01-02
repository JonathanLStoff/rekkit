---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks death.md: the original's dumps hold armour too

The outline says 36 main slots only. InventoryPlayer.getSizeInventory is 40 with armour (PlayerInventoryStore.java 77-88, 121-130); the port follows the Java.

## Resolution

### 2026-12-30T18:18:21Z · @conductor

Checked in PlayerInventoryStore.java 77-131 and 252-: size 40; outline corrected, the port follows the Java.
