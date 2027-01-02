---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: thaumcraft-3-4
---

# thaumrust_3: outline says the crucible throws back items without aspects, the Java destroys them

TileCrucible#attemptSmelt:244-250 throws an item back only when ot == null, but ot comes from ThaumcraftCraftingManager#getBonusTags:479-598, which starts from new ObjectTags() and returns that through cullTags, so it is never null. The else branch runs: no aspects added, bubble sound, entity.x() removes the item. The outline attribute 'L3: throws back items that have no aspects' and the spec section 'Crucible block entity' describe the unreachable branch. Decide: correct both to 'uses up items without aspects', or keep the evident intent as a deliberate change and give this ticket back to replace the scenario 'an item without aspects is used up and adds nothing'.
