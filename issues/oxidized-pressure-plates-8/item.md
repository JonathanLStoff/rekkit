---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: obsidian-pressure-plates
labels:
- mod:oxidized_pressure_plates
- role:content-author
closed: 2026-12-29
closed_by: conductor
commits:
- hash: '00735029'
  summary: make the shrouded sprites at load time from the active packs
---

# oxidized_pressure_plates: atlas entries replace the PNG files

Goes with the sprite source ticket. content/assets/minecraft/atlases/blocks.json lists the six faded sprites; the six PNG files and their asset-map.json entries go.

## Acceptance Criteria
- [ ] No PNG with Minecraft's pixels in the mod or its package
- [ ] Models and sprite ids unchanged; mod tests check the six atlas entries

## Comments

### 2026-12-28T20:21:44Z · @content-author

[content-author] partial: Six atlas entries replace the six shrouded PNGs; the mod's cargo tests pass, but check-mods refuses the atlas file's namespace and contract-check still wants the textures until the scripts change.
Files: mods/oxidized_pressure_plates/content/assets/minecraft/atlases/blocks.json, mods/oxidized_pressure_plates/asset-map.json, mods/oxidized_pressure_plates/README.md, mods/oxidized_pressure_plates/tests/mod_tests.rs, mods/oxidized_pressure_plates/content/assets/oxidized_pressure_plates/textures/block/shrouded_obsidian.png, mods/oxidized_pressure_plates/content/assets/oxidized_pressure_plates/textures/block/shrouded_obsidian_item.png, mods/oxidized_pressure_plates/content/assets/oxidized_pressure_plates/textures/block/shrouded_mossy_cobblestone.png, mods/oxidized_pressure_plates/content/assets/oxidized_pressure_plates/textures/block/shrouded_mossy_cobblestone_item.png, mods/oxidized_pressure_plates/content/assets/oxidized_pressure_plates/textures/block/shrouded_white_wool.png, mods/oxidized_pressure_plates/content/assets/oxidized_pressure_plates/textures/block/shrouded_white_wool_item.png
STATUS: ticket's content is complete; partial only because two checks wait on scripts. COUNTS: unchanged (8 blocks, 8 items, 14 recipes, 8 loot tables); 6 atlas entries added, 6 PNGs removed (staged with git rm). CHECK: cargo test pass (13 + 1). make check-mods COMPLETE=1 FAIL with one error: assets/minecraft/atlases/blocks.json is outside the owned namespaces. make contract-check FAIL with 24 problems, all 'is no texture of this mod' for the block sprites of the four shrouded plates. asset-map.json: vanilla_source removed, generated [] added. Not seen in a game: the faded type is hook code by another agent. MISSING: none.

## Resolution

### 2026-12-29T06:26:42Z · @conductor

The six PNGs are gone; atlases/blocks.json makes the sprites. The built .hmod has 74 files and no pictures.
