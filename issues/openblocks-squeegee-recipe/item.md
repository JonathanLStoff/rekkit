---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks: squeegee recipe scenario uses the vanilla sponge

CHANGES WHAT IS EXPECTED. Config.java:755-756 uses OpenBlocks.Blocks.sponge, the mod's own; the contract's `java` text reads it as vanilla's. Played, passes. Paste: {"name": "squeegee is crafted from three of OpenBlocks' own sponges over two sticks (sss / ' w ' / ' w ': sponge in slots 0-2, sticks in 4 and 7)", "level": 4, "covers": ["crafted from sponge (or slime ball when no sponge is registered) and wooden rods (sss / ' w ' / ' w ')"], "steps": [{"setblock": [0, 0, 0, "minecraft:chest"]}, {"setblock": [0, 1, 0, "minecraft:crafter[orientation=down_north]"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with openblocks:sponge 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.1 with openblocks:sponge 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.2 with openblocks:sponge 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.4 with minecraft:stick 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.7 with minecraft:stick 1"], "at": [0, 1, 0]}, {"setblock": [1, 1, 0, "minecraft:redstone_block"]}, {"wait": 20}, {"expect_container": [0, 0, 0, "openblocks:squeegee", "==1"]}]}

## Resolution

### 2026-12-30T13:05:21Z · @conductor

Checked in Config 754-756: the mod's own sponge. Scenario and outline corrected; passes in pa1/pa2.
