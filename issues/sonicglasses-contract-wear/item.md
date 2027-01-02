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

# sonicglasses contract: the wear scenario hits with a kind of damage that armour does not take

`damage @s 4 minecraft:generic` goes past armour, so nothing wears. With a mob's hit of 4 the glasses lose 1; the expected text is now exactly 1 instead of any number (ItemSonicGlasses.java:23, iron armour: damage / 4). Paste: {"name":"worn sonic glasses give two armour points, sit in the helmet slot and take wear","level":2,"covers":["worn, it takes wear as an iron helmet (165 uses) and gives 2 armour points"],"steps":[{"command":"item replace entity @s armor.head with minecraft:air"},{"wait":5},{"give":"openblocks:sonicglasses"},{"ctl":["inventory"],"expect":"max_damage[^a-z]+165\\b"},{"save":"bare_armor","attribute":"minecraft:armor"},{"equip":"openblocks:sonicglasses","slot":"head"},{"wait":5},{"save":"worn_armor","attribute":"minecraft:armor"},{"expect_value":"$worn_armor == $bare_armor + 2"},{"ctl":["command","data get entity @s equipment.head"],"expect":"sonicglasses"},{"damage":4,"type":"minecraft:mob_attack"},{"wait":5},{"ctl":["command","data get entity @s equipment.head"],"expect":"damage[^0-9]+1(?![0-9])"}]}

## Resolution

### 2026-12-30T08:42:19Z · @conductor

Corrected steps pasted (a mob's hit, exactly 1 wear); passes (ga1).
