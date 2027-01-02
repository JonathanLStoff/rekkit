---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: thaumcraft-3-4
---

# thaumrust_3: the crucible swallows items without aspects, it does not throw them back

The outline ('throws back items that have no aspects') and the spec's Crucible block entity section follow the branch at TileCrucible:246-250, which needs a null list. ThaumcraftCraftingManager#getBonusTags starts from new ObjectTags() (480) and returns it through cullTags (597), never null, so the item is removed with the bubble sound and adds nothing. A person or the conductor should decide whether to keep the original's behaviour or its evident intention, then correct the outline, the spec and, if needed, the scenario.
