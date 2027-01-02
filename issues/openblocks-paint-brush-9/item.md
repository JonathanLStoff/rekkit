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

# openblocks: paint brush scenario expects cobblestone from a bare hand

CHANGES WHAT IS EXPECTED. ItemPaintBrush.java:130-132 leaves breaking as it is, and a bare hand gets nothing from stone. Played, passes. Paste: {"name": "creative players are not charged; in survival a break with the brush breaks stone as a bare hand does: nothing drops [b]", "for": ["paint_brush"], "level": 3, "covers": ["creative players are not charged; breaking a block with the brush is as bare-handed"], "steps": [{"setblock": [0, 0, 0, "openblocks:canvas"]}, {"hold": "openblocks:paint_brush[custom_data={color:255}]"}, {"use": "openblocks:paint_brush[custom_data={color:255}]", "on": [0, 0, 0]}, {"wait": 2}, {"ctl": ["inventory"], "expect": "durability_left[^0-9]+24\\b"}, {"command": "gamemode survival"}, {"setblock": [0, 0, 0, "minecraft:stone"]}, {"hold": "openblocks:paint_brush[custom_data={color:255}]"}, {"break": [0, 0, 0]}, {"wait": 5}, {"expect_block": [0, 0, 0, "air(?![a-z_])"]}, {"expect_entity": ["minecraft:item", "==0"], "radius": 4}, {"expect_item": ["minecraft:cobblestone", "==0"]}, {"command": "gamemode creative"}]}

## Resolution

### 2026-12-30T13:05:20Z · @conductor

Checked in ItemPaintBrush: breaking is as with a bare hand, so stone drops nothing. Scenario renamed; passes in pa1/pa2.
