---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-5
labels:
- key:other-sprites
- mod:balkons_weaponmod
- role:asset-smith
- step:5
- ticket
blocked_by: ['@balkons-weaponmod-scaffold']
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Extract the item sprites

Make asset-map.json and cut the 48 item sprites out of gui/weaponmod/weapons.png (256x256, 16x16 each, index = row * 16 + column) of assets/tekkit/client/mods/WeaponMod.zip to textures/item/<id>.png, plus index 54 as crossbow_loaded and 96 as flail_out (one for all five materials). The entity textures are entities-textures' (after this one, same map file). The sprite fields of planning/mods/balkons_weaponmod.contract/ are written. Done: 50 files, each in asset-map.json.

Size: ~70k tokens.
Read first: spec 6.1 Items
Files: mods/balkons_weaponmod/asset-map.json, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item

## Comments

### 2026-12-29T23:02:17Z · @asset-smith

[asset-smith] done: 50 item sprites (16x16 RGBA) cut from gui/weaponmod/weapons.png: 48 items as textures/item/<id>.png, plus crossbow_loaded (index 54) and flail_out (index 96). All 50 are slices with origin original in asset-map.json. The archive has no sounds. Contact sheet looked at: every sprite fits its name.
Files: mods/balkons_weaponmod/asset-map.json, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/wooden_spear.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/stone_spear.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/iron_spear.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/diamond_spear.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/golden_spear.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/javelin.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/gun_stock.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/dynamite.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/fire_rod.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/training_dummy.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/wooden_halberd.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/stone_halberd.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/iron_halberd.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/diamond_halberd.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/golden_halberd.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/musket.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/musket_bayonet.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/musket_barrel.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/musket_round.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/wooden_battleaxe.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/stone_battleaxe.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/iron_battleaxe.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/diamond_battleaxe.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/golden_battleaxe.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/blunderbuss.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/blunderbuss_barrel.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/blunderbuss_shot.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/wooden_warhammer.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/stone_warhammer.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/iron_warhammer.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/diamond_warhammer.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/golden_warhammer.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/crossbow.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/crossbow_loaded.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/crossbow_bolt.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/wooden_knife.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/stone_knife.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/iron_knife.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/diamond_knife.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/golden_knife.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/blowgun.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/poisonous_dart.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/wooden_flail.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/stone_flail.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/iron_flail.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/diamond_flail.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/golden_flail.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/cannon.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/cannon_ball.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/item/flail_out.png
Checks: contract-check OWNER=asset-smith passes; check-mods passes; check-mods COMPLETE=1 (in the brief) and the full contract-check fail on missing content and scenarios (225 contract problems, shown ones are content-author's). Textures: balkons_weaponmod:item/<item id>; balkons_weaponmod:item/crossbow_loaded; balkons_weaponmod:item/flail_out, one plain stick shared by all five flails (its 'for' in the map is wooden_flail only because the field takes one item). Spears, javelin and fire_rod have the head at the TOP LEFT; halberds, battleaxes, warhammers, knives and flails point top right, so a stock handheld model holds the first group reversed: check the held transform against the Java. Entity textures were not extracted: the brief gives them to entities-textures. In the archive under item/weaponmod/: blowgun_dart, cannon, cannon_backup, cannon_ball, crossbow_bolt, dummy, dynamite, flail, knife, musket_bullet, spear (.png). Names there differ from item ids (musket_bullet = musket_round, blowgun_dart = poisonous_dart, dummy = training_dummy).

## Resolution

### 2026-12-29T23:02:17Z · @conductor

50 item sprites (16x16 RGBA) cut from gui/weaponmod/weapons.png: 48 items as textures/item/<id>.png, plus crossbow_loaded (index 54) and flail_out (index 96). All 50 are slices with origin original in
