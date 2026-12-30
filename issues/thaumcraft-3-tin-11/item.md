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

# thaumrust_3: tin, silver or lead without a nugget item has no transmutation recipe and no infernal furnace bonus

Rank 1, fairly sure. Java: any ingot of the metal is enough (Config:2903-2905 sets foundTin and adds the bonus; 1827-1837 adds the crucible recipes), and the nugget is Thaumcraft's own itemNugget. Ours: recipe/crucible/tin_nugget.json, silver_nugget.json and lead_nugget.json also need an item in c:nuggets/<metal>, and the bonus takes the first item of tags/item/<metal>_nuggets.json, which holds only that c: tag. In this repo inrustrialcraft_2 has c/tags/item/ingots/tin.json and no c/tags/item/nuggets/tin.json, so with only that mod beside Thaumcraft a player gets no tin nuggets from the crucible and no bonus nugget from tin, though tin counts as found (src/recipes/bonus.rs:47-49). To confirm first: that TRANSTIN still shows in the book then. Fix: a nugget of our own as the fallback, or hide the research too.

## Resolution

### 2026-12-29T08:22:55Z · @conductor

Taken up in a tc3-fix-* or tc3-recheck-* ticket.
