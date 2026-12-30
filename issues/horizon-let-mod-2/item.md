---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: let a mod read which key a vanilla mapping (inventory) is bound to

The original closes the map with the inventory key (GuiResearchWindow:88). I found no host call that names a vanilla mapping's key, only key_mapping_matches for a mod's own, so the glue uses the default, E. A player who moved that key closes the map only with Escape, and E still closes it.
