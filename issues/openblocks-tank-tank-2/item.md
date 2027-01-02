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

# openblocks tank and tank_item contracts: a broken tank needs a pickaxe

BlockTank is Material.field_151576_e (rock, BlockTank.java:31), so a bare hand drops nothing in the original. These steps hold a pickaxe but are NOT proven: the drop still fails in our port. Paste after the drop works: [{"name":"a full tank breaks into one item that keeps its fluid [b]","level":3,"covers":[],"for":["tank"],"steps":[{"setblock":[0,0,0,"openblocks:tank"]},{"ctl":["command","data merge block {x} {y} {z} {tank:{FluidName:xpjuice,Amount:16000,Capacity:16000}}"],"at":[0,0,0]},{"reload_chunk":true},{"wait":5},{"command":"gamemode survival"},{"wait":5},{"hold":"minecraft:diamond_pickaxe"},{"break":[0,0,0]},{"wait":20},{"expect_entity":["minecraft:item",">=1"],"radius":3},{"data":{"entity":"@e[type=item,limit=1,distance=..6]","path":"Item.components.\"minecraft:custom_data\".tank.Amount"},"save":"drop"},{"expect_value":"$drop == 16000"},{"command":"gamemode creative"}]},{"name":"a survival player breaks a filled tank: it drops the tank item with 4000 mB in its tag 'tank'","level":5,"covers":["a placed filled tank keeps its fluid; a broken one drops the same tank item with its fluid"],"steps":[{"setblock":[0,0,0,"openblocks:tank"]},{"ctl":["command","data merge block {x} {y} {z} {tank:{FluidName:\"xpjuice\",Amount:4000,Capacity:16000}}"],"at":[0,0,0]},{"command":"gamemode survival"},{"hold":"minecraft:diamond_pickaxe"},{"break":[0,0,0]},{"wait":30},{"expect_entity":["minecraft:item",">=1"],"radius":3},{"ctl":["command","data get entity @e[type=item,distance=..3,limit=1] Item"],"expect":"Amount\\W+4000(?![0-9])"},{"command":"gamemode creative"}]}]

## Resolution

### 2026-12-30T22:03:41Z · @conductor

Both break scenarios hold a pickaxe now; passed in xq1 (block) and xq0 (item).
