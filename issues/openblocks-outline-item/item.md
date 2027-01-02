---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# openblocks outline: item dropper and block placer DO expose their inventory to pipes

features.json item_dropper attribute 'no energy, no fluid, no side config (this class does not expose its inventory to pipes; the inventory callback is the only hook)' is wrong. TileEntityItemDropper lines 87-90 (and TileEntityBlockPlacer lines 112-115) annotate getInventory() with @IncludeInterface IInventory and keep the default GenericInventory validity, so a hopper can insert stacks. Only the breaker refuses (its func_94041_b returns false, TileEntityBlockBreaker lines 27-31). The attribute should drop the pipe clause; the item dropper's hopper scenario (covers empty) asserts the Java.

## Resolution

### 2026-12-30T01:21:26Z · @conductor

Corrected in the features file: hoppers and pipes reach the slots (getInventory is an included IInventory).
