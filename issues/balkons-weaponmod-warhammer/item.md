---
created: 2026-12-29
updated: 2026-12-29
type: task
status: open
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:other-warhammer
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-scaffold', '@balkons-weaponmod-melee-2', '@balkons-weaponmod-dynamite', '@balkons-weaponmod-contracts-13', '@balkons-weaponmod-contracts-14']
---

# balkons_weaponmod: Warhammer smash

Hold as a bow (72000 ticks), release_using at 25 ticks or more, not in water: swing, blast.rs with no block damage around the player who made it (never hurt by it), 4 durability, then 600 ticks in which that player cannot raise any warhammer, kept per player on the server. Done: the warhammers' scenarios pass.

Size: ~100k tokens.
Covers: warhammers, wooden_warhammer, stone_warhammer, iron_warhammer, diamond_warhammer, golden_warhammer
Read first: spec Warhammer smash, Mod explosion, Melee: mining
Java: WM_ItemWarhammer#superSmash
Files: mods/balkons_weaponmod/hooks/src/items/warhammer.rs
