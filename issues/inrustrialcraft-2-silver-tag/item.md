---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
---

# inrustrialcraft_2: glass fibre cable recipe warns when no mod fills c:ingots/silver

## Description

Seen 12-30 in advanced_rustchines run am4e (advanced_rustchines + inrustrialcraft_2): 6 game-log lines 'recipes: ingredient has no placement candidates; recipe cannot be placed: "#c:ingots/silver"' from inrustrialcraft_2's recipe glass_fibre_cable_3.json. No loaded mod fills the tag, and the harness counts each line as an error in every run that loads inrustrialcraft_2 without a silver mod. Fix as rustbm did (policy section 28): give the recipe "neoforge:conditions": [{"type": "neoforge:not", "value": {"type": "neoforge:tag_empty", "tag": "c:ingots/silver"}}] so it loads only while the tag has members. Check the mod's other recipes on #c: tags of other mods for the same.
