---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: deferred
priority: normal
epic: thaumcraft-3
---

# thaumrust_3: a shift-click into the advanced stone golem should put the whole stack in one slot

ContainerGolemStoneAdvanced#b:66 calls the vanilla merge without the stack limit, and InventoryMob#a(int,ur):136-139 does not cut the stack, so 4 cobblestone should go into one slot; ours puts one in each of four slots. The vanilla merge (rq#a, 1.4.7) is not in the decompiled folder, so this is from memory of it: confirm first. Needs the horizon hook above.

## Comments

### 2026-12-29T05:20:19Z · @conductor

Deferred: rare, and it needs the engine hook in horizon-menu-quick-2.
