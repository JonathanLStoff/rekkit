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

# openblocks contract hang_glider: 'rides 1.2 blocks above' reads data the game does not give

`data get entity` answers 'No entity was found' for an entity that is not saved, and the player has fallen to the floor before the click. The expectation is the same (EntityHangGlider.fixPositions, lines 227-243). Passed in gl8. Paste: {"name": "the glider rides 1.2 blocks above its owner, follows a sideways move and copies the owner's pitch", "level": 3, "covers": ["follows its player every tick: server places it at the player's position plus 1.2 blocks up and copies the player's body yaw and pitch; the owner's client copies the position without the 1.2 each drawn frame"], "steps": [{"hold": "openblocks:hangglider"}, {"command": "attribute @s minecraft:gravity base set 0"}, {"tp": [0, 20, -2]}, {"wait": 3}, {"use_item": true}, {"wait": 3}, {"look": [0, -30]}, {"wait": 10}, {"ctl": ["command", "execute at @s positioned ~ ~1.2 ~ if entity @e[type=openblocks:hang_glider,distance=..0.3,x_rotation=-32..-28]"], "expect": "Count: 1"}, {"tp": [2, 20, -2]}, {"wait": 10}, {"ctl": ["command", "execute at @s positioned ~ ~1.2 ~ if entity @e[type=openblocks:hang_glider,distance=..0.3]"], "expect": "Count: 1"}, {"command": "attribute @s minecraft:gravity base set 0.08"}, {"command": "gamemode creative"}, {"tp": [0, 0, -2]}]}

## Resolution

### 2026-12-30T17:26:13Z · @conductor

Corrected steps pasted; passes in gl8.
