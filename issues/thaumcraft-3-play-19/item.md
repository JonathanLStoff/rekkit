---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-8
---

# thaumrust_3: play the apprentice wand recipe in step 8 and check that the crafted wand holds 0 vis

The recipe result sets minecraft:custom_data vis to "0". check-mods validates the file, but it was not crafted in game; if the engine drops the component, the wand fills to 50 for free (Config:1582 crafts it with damage 50, empty).
