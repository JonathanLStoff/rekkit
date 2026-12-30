---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-5
labels:
- key:other-content-melee
- mod:balkons_weaponmod
- role:content-author
- step:5
- ticket
blocked_by: ['@balkons-weaponmod-scaffold', '@balkons-weaponmod-extract', '@balkons-weaponmod-contracts-7', '@balkons-weaponmod-contracts-8', '@balkons-weaponmod-contracts-9', '@balkons-weaponmod-contracts-10', '@balkons-weaponmod-contracts-11', '@balkons-weaponmod-contracts-12', '@balkons-weaponmod-contracts-13', '@balkons-weaponmod-contracts-14', '@balkons-weaponmod-contracts-15', '@balkons-weaponmod-contracts-16', '@balkons-weaponmod-contracts-17', '@balkons-weaponmod-contracts-18']
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Melee items: definitions, models, names

The 30 melee items, best from a small script: stack 1, durability, attack damage (total = the Damage column), the tool component (speeds, logs, cobweb, wear a block), the wear a hit, blocks_attacks on battleaxes. No enchantable component, no attack speed modifier, no sword tag. Held as a tool; the halberd turned round while its stab property is on, the flail with flail_out while its property is on (names: balkons_weaponmod:stabbing, balkons_weaponmod:flail_out). Names from 6.1. Done: contract-check OWNER=content-author clean for these ids.

Size: ~130k tokens.
Covers: wooden_spear, stone_spear, iron_spear, diamond_spear, golden_spear, wooden_halberd, stone_halberd, iron_halberd, diamond_halberd, golden_halberd, wooden_battleaxe, stone_battleaxe, iron_battleaxe, diamond_battleaxe, golden_battleaxe, wooden_warhammer, stone_warhammer, iron_warhammer, diamond_warhammer, golden_warhammer, wooden_knife, stone_knife, iron_knife, diamond_knife, golden_knife, wooden_flail, stone_flail, iron_flail, diamond_flail, golden_flail
Read first: spec 6.1 Items, 2.1 Weapon stats and melee hits, Melee: hits, wear and blocking, Melee: mining
Files: mods/balkons_weaponmod/content/data/balkons_weaponmod/horizon/item, mods/balkons_weaponmod/content/assets/balkons_weaponmod/items, mods/balkons_weaponmod/content/assets/balkons_weaponmod/models/item, mods/balkons_weaponmod/content/assets/balkons_weaponmod/lang/en_us.json

## Comments

### 2026-12-30T03:43:16Z · @content-author

[content-author] done: 30 melee items: definitions, models, item models, names, creative-tab entries. contract-check 51 -> 21, none left for these ids; check-mods passes.
Files: mods/balkons_weaponmod/content/data/balkons_weaponmod/horizon/item/ (30), mods/balkons_weaponmod/content/data/balkons_weaponmod/horizon/creative_tab/balkons_weaponmod.json, mods/balkons_weaponmod/content/assets/balkons_weaponmod/items/ (30), mods/balkons_weaponmod/content/assets/balkons_weaponmod/models/item/ (36: 30 items, 5 <material>_halberd_stabbing, flail_out), mods/balkons_weaponmod/content/assets/balkons_weaponmod/lang/en_us.json
COUNTS: 0 blocks, 30 items (5 each of spear, halberd, battleaxe, warhammer, knife, flail), 0 recipes, 0 loot tables, 31 lang keys. CHECK: make check-mods MOD=balkons_weaponmod pass. Not run in the game. MISSING: none. All durability, damage and stack values are read from the contracts and match the cross-check table; halberds 59/131/250/1561/32. The item components carry: durability, stack 1, attack damage (contract value less the player's 1), wear a hit (none on the flail), tool speeds (battleaxe 1.5, logs 3; knife and halberd 1.5, cobweb 15 and correct tool; warhammer 2/3/4/5/2; 2 wear a block; spear and flail have no tool component), blocks_attacks on battleaxes (half damage, every side, no delay, no wear). No enchantable, attack speed or sword tag. Models: handheld; flails and stabbing halberds use handheld_rod (turned round). Item model conditions balkons_weaponmod:stabbing and balkons_weaponmod:flail_out are false until a hook answers them. In the condition files on_false comes first because contract_check takes the first model as the icon. The generated creative tab was not in the ticket's file list; its title is the manifest's name.

## Resolution

### 2026-12-30T03:43:16Z · @conductor

30 melee items: definitions, models, item models, names, creative-tab entries. contract-check 51 -> 21, none left for these ids; check-mods passes.
