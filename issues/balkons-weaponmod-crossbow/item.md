---
created: 2026-12-29
updated: 2026-12-29
type: task
status: open
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:other-bows
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-scaffold', '@balkons-weaponmod-reloading', '@balkons-weaponmod-contracts-21', '@balkons-weaponmod-contracts-22', '@balkons-weaponmod-contracts-23', '@balkons-weaponmod-contracts-24', '@balkons-weaponmod-contracts', '@balkons-weaponmod-contracts-2']
---

# balkons_weaponmod: Crossbow and blowgun

Two more kinds of guns.rs: shoot_bolt with the aimed spread, shoot_dart with the drawn speed, their sounds, puff and view kick; creative shots cannot be picked up; a blowgun tap keeps the dart. The property balkons_weaponmod:loaded from the stack. Touch neither minecraft:crossbow nor its hooks. Done: the scenarios of the covered ids pass.

Size: ~110k tokens.
Covers: crossbow, crossbow_bolt, blowgun, poisonous_dart
Read first: spec Crossbow and blowgun, Reloading, Guns: musket, bayonet, blunderbuss, Item sounds
Java: WM_ItemBlowgun#fire
Files: mods/balkons_weaponmod/hooks/src/items/bows.rs
