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

# contract cannon: "cannon fires the whole first stack of a neighbour chest every 20 ticks"

In the 21 ticks it waited (30 in the game) two shots fell, so the dirt was gone too. Exact ticks now; it also sees the 16 on one projectile and the dirt go 20 ticks later. What it expects is unchanged. Paste: {"name": "cannon fires the whole first stack of a neighbour chest every 20 ticks with redstone", "level": 4, "covers": ["every 20 game ticks while it has a redstone signal, takes the whole first stack of the first neighbour inventory (all six sides) that has one and fires it", "fires an EntityItemProjectile (entity_item_projectile) at block centre (+0.5, +0.5, +0.5) with pickup delay 20 and the motion from pitch, yaw and speed", "fire plays sound openblocks:cannon.activate (volume 0.2, pitch 1.0) at the block centre and sends 20 smoke particles (4 are large) to the client, sets the recoil timer to 0"], "area": [6, 60], "steps": [{"command": "tick freeze"}, {"setblock": [-1, 0, 0, "minecraft:chest"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with minecraft:cobblestone 16"], "at": [-1, 0, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.1 with minecraft:dirt 8"], "at": [-1, 0, 0]}, {"expect_container": [-1, 0, 0, "minecraft:cobblestone", "==16"]}, {"setblock": [1, 0, 0, "minecraft:redstone_block"]}, {"setblock": [0, 0, 0, "openblocks:cannon"]}, {"command": "tick step 20"}, {"wait": 5}, {"expect_container": [-1, 0, 0, "minecraft:cobblestone", "==0"]}, {"expect_container": [-1, 0, 0, "minecraft:dirt", "==8"]}, {"ctl": ["command", "data get entity @e[type=openblocks:entity_item_projectile,limit=1] \"horizon:attachments\".openblocks.projectile.value.Item"], "expect": "^(?=[\\s\\S]*minecraft:cobblestone\\W)(?=[\\s\\S]*count: 16(?![0-9]))"}, {"command": "tick step 20"}, {"wait": 5}, {"expect_container": [-1, 0, 0, "minecraft:dirt", "==0"]}, {"command": "tick unfreeze"}]}

## Resolution

### 2026-12-30T22:03:41Z · @conductor

The corrected steps with exact ticks are in the cannon contract word for word.
