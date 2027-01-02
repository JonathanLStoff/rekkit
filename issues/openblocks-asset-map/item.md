---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-5-extract
labels:
- key:base-textures
- mod:openblocks
- role:asset-smith
- step:5
- ticket
blocked_by: ['@openblocks-shared-content']
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Asset map: textures and sounds of every part's For base

Write mods/openblocks/asset-map.json: every texture and sound named under a `## For base` heading of every planning/mods/openblocks.parts/*.md, each mapped to its file in the jar. The eleven material sprites come from the jar's assets/openblocks/textures/items/ (the names are read from the jar here, not guessed). Never a vanilla or swapped texture: a sprite that the jar does not have is a follow_up, not a stand-in. Done: every sprite and sound named in a For base heading maps to a file in the jar; the asset check is clean.

Size: ~150k tokens.
Covers: gliderwing, beam, crane_engine, crane_magnet, line, map_controller, map_memory, assistant_base, unprepared_stencil, sketching_pencil, pointer
Read first: spec For base
Files: mods/openblocks/asset-map.json

## Comments

### 2026-12-30T00:53:00Z · @asset-smith

[asset-smith] done: mods/openblocks/asset-map.json maps 213 copies from the OpenBlocks 1.7.10-1.6 jar: the 11 base material sprites, every texture and sound named by a For base section, and the same-named block and model files of the blocks those sections cover. Proof: (a) and (b) empty; contract-check for asset-smith is clean.
Files: mods/openblocks/asset-map.json
TEXTURES (counts of copies by folder): block 101, gui 2, item 55, misc 1, model 29, sound 25. Items: 11 material sprites from the jar (items/*.png), plus crane, death, decor, gadgets, glider, imaginary, luggage, machines, maps, redstone, simple, transport, world, xp and paint textures (block/item/model/gui/misc), 213 copies in all, sounds included. SOUNDS: 25 ogg files for 17 events (beep.ogg is shared by slimalyzer.signal and pedometer.use via also_for). UNMAPPED: vanilla paths the For base names (textures/entity/creeper/creeper_armor.png, textures/entity/enchanting_table_book.png, and planks_oak, stone_slab_*) are recorded as vanilla_textures / vanilla_ok, not copied; sound events with no For base name: radio.activate (radio left out), unused.mortar, scan (no event). Jar files not mapped, with reasons, are printed by py -3 -I target/fleet/scratch/openblocks-asset-map/proof2.py: digital fuse (left out), radio and lightbox (no For base names them), turtle magnet_upgrade (left out), sleeping bag (no For base names it), canvasglass (hidden), enchant prank sound_* icons, slimeon, sonicglasses, wallpaper item, tuned_crystal, blood_sample, syringe, king-ish, blockframe, ore_crusher, valve, drop_inverted, guide2/guide_new/guide_side/guide_top, paintcan_side2, drawingtable.png, and mcmeta files. GENERATED: none. Scope note: the For base sections name more than the eleven material sprites; I took every For base name that is a jar file. Same-named block files of decor, machines, world, transport and paint (vacuumhopper, sprinkler, autoanvil, paintmixer, cannon, xpshower, projector, grave, flag, fan, trophy) are mapped as block faces, which no For base section assigns: a follow-up for the content-author to confirm. The mod's own sounds.json names the sounds; sounds are copied to content/assets/openblocks/sounds/. Run `make check-mods MOD=openblocks COMPLETE=1`: it fails only with other roles' missing items (content-author, 440 more), not asset-smith's.

## Resolution

### 2026-12-30T00:53:00Z · @conductor

mods/openblocks/asset-map.json maps 213 copies from the OpenBlocks 1.7.10-1.6 jar: the 11 base material sprites, every texture and sound named by a For base section, and the same-named block and model
