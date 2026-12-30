---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-5
labels:
- key:be2-tex-altar
- mod:thaumrust_3
- role:asset-smith
- step:5
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Textures: infusion altar and mirror

From ss_core.png: 54; 48-51 as one 32x32 top; 52; 53; 112 with 113 over it; 112 with 115. Bring them from thaumcraft/resources/ in the archive as the asset pipeline does and note the source of each. The licence of the original art is an open question in the spec: keep to what it says then. Done: the files are in place and make check-mods reports no missing texture for them. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~60k tokens.
Covers: infusion_altar, arcane_stone_block, magic_mirror
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_stone_block.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/infusion_altar_top.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/infusion_altar_side_left.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/infusion_altar_side_right.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/magic_mirror.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/magic_mirror_linked.png

## Comments

### 2026-12-28T07:04:43Z · @asset-smith

[asset-smith] done: The six infusion altar, arcane stone and magic mirror textures are cut from the original ss_core.png and recorded in asset-map.json; the current placeholder models do not name these files yet (follow-up).
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_stone_block.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/infusion_altar_top.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/infusion_altar_side_left.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/infusion_altar_side_right.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/magic_mirror.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/magic_mirror_linked.png, mods/thaumrust_3/asset-map.json
TEXTURES: 6 block, 0 item, 0 gui. SOUNDS: 0. UNMAPPED: none for this ticket. GENERATED: none, every pixel is the original's.
Sources, all thaumcraft/resources/ss_core.png: arcane_stone_block = 54; infusion_altar_top = 32x32 with 48 top left (north-west), 49 top right (north-east), 50 bottom left (south-west), 51 bottom right (south-east); infusion_altar_side_left = 52; infusion_altar_side_right = 53; magic_mirror = 112 with 113 over it; magic_mirror_linked = 112 with 115 over it. In asset-map.json the three assembled files have one slice entry each, with the first sprite's index and a note naming the rest, so a plain re-slice from index and size would not rebuild them.
The altar sprites (48-53) have see-through pixels in their runes, and the mirror is mostly see-through round its frame, so both need cutout rendering.
Checks: contract-check OWNER=asset-smith exits 1 with one problem, the notes_parchment/parchment screens, not this ticket's. check-mods COMPLETE=1 exits 1 with 14 missing assets, none naming these three blocks: 11 model particle entries, warded_jar_all.png and 2 creative tab entries. That silence is not proof the blocks draw correctly: their models name files that do not exist (see the first follow-up) and check-mods does not report those.
Licence: still open question 1 in the spec; a person must settle it before original art ships. All six are recorded with origin original.

## Resolution

### 2026-12-28T07:04:44Z · @conductor

The six infusion altar, arcane stone and magic mirror textures are cut from the original ss_core.png and recorded in asset-map.json; the current placeholder models do not name these files yet (follow-
