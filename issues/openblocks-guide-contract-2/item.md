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

# openblocks guide contract: a guide needs a pickaxe to drop

What it expects changes: BlockGuide.java:134 is super(Material.rock), so a bare hand gets nothing. The mining half passed in gd8 and gd11 and the reload half in gd3; the two joined as below were not played as one. Paste: {"name": "guide keeps its sizes, mode and colour through a chunk reload and when mined with a pickaxe [b]", "level": 5, "covers": ["sizes, mode and colour survive a save, a chunk reload and a break (the dropped item keeps them)"], "steps": [{"setblock": [0, 1, 0, "openblocks:guide[facing=up,turn=0]"]}, {"ctl": ["command", "data merge block {x} {y} {z} {NegX:2,PosZ:5,Mode:2,Color:255}"], "at": [0, 1, 0]}, {"wait": 5}, {"reload_chunk": true}, {"expect_data": [0, 1, 0, "NegX\\W+2(?![0-9])"]}, {"expect_data": [0, 1, 0, "PosZ\\W+5(?![0-9])"]}, {"expect_data": [0, 1, 0, "Mode\\W+2(?![0-9])"]}, {"expect_data": [0, 1, 0, "Color\\W+255(?![0-9])"]}, {"command": "clear @s"}, {"hold": "minecraft:iron_pickaxe"}, {"command": "gamemode survival"}, {"look": [0, -2.58]}, {"wait": 5}, {"ctl": ["mouse", "left", "down"]}, {"wait": 60}, {"ctl": ["mouse", "left", "up"]}, {"expect_block": [0, 1, 0, "minecraft:air"]}, {"tp": [0, 1, 0]}, {"wait": 30}, {"expect_item": ["openblocks:guide", "==1"]}, {"ctl": ["command", "data get entity @s Inventory"], "expect": "PosZ\\W+5(?![0-9])"}, {"ctl": ["command", "data get entity @s Inventory"], "expect": "Color\\W+255(?![0-9])"}, {"command": "gamemode creative"}]}

## Resolution

### 2026-12-30T13:29:27Z · @conductor

Checked in BlockGuide 134 (Material.rock): needs a pickaxe. Scenario renamed; passes in gu4.
