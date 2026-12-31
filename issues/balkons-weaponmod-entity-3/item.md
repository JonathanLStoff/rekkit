---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-5
labels:
- key:entities-textures
- mod:balkons_weaponmod
- role:asset-smith
- step:5
- ticket
blocked_by: ['@balkons-weaponmod-contracts', '@balkons-weaponmod-contracts-2', '@balkons-weaponmod-contracts-3', '@balkons-weaponmod-contracts-4', '@balkons-weaponmod-contracts-5', '@balkons-weaponmod-contracts-6', '@balkons-weaponmod-extract']
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Entity textures and the asset map

Map the 10 files of item/weaponmod/ in the client archive (blowgun_dart, cannon, cannon_ball, crossbow_bolt, dummy, dynamite, flail, knife, musket_bullet, spear; not cannon_backup) to textures/entity/<name>.png in the content mod, sizes kept (cannon.png is 128x64 on a 64x32 layout). Done: every file is in the content mod and in asset-map.json.

Size: ~70k tokens.
Covers: musket_bullet, blunder_shot, crossbow_bolt, blowgun_dart, spear, javelin, knife, flail, dynamite, cannon_ball, cannon, training_dummy
Read first: spec Entity questions
Files: mods/balkons_weaponmod/asset-map.json

## Comments

### 2026-12-30T03:53:59Z · @asset-smith

[asset-smith] done: The 10 original entity textures are in textures/entity/ and in asset-map.json (origin original); contract-check stays at 18.
Files: mods/balkons_weaponmod/asset-map.json, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/entity/blowgun_dart.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/entity/cannon.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/entity/cannon_ball.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/entity/crossbow_bolt.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/entity/dummy.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/entity/dynamite.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/entity/flail.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/entity/knife.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/entity/musket_bullet.png, mods/balkons_weaponmod/content/assets/balkons_weaponmod/textures/entity/spear.png
TEXTURES: 0 block, 0 item, 0 gui, 10 entity. SOUNDS: 0. UNMAPPED: none. GENERATED: none.
All ten are the ORIGINAL's pixels, copied byte for byte, origin "original" in asset-map.json: all are to be replaced at the art stage. Sprite name = balkons_weaponmod:entity/<name>.
Layout (pixels x,y from top left; crossed-plane strips point left to right, tail/cross-section below):
- crossbow_bolt.png 32x32 (crossbow_bolt): side view 0-16,0-5; cross-section 0-5,5-10.
- blowgun_dart.png 32x32 (blowgun_dart): same as the bolt.
- spear.png 32x32 (spear, javelin): side view 0-32,0-5; cap 0-5,5-10 (one opaque pixel only).
- knife.png 32x32 (knife): side view 0-16,0-5; cap 0-5,5-10.
- dynamite.png 32x32 (dynamite): side view 0-16,0-5; cap 0-5,5-10.
- flail.png 32x32 (flail): side view 0-16,0-5, only the ball at x 7-12 is opaque; cap 0-5,5-10. Grey, tinted per material by the renderer.
- musket_bullet.png 16x16 (musket_bullet, blunder_shot): only 0-5,0-5 is used. Blunder shot is the same picture at scale 0.04 instead of 0.07.
- cannon_ball.png 16x16 (cannon_ball): the whole picture on each of the 6 faces of a 0.7 cube.
- cannon.png 128x64 on a 64x32 layout (2 px a texel) (cannon): box offsets in layout texels: barrel 0,14 size 6,6,12; bottom 0,1 size 12,1,12; frame 24,19 size 2,2,2; seat bottom 6,5 size 10,1,8; seat frame 36,19 size 2,1,12. Origins, inflates, pivots: spec "Cannon model".
- dummy.png 64x32, 1 px a texel (training_dummy): arms (both) 0,24 size 10,4,4; body 40,0 size 6,8,6; inside 40,14 size 6,8,6; head 0,0 size 6,6,6; stick 24,0 size 4,10,4. Origins, inflates, pivots: spec "Training dummy model".
Thrown spear and knife: the original has ONE shared texture for all five materials each (spec lines on spear.png, knife.png), so one file each; javelin shares spear.png.
asset-map.json: 50 slices unchanged, copies 0 -> 10; also_for names the second user of a shared picture (extra key).
planes.rs already names six of these files (bolt, dart, spear, knife, dynamite, flail) and its uv rectangles (16 units a side) fit the strips.
Checks: contract-check 18 before, 18 after, none for asset-smith (OWNER=asset-smith matches); check-mods OK; check-mods COMPLETE=1 fails only on content-author items not yet in the port. Not seen in game.

## Resolution

### 2026-12-30T03:53:59Z · @conductor

The 10 original entity textures are in textures/entity/ and in asset-map.json (origin original); contract-check stays at 18.
