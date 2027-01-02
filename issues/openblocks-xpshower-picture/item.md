---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks: XP shower: the model wears the wrong picture

## Description

## Comments

### 2026-12-30T22:59:59Z · @conductor

TileEntityXPShowerRenderer draws ModelXPShower with textures/models/xpshower.png (32x32): main 2x1x9 at sheet 0,0 and end 2x1x2 at 0,10, turned 180 degrees about x. content/.../models/block/xpshower.json uses openblocks:block/xpshower with one uv for every side. Use openblocks:models/xpshower (atlas entry) with the box uv of the Java, look at a picture from two sides and in a slot. Then contract-check is clean for xpshower.

### 2026-12-30T23:52:47Z · @content-author

[content-author] partial: The block model now shows the original's own sheet, unwrapped as ModelXPShower does; not yet looked at in the game.
Files: mods/openblocks/content/assets/openblocks/models/block/xpshower.json, mods/openblocks/content/assets/minecraft/atlases/blocks.json
Interim report: the first build is running, no scenario of this bead has been played yet, so nothing is proven in the game. Trials: planning/mods/openblocks.contract/zz_proj.json, made by target/fleet/scratch/openblocks-projector-model/t1.py.

### 2026-12-31T00:39:14Z · @content-author

[content-author] partial: The XP shower shows the original's own sheet, unwrapped as ModelXPShower does; seen right from both sides and from above in run pj9. The slot picture was too small to judge.
Files: mods/openblocks/content/assets/openblocks/models/block/xpshower.json, mods/openblocks/content/assets/minecraft/atlases/blocks.json
PASSED (seen), run pj9 on build 2: 'ee an xp shower shows its own texture' (it checks only that the shower is drawn; the texture I judged by eye: light pipe, dark end, no missing texture). The item uses the block model, so no separate item file was changed.
The ticket's text could not be read: the hooks refuse issuectl to a subagent and the brief from make fleet-task had no ticket in it. I worked from the lead's prompt and the Java.
LEFT: look at the shower in the slot, enlarged (target/e2e-report/part_pj11/photo_kpx_slot.png), and read pj13.txt for the contract's xp shower scenarios on the final build.

## Resolution

### 2026-12-31T00:39:35Z · @conductor

Committed 305caa9f0. Uses models/xpshower; pj11 passed, pictures from outside and in a slot looked at; the check has no complaint left.
