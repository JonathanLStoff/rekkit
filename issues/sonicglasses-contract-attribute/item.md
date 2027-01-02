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

# sonicglasses contract: the attribute about dungeon loot has no scenario

make contract-check asks for one. It can be tested: {"settings":{"loot.sonicGlasses":true}}, {"command":"reload"}, wait 60, spectator mode, 200 times {"ctl":["command","loot spawn {x} {y} {z} loot minecraft:chests/simple_dungeon"],"at":[0,1,0]}, then {"ctl":["command","execute if entity @e[type=item,distance=..12,nbt={Item:{id:\"openblocks:sonicglasses\"}}]"],"expect":"passed"}. It takes about two minutes.

## Resolution

### 2026-12-30T08:42:19Z · @conductor

Scenario "dungeon chests hold sonic glasses when loot.sonicGlasses is on" added; passes (ga1).
