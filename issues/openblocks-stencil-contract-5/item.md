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

# openblocks stencil contract: corrected steps for 'a canvas breaks and drops the stencil on its covered side as an openbl'

'limit=1' may find the canvas's own item, and the player picks the stencil up first: the steps ask for the stencil and put the player in spectator. The expected behaviour is the same; it passed in the game with these steps. Paste: {"name": "a canvas breaks and drops the stencil on its covered side as an openblocks:stencil with the pattern as damage (pattern 2)", "level": 4, "covers": ["not crafted: the drawing table makes it, a canvas drops it, optional loot in two chests (stencilLoot, off by default)"], "steps": [{"setblock": [0, 1, 0, "openblocks:canvas"]}, {"hold": "openblocks:stencil[custom_model_data={floats:[2.0f]}]"}, {"use": "openblocks:stencil[custom_model_data={floats:[2.0f]}]", "on": [0, 1, 0]}, {"wait": 5}, {"command": "gamemode spectator @s"}, {"ctl": ["command", "setblock {x} {y} {z} minecraft:air destroy"], "at": [0, 1, 0]}, {"wait": 5}, {"expect_entity": ["minecraft:item", ">=1"], "radius": 3}, {"ctl": ["command", "data get entity @e[type=item,limit=1,distance=..6,nbt={Item:{id:\"openblocks:stencil\"}}] Item"], "expect": "^(?=[\\s\\S]*openblocks:stencil(?![a-z_]))(?=[\\s\\S]*floats[^0-9]+2(?![0-9]))"}]}

## Resolution

### 2026-12-30T15:28:10Z · @conductor

Steps pasted, what it expects is unchanged; passed in pq1 to pq4 on 2026-12-30.
