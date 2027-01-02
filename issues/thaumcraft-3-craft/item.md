---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: craft in the crucible with the wand (glue/crucible_wand.rs is empty)

ItemWandCasting#onItemUseFirst:247-264, ThaumcraftCraftingManager#performCrucibleCrafting:138-156 and WandManager#refillCrucible:278-301 have no port yet. Use recipes::crucible_choice::craft, casting_wand::spend, notes::crucible_craft and experiment with research_items::find_or_write and put, then crucible::eject and crucible::spill(Some(left)). All crucible_alchemy scenarios and 'after a wand recipe the rest spills' need it. thaumcraft-3-crucible-9 names crucible_wand and may already be this ticket.

## Resolution

### 2026-12-28T16:02:43Z · @conductor

The same as another issue or ticket still open (tc3-entity-types, tc3-wire-4, tc3-content-loose-4, tc3-art-2, tc3-models-c, tc3-format, thaumcraft-3-hooks-7, contract-check-model, contract-check-reports).
