---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-5
labels:
- key:be1-tex-gui-blocks
- mod:thaumrust_3
- role:asset-smith
- step:5
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Textures: block screens

Bring these sheets of thaumcraft/resources/ in the archive to the port's textures, as the asset pipeline does (slices where a 16x16 sprite is needed), and note the source of each. The licence of the original art is an open question in the spec: keep to what it says then. Done: the files are in place and make check-mods reports no missing texture for them. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. Also bring beam.png and beam1.png for the crystal core's beams, under the names glue's renderer uses (issues/thaumcraft-3-add-9/item.md).

Size: ~60k tokens.
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/gui_arcanebore.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/gui_arcaneworkbench.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/gui_infusionworkbench.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/guiresearchtable.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/guihandmirror.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/parchment.png

## Comments

### 2026-12-28T06:52:51Z · @asset-smith

[asset-smith] done: The 6 block-screen sheets and the 2 crystal core beams are in place and mapped, and none is reported missing. contract-check OWNER=asset-smith still fails on 1 line: parchment.png and notes_parchment.png (thaumcraft-3-textures-17) are the same original picture, and both names were ticketed.
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/gui_arcanebore.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/gui_arcaneworkbench.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/gui_infusionworkbench.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/guiresearchtable.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/guihandmirror.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/parchment.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/beam.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/beam1.png, mods/thaumrust_3/asset-map.json
TEXTURES: 2 block, 0 item, 6 gui. SOUNDS: 0. UNMAPPED: none. GENERATED: none.
All are whole sheets from assets/direwolf20/mods/Thaumcraft.zip, thaumcraft/resources/ (gui 256x256, beams 32x32); no slices were needed. All 8 were compared with the source and have the same pixels. gui_infusionworkbench.png is interlaced in the original and the checker cannot read that, so it was re-encoded without interlacing (noted in asset-map.json); the other 7 are byte copies.
The beams are in textures/block/ because render_crystals.rs samples thaumrust_3:block/beam and block/beam1.
Checks: contract-check OWNER=asset-smith fails with 1 problem, the parchment pair (see follow_ups). check-mods COMPLETE=1 fails with 14 missing assets, none from this ticket (see follow_ups).
Licence: spec section 10 question 1 is still open. The licence is not in the archive, and a person must settle it before original art ships.
Another ticket was adding the golem and research sheets to the same asset-map.json at the same time; its entries and these were all present afterwards.

## Resolution

### 2026-12-28T06:52:51Z · @conductor

The 6 block-screen sheets and the 2 crystal core beams are in place and mapped, and none is reported missing. contract-check OWNER=asset-smith still fails on 1 line: parchment.png and notes_parchment.
