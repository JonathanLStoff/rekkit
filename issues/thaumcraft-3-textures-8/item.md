---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-5
labels:
- key:be2-tex-ear-door
- mod:thaumrust_3
- role:asset-smith
- step:5
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Textures: ear, door and levitator glow

From ss_core.png: ear side 45 or 43, top and bottom 61, or 44 or 60 and 46 (read BlockWoodenDevice:47-81 with BlockWoodenDeviceRenderer to settle which the ear shows), door 25 upper and 41 lower; ss_world.png 18 for the levitator glow. Bring them from thaumcraft/resources/ in the archive as the asset pipeline does and note the source of each. The licence of the original art is an open question in the spec: keep to what it says then. Done: the files are in place and make check-mods reports no missing texture for them. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~60k tokens.
Covers: arcane_ear, arcane_door, arcane_levitator
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_ear_side.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_ear_top.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_ear_bottom.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_door_top.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_door_bottom.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_glow.png

## Comments

### 2026-12-28T07:30:00Z · @asset-smith

[asset-smith] done: The six ear, door and glow textures are sliced from the original sheets, identical to their sprites, and recorded in asset-map.json. The glow sprite is a placeholder the original never shows, so the levitator still needs an animated glow.
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_ear_side.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_ear_top.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_ear_bottom.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_door_top.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_door_bottom.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_glow.png, mods/thaumrust_3/asset-map.json
TEXTURES: 6 block, 0 item, 0 gui. SOUNDS: 0. UNMAPPED: none of this ticket's files. GENERATED: none.
Sources, all in assets/direwolf20/mods/Thaumcraft.zip under thaumcraft/resources/: ss_core.png 43 ear side, 44 ear top, 46 ear bottom, 25 door upper half, 41 door lower half; ss_world.png 18 glow.
Which sprites the ear shows (BlockWoodenDevice:47-81, BlockWoodenDeviceRenderer): it is not a cube. A base (full width, up to W3) and a central post use 43 on the sides, 44 on top (60 while it gives a signal) and 46 below. Four two-part horn plates around the post use 45 on the sides and 61 on top and bottom. The three files here are the base and post without a signal, as the contract names them; 45, 60 and 61 are not extracted.
Licence: the spec leaves it open (Open questions 1: a person must settle it before original art ships). Every slice is marked origin original.
Checks: contract-check has no line for the ear, door or levitator, but fails on 7 others (magic_mirror, parchment screens). check-mods COMPLETE=1 fails on 15 missing assets, none of them this ticket's textures. That check does not report arcane_door_all, which the door model names and which does not exist, so its silence about the door is not proof that the door's textures are right.

## Resolution

### 2026-12-28T07:30:00Z · @conductor

The six ear, door and glow textures are sliced from the original sheets, identical to their sprites, and recorded in asset-map.json. The glow sprite is a placeholder the original never shows, so the l
