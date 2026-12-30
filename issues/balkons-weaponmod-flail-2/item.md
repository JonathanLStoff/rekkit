---
created: 2026-12-29
updated: 2026-12-29
type: task
status: open
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:other-flail
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-scaffold', '@balkons-weaponmod-melee-2', '@balkons-weaponmod-flail', '@balkons-weaponmod-contracts-17', '@balkons-weaponmod-contracts-18']
---

# balkons_weaponmod: Flail item

Right-click: swing, take the player's ball back, 1 durability, throw_flail. The property balkons_weaponmod:flail_out from is_out of the player who holds it, in the owner's and others' view. Done: the flails' scenarios pass and those of the entity flail.

Size: ~80k tokens.
Covers: flails, wooden_flail, stone_flail, iron_flail, diamond_flail, golden_flail
Read first: spec Flail item, Flail ball entity
Java: WM_ItemFlail#throwBall
Files: mods/balkons_weaponmod/hooks/src/items/flail.rs
