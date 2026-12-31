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

# thaumrust_3: crucible glue must resolve a '#tag' recipe result

tin_nugget, silver_nugget and lead_nugget name '#thaumrust_3:<metal>_nuggets' as result id. Nothing in hooks/src crafts from the crucible recipes yet; when it does (and where the research book draws the output), take the tag's first item as first_of in hooks/src/glue/smelting_bonus.rs does. Parsed as a plain item id, these three give nothing.

## Resolution

### 2026-12-28T06:50:48Z · @conductor

In the text of the ticket that does it.
