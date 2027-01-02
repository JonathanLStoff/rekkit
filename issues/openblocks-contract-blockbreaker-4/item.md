---
created: 2026-12-30
updated: 2026-12-30
type: feature
status: done
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks.contract/blockbreaker.json: add 'what a broken chest held goes behind too, and a furnace takes ore'

New: DropCapture.java:26-33 takes every item that appears in the cell; TileEntityBlockBreaker.java:129 passes the far side. Paste: {"name": "what a broken chest held goes behind too, and a furnace takes ore", "for": ["blockbreaker"], "level": 4, "covers": ["drops go into the inventory on the side opposite the target (one neighbour inventory); what does not fit stays in the world as item entities"], "steps": [{"setblock": [0, 0, 0, "minecraft:chest"]}, {"insert": [0, 0, 0, "minecraft:gold_ingot", 7]}, {"setblock": [0, 2, 0, "minecraft:chest"]}, {"setblock": [0, 1, 0, "openblocks:blockbreaker[facing=down]"]}, {"setblock": [1, 1, 0, "minecraft:redstone_block"]}, {"wait": 20}, {"expect_container": [0, 2, 0, "minecraft:gold_ingot", "==7"]}, {"expect_container": [0, 2, 0, "minecraft:chest", "==1"]}, {"expect_entity": ["minecraft:item", "==0"], "radius": 4}, {"setblock": [1, 1, 0, "minecraft:air"]}, {"setblock": [0, 2, 0, "minecraft:furnace"]}, {"setblock": [0, 0, 0, "minecraft:iron_ore"]}, {"setblock": [1, 1, 0, "minecraft:redstone_block"]}, {"wait": 10}, {"expect_container": [0, 2, 0, "minecraft:raw_iron", "==1"]}]}

## Resolution

### 2026-12-30T09:31:35Z · @conductor

Scenario added; passes (wa1).
