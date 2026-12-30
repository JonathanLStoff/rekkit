---
created: 2026-12-29
updated: 2026-12-29
type: task
status: open
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:other-melee
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-scaffold', '@balkons-weaponmod-settings', '@balkons-weaponmod-melee', '@balkons-weaponmod-contracts-25', '@balkons-weaponmod-contracts-26', '@balkons-weaponmod-contracts-11', '@balkons-weaponmod-contracts-12', '@balkons-weaponmod-contracts-9', '@balkons-weaponmod-contracts-10']
---

# balkons_weaponmod: Melee hits, wear, blocking and the halberd

The push and wear for every weapon of the mod, players as targets too (Q-O5: hurt_enemy does not hear those; try living_damage_post or on_left_click_entity first), wear on blocks that break at once, halberd stab mode on the stack: use_item switches it, item_attribute_modifier gives the damage, player_break_speed the speed, item_model_property the turned model. Check the namespace first in every hook. Done: the scenarios of the covered ids pass.

Size: ~150k tokens.
Covers: weapon_stats, battleaxes, halberds, wooden_battleaxe, stone_battleaxe, iron_battleaxe, diamond_battleaxe, golden_battleaxe, wooden_halberd, stone_halberd, iron_halberd, diamond_halberd, golden_halberd
Read first: spec Melee: hits, wear and blocking, Melee: mining, Halberd stab mode, Weapon knockback, Item questions
Java: WM_PhysHelper#knockBack
Files: mods/balkons_weaponmod/hooks/src/items/melee.rs
