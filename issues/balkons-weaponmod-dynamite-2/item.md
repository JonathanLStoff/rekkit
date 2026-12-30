---
created: 2026-12-29
updated: 2026-12-29
type: task
status: open
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:other-dynamite
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-scaffold', '@balkons-weaponmod-melee-2', '@balkons-weaponmod-guns', '@balkons-weaponmod-dynamite', '@balkons-weaponmod-contracts-23', '@balkons-weaponmod-contracts-24', '@balkons-weaponmod-contracts-5', '@balkons-weaponmod-contracts-6', '@balkons-weaponmod-contracts-25', '@balkons-weaponmod-contracts-26']
---

# balkons_weaponmod: Dynamite in the hand, and the fire rod

Dynamite: lit and fuse on the player's stack, inventory_tick counts down with smoke, out at 5 ticks left with a fizz and nothing lost, throw_dynamite with the fuse left; out when it leaves the inventory; the countdown must not restart the hand's animation. Fire rod: 12 to 14 seconds of fire on a hit (players too), tip flame and smoke in the hand, not with the head in water. Done: the items' scenarios and the entity dynamite's pass.

Size: ~110k tokens.
Covers: dynamite, fire_rod
Read first: spec Dynamite in the hand, Fire rod, Dynamite entity, Item sounds
Java: WM_ItemDynamite#throwDynamite, WM_ItemFireRod#a
Files: mods/balkons_weaponmod/hooks/src/items/dynamite.rs, mods/balkons_weaponmod/hooks/src/items/fire_rod.rs
