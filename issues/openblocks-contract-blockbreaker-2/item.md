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

# openblocks.contract/blockbreaker.json: replace 'drops that do not fit stay in the world as item entities'

Only the way there: `insert` put all 1728 dirt into one slot, so 26 slots were free. The chest is now filled by its data, the player is a spectator (they picked the drop up), and the item is looked for at the plot. Paste: {"name": "drops that do not fit stay in the world as item entities", "level": 4, "covers": ["drops go into the inventory on the side opposite the target (one neighbour inventory); what does not fit stays in the world as item entities"], "steps": [{"command": "gamemode spectator @s"}, {"setblock": [0, 2, 0, "minecraft:chest"]}, {"ctl": ["command", "data merge block {x} {y} {z} {Items:[{Slot:0b,id:\"minecraft:dirt\",count:64},{Slot:1b,id:\"minecraft:dirt\",count:64},{Slot:2b,id:\"minecraft:dirt\",count:64},{Slot:3b,id:\"minecraft:dirt\",count:64},{Slot:4b,id:\"minecraft:dirt\",count:64},{Slot:5b,id:\"minecraft:dirt\",count:64},{Slot:6b,id:\"minecraft:dirt\",count:64},{Slot:7b,id:\"minecraft:dirt\",count:64},{Slot:8b,id:\"minecraft:dirt\",count:64},{Slot:9b,id:\"minecraft:dirt\",count:64},{Slot:10b,id:\"minecraft:dirt\",count:64},{Slot:11b,id:\"minecraft:dirt\",count:64},{Slot:12b,id:\"minecraft:dirt\",count:64},{Slot:13b,id:\"minecraft:dirt\",count:64},{Slot:14b,id:\"minecraft:dirt\",count:64},{Slot:15b,id:\"minecraft:dirt\",count:64},{Slot:16b,id:\"minecraft:dirt\",count:64},{Slot:17b,id:\"minecraft:dirt\",count:64},{Slot:18b,id:\"minecraft:dirt\",count:64},{Slot:19b,id:\"minecraft:dirt\",count:64},{Slot:20b,id:\"minecraft:dirt\",count:64},{Slot:21b,id:\"minecraft:dirt\",count:64},{Slot:22b,id:\"minecraft:dirt\",count:64},{Slot:23b,id:\"minecraft:dirt\",count:64},{Slot:24b,id:\"minecraft:dirt\",count:64},{Slot:25b,id:\"minecraft:dirt\",count:64},{Slot:26b,id:\"minecraft:dirt\",count:64}]}"], "at": [0, 2, 0]}, {"expect_container": [0, 2, 0, "minecraft:dirt", "==1728"]}, {"setblock": [0, 0, 0, "minecraft:stone"]}, {"setblock": [0, 1, 0, "openblocks:blockbreaker[facing=down]"]}, {"setblock": [1, 1, 0, "minecraft:redstone_block"]}, {"wait": 20}, {"expect_container": [0, 2, 0, "minecraft:cobblestone", "==0"]}, {"ctl": ["command", "execute positioned {x} {y} {z} if entity @e[type=item,distance=..3,nbt={Item:{id:\"minecraft:cobblestone\"}}]"], "at": [0, 0, 0], "expect": "passed"}, {"expect_block": [0, 0, 0, "air(?![a-z_])"]}]}

## Resolution

### 2026-12-30T09:31:34Z · @conductor

Chest really full now; passes (wa1).
