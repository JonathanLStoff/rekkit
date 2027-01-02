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

# thaumrust_3: page keys for vanilla crafting recipes and structures

ResearchList.craftingRecipesForResearch also maps keys to ordinary crafting recipes (KNOWLEDGE, PHIAL, WAND, THAUMIUM_*), to display-only recipes (MARKERBLOCK, TABLE) and to structures (THAUMONOMICON, CRUCIBLE, ACTABLE, RESTABLE, INFBENCH, INFERNALFURNACE, NODEMAGNET; Config:810-961). RecipeBook holds only the three thaumrust_3 types, so thaumonomicon_recipes.rs has to resolve these itself.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of the ticket be1-gui-research-structures.
