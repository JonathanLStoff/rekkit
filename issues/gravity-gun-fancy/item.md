---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-5
labels:
- key:items-fancy-textures
- mod:gravrust_gun
- role:asset-smith
- step:5
- ticket
blocked_by: ['@gravity-gun-gun-2', '@gravity-gun-contracts-3', '@gravity-gun-contracts-4']
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Fancy model and glow textures

Copy the four gg_*.png of gravigun/ in GravityGun1.4.7v2.zip unchanged (256x32, transparency kept) to textures/item/ and record them in asset-map.json, origin original, credits iChun and mr_hazard|d95. Done: the copies equal the originals pixel for pixel and make check-mods is clean for them.

Size: ~40k tokens.
Covers: gun_model_fancy
Read first: spec Held gun model files
Files: mods/gravrust_gun/asset-map.json, mods/gravrust_gun/content/assets/gravrust_gun/textures/item/gg_grav.png, mods/gravrust_gun/content/assets/gravrust_gun/textures/item/gg_supergrav.png, mods/gravrust_gun/content/assets/gravrust_gun/textures/item/gg_grav_glow.png, mods/gravrust_gun/content/assets/gravrust_gun/textures/item/gg_supergrav_glow.png

## Comments

### 2026-12-28T16:49:19Z · @asset-smith

[asset-smith] done: Copied the four gg_*.png fancy-model and glow textures unchanged and recorded them in asset-map.json; make check-mods COMPLETE=1 still fails on a creative tab error that is not about these textures.
Files: mods/gravrust_gun/asset-map.json, mods/gravrust_gun/content/assets/gravrust_gun/textures/item/gg_grav.png, mods/gravrust_gun/content/assets/gravrust_gun/textures/item/gg_supergrav.png, mods/gravrust_gun/content/assets/gravrust_gun/textures/item/gg_grav_glow.png, mods/gravrust_gun/content/assets/gravrust_gun/textures/item/gg_supergrav_glow.png
STATUS: done
TEXTURES: 0 block, 4 item, 0 gui
SOUNDS: 0
UNMAPPED: none for this ticket
GENERATED: none

Each copy is byte-identical to the file extracted from GravityGun1.4.7v2.zip and is 256x32. The two glow files are RGBA; gg_grav and gg_supergrav are palette PNGs (colour type 3), left as they are.
make contract-check MOD=gravrust_gun OWNER=asset-smith: passes.
make check-mods MOD=gravrust_gun COMPLETE=1: FAILS with one error, 'data/gravrust_gun/horizon/creative_tab/gravrust_gun.json: gravrust_gun:gravrust_gun is not one of this mod's items or block items'. It names none of the four textures. It was the only error printed; I did not establish whether the check stops at the first error, so re-run it once the items are registered.

## Resolution

### 2026-12-28T16:49:20Z · @conductor

Copied the four gg_*.png fancy-model and glow textures unchanged and recorded them in asset-map.json; make check-mods COMPLETE=1 still fails on a creative tab error that is not about these textures.
