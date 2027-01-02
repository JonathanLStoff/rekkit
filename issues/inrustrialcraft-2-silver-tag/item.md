---
created: 2026-12-30
updated: 2027-01-02
type: bug
status: open
priority: high
epic: industrialcraft-2
labels:
- mod:inrustrialcraft_2
- ticket
- role:content-author
- step:4
- fix-first
---

# inrustrialcraft_2: glass fibre cable recipe warns when no mod fills c:ingots/silver

## Description

Seen 12-30 in advanced_rustchines run am4e (advanced_rustchines + inrustrialcraft_2): 6 game-log lines 'recipes: ingredient has no placement candidates; recipe cannot be placed: "#c:ingots/silver"' from inrustrialcraft_2's recipe glass_fibre_cable_3.json. No loaded mod fills the tag, and the harness counts each line as an error in every run that loads inrustrialcraft_2 without a silver mod. Fix as rustbm did (policy section 28): give the recipe "neoforge:conditions": [{"type": "neoforge:not", "value": {"type": "neoforge:tag_empty", "tag": "c:ingots/silver"}}] so it loads only while the tag has members. Check the mod's other recipes on #c: tags of other mods for the same.

## Comments

### 2027-01-02T16:08:39Z · @conductor

Seen again on 2027-01-02 in a run with inrustrialcraft_2 alone: the same line in the game log, and the run fails on it. Acceptance: that run's log no longer has the line, and with a mod that gives silver the recipe still loads.

### 2027-01-02T16:39:41Z · @conductor

Do this with core-materials-inrustrialcraft-2: once IC2 needs rekkit_materials, silver is always there and the recipe needs no condition.
