---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:other-melee
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-scaffold', '@balkons-weaponmod-settings', '@balkons-weaponmod-melee', '@balkons-weaponmod-contracts-25', '@balkons-weaponmod-contracts-26', '@balkons-weaponmod-contracts-11', '@balkons-weaponmod-contracts-12', '@balkons-weaponmod-contracts-9', '@balkons-weaponmod-contracts-10']
closed: 2026-12-30
closed_by: conductor
---

# ferris_weaponry: Melee hits, wear, blocking and the halberd

The push and wear for every weapon of the mod, players as targets too (Q-O5: hurt_enemy does not hear those; try living_damage_post or on_left_click_entity first), wear on blocks that break at once, halberd stab mode on the stack: use_item switches it, item_attribute_modifier gives the damage, player_break_speed the speed, item_model_property the turned model. Check the namespace first in every hook. Done: the scenarios of the covered ids pass.

Size: ~150k tokens.
Covers: weapon_stats, battleaxes, halberds, wooden_battleaxe, stone_battleaxe, iron_battleaxe, diamond_battleaxe, golden_battleaxe, wooden_halberd, stone_halberd, iron_halberd, diamond_halberd, golden_halberd
Read first: spec Melee: hits, wear and blocking, Melee: mining, Halberd stab mode, Weapon knockback, Item questions
Java: WM_PhysHelper#knockBack
Files: mods/balkons_weaponmod/hooks/src/items/melee.rs

## Comments

### 2026-12-30T08:47:30Z · @hook-engineer

[hook-engineer] done: Melee hooks written and lint-clean, nothing played yet: the push for every weapon (mobs and players), wear on blocks that break at once, the halberd's stab mode kept on the stack (damage, push, mining speed, turned model), and the half-damage block for spears and knives when throwing is off. Hit wear, wear on ordinary blocks, the battleaxe block and the no-sweep rule were already in the item JSON.
Files: mods/balkons_weaponmod/hooks/src/items/melee.rs, mods/balkons_weaponmod/hooks/src/lib.rs
HOOKS. hurt_enemy (item part): sets a mob's motion to the domain's push(), after vanilla's own knockback. living_damage_post: notes a melee hit on a player (hurt_enemy does not hear those); server_tick then sets that player's motion, within a tick, so the sprint push does not add to it. break_block: block_wear() on blocks of hardness 0, survival only. use_item (halberds): switches the mode, custom_data key 'stabbing' on the stack. item_attribute_modifier: damage. player_break_speed: 1/1.5 while stabbing, both sides. item_model_property ferris_weaponry:stabbing. modify_default_components: gives spears and knives blocks_attacks when their can-throw setting is off. All numbers come from the domain's Weapon.
DECISIONS. The halberd click answers Consume, so no arm swing (the original is silent). Knockback resistance is ignored, as in the original. A fully blocked blow (shield) pushes nobody. The golden flail pushes by 0.2 on a direct hit (domain: 0 + 0.2 for gold).
LIMITS. can-throw-spear/can-throw-knife: the halving follows the value at world load, not a live config change. The wear on instant blocks is charged at break_block, before a later mod could cancel the break.
CHECKED. clippy, contract-check, check-mods pass. NOT RUN: agent-gate (named in the brief, not in the lead's list), any game run.
UNPROVEN, play first: halberds 'a stabbing halberd pushes less and mines slower, and is itself again after a click'; halberds 'switching one iron halberd leaves the other as it was'; iron_halberd 'wears 2 for each mined block' (torch); iron_halberd 'stabs for 10 after a right-click'; weapon_stats 'a battleaxe pushes farther than a spear and gold farther than iron'; knives 'with can-throw-knife off a raised knife halves a blow'. No scenario found for a hit on a player: it needs two players.

## Resolution

### 2026-12-30T08:47:30Z · @conductor

Melee hooks written and lint-clean, nothing played yet: the push for every weapon (mobs and players), wear on blocks that break at once, the halberd's stab mode kept on the stack (damage, push, mining
