---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-5
labels:
- key:bl-tex-trees
- mod:thaumrust_3
- role:asset-smith
- step:5
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Textures: logs and leaves

From ss_world.png, in the order of the files: 96, 97, 98, 99, 80, 82. Bring them from thaumcraft/resources/ in the archive as the asset pipeline does and note the source of each. The licence of the original art is an open question in the spec: keep to what it says then. Done: the files are in place and make check-mods reports no missing texture for them. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~60k tokens.
Covers: greatwood_log, silverwood_log, greatwood_leaves, silverwood_leaves
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/block/greatwood_log.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/greatwood_log_top.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/silverwood_log.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/silverwood_log_top.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/greatwood_leaves.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/silverwood_leaves.png

## Comments

### 2026-12-28T05:34:02Z · @asset-smith

[asset-smith] done: Greatwood and silverwood log and leaf textures sliced from ss_world.png (96-99, 80, 82) under the ticket's names and the names the models use; each slice recorded in asset-map.json.
Files: mods/thaumrust_3/asset-map.json, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/greatwood_log.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/greatwood_log_side.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/greatwood_log_top.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/greatwood_log_bottom.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/silverwood_log.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/silverwood_log_side.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/silverwood_log_top.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/silverwood_log_bottom.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/greatwood_leaves.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/greatwood_leaves_all.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/silverwood_leaves.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/silverwood_leaves_all.png
TEXTURES: 12 block (6 sprites), 0 item, 0 gui. SOUNDS: 0. UNMAPPED: none. GENERATED: none, all original pixels. The ticket's six names were written, plus six the existing models name (_side, _bottom, _all), which the ticket did not list. Checks: contract-check OWNER=asset-smith passes, but neither it nor check-mods appears to look at these four blocks yet: check-mods said nothing of them even while the models named files that did not exist (no .rs file or horizon-registry.toml mentions the blocks, so probably because they are not registered). So I compared all 12 files with their sprites pixel for pixel, and confirmed every texture the four models name exists (target/fleet/tc10_slice.py, rerunnable). check-mods COMPLETE=1 still exits 1 with 40 missing assets, none for these blocks (infernal_furnace, crucible, arcane_pressure_plate, empty_space, alumentum, iron_golem_guardian, two creative tab entries). Licence: the spec's open question 1 is unsettled; the slices have origin original, and a person must settle it before the art ships. Not checked in game.

## Resolution

### 2026-12-28T05:34:02Z · @conductor

Greatwood and silverwood log and leaf textures sliced from ss_world.png (96-99, 80, 82) under the ticket's names and the names the models use; each slice recorded in asset-map.json.
