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

# openblocks: canvas scenario "breaks into the painted block's drops" races with the player

The player picks the planks up after 10 ticks; it passed once and failed once. In spectator mode for the break; what it expects is the same. Played, passes. Paste: {"name": "painted canvas breaks into the painted block's drops", "for": ["canvas", "paint_brush"], "level": 4, "covers": ["harvest drops are the painted block's drops when the painted block is valid"], "steps": [{"setblock": [0, 0, 0, "minecraft:oak_planks"]}, {"hold": "openblocks:paint_brush[custom_data={color:16777215}]"}, {"use": "openblocks:paint_brush[custom_data={color:16777215}]", "on": [0, 0, 0]}, {"wait": 5}, {"command": "gamemode spectator"}, {"ctl": ["command", "setblock {x} {y} {z} minecraft:air destroy"], "at": [0, 0, 0]}, {"wait": 5}, {"expect_entity": ["minecraft:item", ">=1"], "radius": 3}, {"ctl": ["command", "data get entity @e[type=item,limit=1,distance=..6] Item"], "expect": "oak_planks"}, {"command": "gamemode creative"}]}

## Resolution

### 2026-12-30T13:05:20Z · @conductor

Break in spectator mode, search radius 6; passes in pa3.
