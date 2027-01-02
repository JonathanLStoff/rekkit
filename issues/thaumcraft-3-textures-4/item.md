---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-5
labels:
- key:be1-tex-gui-golems
- mod:thaumrust_3
- role:asset-smith
- step:5
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Textures: golem screens

Bring these sheets of thaumcraft/resources/ in the archive to the port's textures, as the asset pipeline does (slices where a 16x16 sprite is needed), and note the source of each. guigolemstone2.png is made with the advanced golem screen. The licence of the original art is an open question in the spec: keep to what it says then. Done: the files are in place and make check-mods reports no missing texture for them. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~60k tokens.
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/guigolemclay.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/guigolemstone.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/guigolemtallow.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/guigolemwood.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/guigolemiron.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/guigolemclay2.png

## Comments

### 2026-12-28T06:52:36Z · @asset-smith

[asset-smith] done: The six golem screen sheets are in textures/gui, pixel-identical to the original, and recorded in asset-map.json; neither check reports a problem with them.
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/guigolemclay.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/guigolemstone.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/guigolemtallow.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/guigolemwood.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/guigolemiron.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/guigolemclay2.png, mods/thaumrust_3/asset-map.json
STATUS: done
TEXTURES: 0 block, 0 item, 6 gui
SOUNDS: 0
UNMAPPED: none
GENERATED: none
Source: thaumcraft/resources/ of assets/direwolf20/mods/Thaumcraft.zip, from the existing extraction in assets/extracted/thaumrust_3. Whole 256x256 sheets, no slices needed. clay2, iron, stone, tallow and wood are interlaced PNGs in the original, which crashes scripts/art.py read_png and so contract-check; they were re-saved without interlacing and the RGBA pixels compared equal. Copying them again from the source brings the crash back. clay is a byte copy.
Licence: still open in the spec (Open questions 1); all six are recorded with origin original, and a person must settle it before they ship.
Both checks still exit with an error, for other files only: contract-check has 1 asset-smith problem (notes_parchment) and check-mods COMPLETE=1 lists 14 missing assets, none of them a golem screen.

## Resolution

### 2026-12-28T06:52:36Z · @conductor

The six golem screen sheets are in textures/gui, pixel-identical to the original, and recorded in asset-map.json; neither check reports a problem with them.
