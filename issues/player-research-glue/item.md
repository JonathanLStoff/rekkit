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

# Player research: a glue function that says whether a player finished a research, on the server and the client

mods/thaumrust_3/hooks/src/glue/research.rs is empty and I found no use of tc::research::known::Known in the glue. RecipeBook::find_arcane needs is_complete(key) for the player, on the server for the result and on the client for the cost and the dim result. The research scenarios cannot pass without it.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

In the ticket be2-research-table.
