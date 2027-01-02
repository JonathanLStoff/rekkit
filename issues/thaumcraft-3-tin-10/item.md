---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the tin, silver and lead transmutation pages show no result

MAJOR. Owner role: hook-engineer. mods/thaumrust_3/hooks/src/glue/blocks/thaumonomicon_pages.rs, recipe_stack (about line 371), called from crucible_page (about line 328). The results of crucible/tin_nugget.json, silver_nugget.json and lead_nugget.json are tags ('#thaumrust_3:tin_nuggets'). recipe_stack parses that as an item id, gets None, and the page draws neither the nuggets (3) nor their tooltip. Java: GuiResearchRecipe#drawCruciblePage:768-838 always draws rc.recipeOutput with its count. Fix: resolve a '#tag' to its first item, as result() in hooks/src/glue/crucible_wand.rs:49-60 does; share that function so page and crucible show the same nugget. Test: a tag result gives a stack of 3; the three pages have a result when the metal is there.

## Resolution

### 2026-12-28T21:32:56Z · @conductor

Contract corrected / in tc3-book-result.
