---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: balkons-weaponmod-5
labels:
- key:other-content-rest
- mod:balkons_weaponmod
- role:content-author
- step:5
- ticket
blocked_by: ['@balkons-weaponmod-scaffold', '@balkons-weaponmod-melee', '@balkons-weaponmod-contracts-23', '@balkons-weaponmod-contracts-24', '@balkons-weaponmod-contracts-3', '@balkons-weaponmod-contracts-4', '@balkons-weaponmod-contracts-19', '@balkons-weaponmod-contracts-20', '@balkons-weaponmod-contracts-21', '@balkons-weaponmod-contracts-22', '@balkons-weaponmod-contracts', '@balkons-weaponmod-contracts-2', '@balkons-weaponmod-contracts-5', '@balkons-weaponmod-contracts-6', '@balkons-weaponmod-contracts-25', '@balkons-weaponmod-contracts-26']
closed: 2026-12-30
closed_by: conductor
---

# ferris_weaponry: Guns, ammunition and the other items: definitions, models, tab

The other 18 items and the creative tab with all 48 in 6.1's order. Musket, bayonet and blunderbuss 250 durability; crossbow and blowgun none; javelin stacks to 16. Crossbow model: crossbow_loaded while ferris_weaponry:loaded is on. Dynamite drawn turned round in the hand. blocks_attacks on the fire rod. Names from 6.1 ('Stock', 'Musket with Bayonet'). Done: contract-check OWNER=content-author clean for these ids.

Size: ~110k tokens.
Covers: javelin, musket, musket_bayonet, musket_barrel, musket_round, crossbow, crossbow_bolt, blowgun, poisonous_dart, dynamite, fire_rod, cannon, cannon_ball, blunderbuss, blunderbuss_shot, blunderbuss_barrel, training_dummy, gun_stock
Read first: spec 6.1 Items, 2.1 Weapon stats and melee hits, Guns: musket, bayonet, blunderbuss, Crossbow and blowgun
Files: mods/balkons_weaponmod/content/data/balkons_weaponmod/horizon/item, mods/balkons_weaponmod/content/data/balkons_weaponmod/horizon/creative_tab, mods/balkons_weaponmod/content/assets/balkons_weaponmod/items, mods/balkons_weaponmod/content/assets/balkons_weaponmod/models/item, mods/balkons_weaponmod/content/assets/balkons_weaponmod/lang/en_us.json

## Comments

### 2026-12-30T07:43:53Z · @content-author

[content-author] done: 18 items: definitions, models, item models, names, tab entries (the tab now has all 48 in 6.1's order). contract-check 18 -> 0; check-mods passes.
Files: mods/balkons_weaponmod/content/data/balkons_weaponmod/horizon/item/ (18), mods/balkons_weaponmod/content/data/balkons_weaponmod/horizon/creative_tab/balkons_weaponmod.json, mods/balkons_weaponmod/content/assets/balkons_weaponmod/items/ (18), mods/balkons_weaponmod/content/assets/balkons_weaponmod/models/item/ (19: 18 items and crossbow_loaded), mods/balkons_weaponmod/content/assets/balkons_weaponmod/lang/en_us.json
COUNTS: 0 blocks, 18 items, 0 recipes (not in this brief), 0 loot tables, 18 lang keys. CHECK: make contract-check and make check-mods MOD=ferris_weaponry pass. Not run in the game. MISSING: none; all 19 pictures exist. Durability and stack are read from the contracts and match the cross-check. musket_bayonet: 7 damage, wear 1 a hit, tool 1.5 on any block, 2 a block, no cobweb rule. fire_rod: wear 2 a hit, blocks_attacks as the battleaxes. Guns have no weapon or tool component (no wear by hits or mining). Weapons use the handheld model; ammunition, parts, dynamite, cannon and dummy are flat, as in the original. dynamite is turned half round in the first person only: the original does not mark it as held like a tool. crossbow switches to crossbow_loaded on the item model property ferris_weaponry:loaded, false until a hook answers it.

## Resolution

### 2026-12-30T07:43:53Z · @conductor

18 items: definitions, models, item models, names, tab entries (the tab now has all 48 in 6.1's order). contract-check 18 -> 0; check-mods passes.
