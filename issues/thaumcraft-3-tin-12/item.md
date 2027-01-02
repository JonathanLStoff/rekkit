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

# thaumrust_3: tin, silver and lead without a nugget item get research but no crucible recipe and no furnace bonus

Java: Config:1827-1837 adds the crucible recipe when the metal's ingot is found and gives Thaumcraft's own nugget (itemNugget 2, 3, 4); Config:2905 gives the same nugget as the tin furnace bonus. Ours: recipe/crucible/tin_nugget.json:9-16 (silver and lead by the earlier agent's reading) also needs c:nuggets/<metal> to be filled, and the result and the bonus (smelting_bonus/bonuses.json:10-12) are the first item of tags/item/<metal>_nuggets.json, which holds only c:nuggets/<metal>. The research goes by the ingot tag alone (hooks/src/glue/research.rs:55-60, src/research/entries_a.rs:118). In this repo: inrustrialcraft_2 fills c:ingots/tin and has no c:nuggets/tin (its silver tag is empty); rustpower_2 and thermal_expansion ship nugget tags. A player with thaumrust_3 and inrustrialcraft_2 alone can research tin transmutation, but the crucible then makes nothing and the infernal furnace gives no bonus nugget for tin. The tag condition looks deliberate, so check the spec first: either thaumrust_3 has nuggets of its own as the original does, or the research is hidden too. Sure of both sources; not tried in the game.

## Resolution

### 2026-12-29T08:22:55Z · @conductor

Taken up in a tc3-fix-* or tc3-recheck-* ticket.
