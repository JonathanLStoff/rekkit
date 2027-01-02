---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-5
labels:
- key:other-sounds
- mod:gravrust_gun
- role:asset-smith
- step:5
- ticket
blocked_by: ['@gravity-gun-contract-7', '@gravity-gun-contract-8', '@gravity-gun-fancy']
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Pickup, drop, fire and equip sounds

Copy gravigun/drop.ogg, equip.ogg, fire.ogg and pickup.ogg unchanged from assets/direwolf20/mods/GravityGun1.4.7v2.zip to content/assets/gravrust_gun/sounds/, one event each of the same name in sounds.json, each file recorded in asset-map.json as original, credits iChun. Done: make check-mods MOD=gravrust_gun has nothing about sounds; the bytes equal the archive's.

Size: ~40k tokens.
Covers: sounds
Read first: spec Sound files
Files: mods/gravrust_gun/asset-map.json, mods/gravrust_gun/content/assets/gravrust_gun/sounds.json, mods/gravrust_gun/content/assets/gravrust_gun/sounds/drop.ogg, mods/gravrust_gun/content/assets/gravrust_gun/sounds/equip.ogg, mods/gravrust_gun/content/assets/gravrust_gun/sounds/fire.ogg, mods/gravrust_gun/content/assets/gravrust_gun/sounds/pickup.ogg

## Comments

### 2026-12-28T16:52:05Z · @asset-smith

[asset-smith] done: Copied the four original sounds (drop, equip, fire, pickup) unchanged, with one sounds.json event each and asset-map.json entries crediting iChun.
Files: mods/gravrust_gun/asset-map.json, mods/gravrust_gun/content/assets/gravrust_gun/sounds.json, mods/gravrust_gun/content/assets/gravrust_gun/sounds/drop.ogg, mods/gravrust_gun/content/assets/gravrust_gun/sounds/equip.ogg, mods/gravrust_gun/content/assets/gravrust_gun/sounds/fire.ogg, mods/gravrust_gun/content/assets/gravrust_gun/sounds/pickup.ogg
STATUS: done. TEXTURES: 0 block, 0 item, 0 gui. SOUNDS: 4. UNMAPPED: none for this ticket. GENERATED: none. Bytes: each copy is equal by cmp to the file `make extract-jar` took from assets/direwolf20/mods/GravityGun1.4.7v2.zip (not compared with the zip entry directly: unzip needed an approval). contract-check OWNER=asset-smith passes. check-mods COMPLETE=1 exits 2 with 8 differences, none about sounds: 6 placeholder scenarios (test-smith) and 2 icon lines (content-author), see follow_ups. The scenarios that play the sounds were not run. fail.ogg was not copied: the ticket names four files, but the spec section 'Sound files' says five, one event each.

## Resolution

### 2026-12-28T16:52:06Z · @conductor

Copied the four original sounds (drop, equip, fire, pickup) unchanged, with one sounds.json event each and asset-map.json entries crediting iChun.
