---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-5
labels:
- key:items-sprites
- mod:gravrust_gun
- role:asset-smith
- step:5
- ticket
blocked_by: ['@gravity-gun-contract-3', '@gravity-gun-contract-4', '@gravity-gun-contract-5', '@gravity-gun-contract-6', '@gravity-gun-contracts-3', '@gravity-gun-contracts-4']
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Gun sprites and simple model textures

From assets/direwolf20/mods/GravityGun1.4.7v2.zip: slice gravigun/items.png#0 to item/gravrust_gun.png and #1 to item/supercharged_gravity_gun.png (16x16), and copy gravigun/model_normal.png and model_supercharged.png unchanged (64x32) to textures/item/. Record each in asset-map.json, origin original, credits iChun and, for the model, mr_hazard|d95. Done: make contract-check shows no texture line for either gun.

Size: ~50k tokens.
Covers: gravrust_gun, supercharged_gravity_gun, gun_model_simple
Read first: spec Gun items, Held gun model files
Files: mods/gravrust_gun/asset-map.json, mods/gravrust_gun/content/assets/gravrust_gun/textures/item/gravrust_gun.png, mods/gravrust_gun/content/assets/gravrust_gun/textures/item/supercharged_gravity_gun.png, mods/gravrust_gun/content/assets/gravrust_gun/textures/item/model_normal.png, mods/gravrust_gun/content/assets/gravrust_gun/textures/item/model_supercharged.png

## Comments

### 2026-12-28T16:47:12Z · @asset-smith

[asset-smith] done: Both gun sprites sliced and both simple model textures copied from the original archive; contract-check is clean for asset-smith. check-mods COMPLETE=1 still fails on the creative tab, which is not an asset-smith file.
Files: mods/gravrust_gun/asset-map.json, mods/gravrust_gun/content/assets/gravrust_gun/textures/item/gravrust_gun.png, mods/gravrust_gun/content/assets/gravrust_gun/textures/item/supercharged_gravity_gun.png, mods/gravrust_gun/content/assets/gravrust_gun/textures/item/model_normal.png, mods/gravrust_gun/content/assets/gravrust_gun/textures/item/model_supercharged.png
STATUS: done
TEXTURES: 0 block, 4 item (2 sprites 16x16, 2 model textures 64x32 copied byte for byte), 0 gui
SOUNDS: 0 (not in this ticket)
UNMAPPED: none for this ticket
GENERATED: none

Checks: `make contract-check MOD=gravrust_gun OWNER=asset-smith` passes. `make check-mods MOD=gravrust_gun COMPLETE=1` FAILS with one error: data/gravrust_gun/horizon/creative_tab/gravrust_gun.json: gravrust_gun:gravrust_gun is not one of this mod's items or block items. It may stop at that error, so asset completeness beyond it is not confirmed.

This worktree had no assets/ folder, so I ran `make direwolf20`, which downloaded the whole Direwolf20 pack (52 archives) into the worktree's assets/ and .cache/modpacks, then `make extract-jar` into assets/extracted/gravrust_gun.

## Resolution

### 2026-12-28T16:47:12Z · @conductor

Both gun sprites sliced and both simple model textures copied from the original archive; contract-check is clean for asset-smith. check-mods COMPLETE=1 still fails on the creative tab, which is not an
