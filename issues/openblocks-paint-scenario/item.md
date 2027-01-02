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

# openblocks: paint can scenario expects an empty can to stay until the next click

CHANGES WHAT IS EXPECTED. TileEntityPaintCan.java:36-40 checks amount <= 0 after the dip in the same click, so the last dip already leaves the bucket; the contract's `use` text says 'at the next click' and is wrong too. A new brush has no damage in the reply, durability_left 24 instead. Played, passes. Paste: {"name": "paint brush takes the can's colour, the can loses a unit each time, and the click that takes the last one leaves a bucket", "for": ["paintcan", "paint_brush"], "level": 3, "covers": ["right click with a paint brush in hand, amount above 0: the brush takes the can's colour and resets its damage, the can loses one unit; at 0 the can becomes a bucket and goes"], "steps": [{"setblock": [0, 0, 0, "openblocks:paintcan[facing=north]"]}, {"ctl": ["command", "data merge block {x} {y} {z} {color:65280,amount:2}"], "at": [0, 0, 0]}, {"hold": "openblocks:paint_brush[damage=5]"}, {"use": "openblocks:paint_brush[damage=5]", "on": [0, 0, 0]}, {"wait": 2}, {"ctl": ["inventory"], "expect": "color[^0-9]+65280"}, {"ctl": ["inventory"], "expect": "durability_left[^0-9]+24\\b"}, {"expect_data": [0, 0, 0, "amount\\W+1(?![0-9])"]}, {"use": "openblocks:paint_brush[custom_data={color:65280}]", "on": [0, 0, 0]}, {"wait": 2}, {"expect_block": [0, 0, 0, "air(?![a-z_])"]}, {"ctl": ["command", "data get entity @e[type=item,limit=1,distance=..6] Item"], "expect": "minecraft:bucket"}, {"ctl": ["inventory"], "expect": "color[^0-9]+65280"}]}

## Resolution

### 2026-12-30T13:05:20Z · @conductor

Checked in TileEntityPaintCan 24-43: the last dip leaves the bucket in the same click. Scenario renamed, the player now walks onto the bucket; passes in pa5 and pa6.
