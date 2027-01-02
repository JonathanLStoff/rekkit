---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-5-extract
labels:
- mod:openblocks
- step:5
- role:asset-smith
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: asset map: animation files and the library's screen sheets

The map mods/openblocks/asset-map.json lacks two things. Read the "Screens" section of planning/mods/openblocks.groups.md first.

1. Every `.png.mcmeta` of the jar whose png the map copies (xpjuicestill, xpjuiceflowing, autoenchantmenttable_top, sky_inactive, height_map, manipulator_up, manipulator_down, manipulator_detected, pedometer_moving): a copy entry beside its png's, `out` = the png's `out` plus `.mcmeta`. Look at how mods/buildrust carries `textures/block/oil_still.png.mcmeta`. If the asset check or the copying command refuses a `.mcmeta` entry, say so in the report with its exact message and leave the entries out.
2. OpenModsLib's two sheets, `assets/openmodslib/textures/gui/components.png` and `assets/openmodslib/textures/gui/book.png`, from D:/Programming/rekkit/assets/agrarian/mods/OpenModsLib-1.7.10-0.10.1.jar, as `content/assets/openblocks/textures/gui/components.png` and `.../gui/book.png`: add the jar to `source_archives` and the library to `credits`. Look at how another mod's map with two source archives names a file of the second one.

Done: `make contract-check MOD=openblocks OWNER=asset-smith` is clean, and a script of yours proves that every `from` exists in its jar.

Size: ~40k tokens.
Files: mods/openblocks/asset-map.json

## Comments

### 2026-12-30T00:58:37Z · @asset-smith

[asset-smith] partial: asset-map: 9 .png.mcmeta copies and OpenModsLib components.png/book.png added; contract-check clean, every from exists in its jar; check-mods COMPLETE=1 still fails on content-author gaps outside my file
Files: mods/openblocks/asset-map.json
Copies 213 before, 224 after (9 mcmeta + 2 OpenModsLib sheets). source_archives gained assets/agrarian/mods/OpenModsLib-1.7.10-0.10.1.jar; credits extended. The copies schema has no archive key (only slices name one), so the from path is the jar-internal path, as for the OpenBlocks copies. The mcmeta copies were accepted by the check. Proof script output: copies 224, mcmeta copies 9, from not in any jar 0, openmodslib present components.png and book.png. Scripts: target/fleet/scratch/openblocks-asset-map-2/edit.py and proof.py. Buildrust has no mcmeta convention to copy (its map has no mcmeta entry); the brief pointer was not used. The gui sheet entries use for openblocks:gui_panel and openblocks:info_book; these keys are my choice, check the content-author side agrees.

## Resolution

### 2026-12-30T00:58:49Z · @conductor

Complete: 224 copies, every one present in one of the two jars, no output path twice, all 9 animation files and both library sheets included (checked by the conductor).
