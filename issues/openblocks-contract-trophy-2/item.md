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

# openblocks contract trophy.json: correct the steps of 'harvesting a chicken trophy after a click gives one trophy item back, with its kind and cooldown in NBT'

A rock block gives nothing without a pickaxe (BlockTrophy, Material.rock), and the steps break it with nothing fit in hand. Proved in run trophy-fix3. Paste: {"name": "harvesting a chicken trophy after a click gives one trophy item back, with its kind and cooldown in NBT", "steps": [{"setblock": [0, 0, 0, "openblocks:trophy[facing=north]"]}, {"ctl": ["command", "data merge block {x} {y} {z} {trophyIndex:1}"], "at": [0, 0, 0]}, {"wait": 3}, {"interact": [0, 0, 0]}, {"wait": 20}, {"hold": "minecraft:iron_pickaxe"}, {"command": "gamemode survival"}, {"wait": 5}, {"break": [0, 0, 0]}, {"tp": [0, 0, 0]}, {"wait": 30}, {"expect_item": ["openblocks:trophy", "==1"]}, {"ctl": ["command", "data get entity @s Inventory"], "at": [0, 0, 0], "expect": "entity\\W+Chicken"}, {"ctl": ["command", "data get entity @s Inventory"], "at": [0, 0, 0], "expect": "cooldown\\W+9[6-9]\\d\\d\\b"}]}

## Resolution

### 2026-12-30T10:30:11Z · @conductor

Steps pasted; passes (ta1).
