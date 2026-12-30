---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-5
closed: 2026-12-28
closed_by: conductor
---

# Ore and infused stone models name textures that do not exist (<block>_all)

models/block/cinnabar_ore.json, amber_bearing_stone.json and the six <element>_infused_stone.json name block/<block>_all, which has no file. Point them at block/cinnabar_ore, block/amber_bearing_stone, and block/infused_stone with block/infused_stone_overlay tinted per element. check-mods COMPLETE=1 does not report these.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Now part of tc3-models-c.
