---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: obsidian-pressure-plates-8
labels:
- key:blocks-textures
- mod:oxidized_pressure_plates
- role:asset-smith
- step:5
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_pressure_plates: Six see-through textures for the shrouded plates

The original ships no art. Derive six textures from Minecraft 26.4.1's own obsidian, mossy_cobblestone and white_wool: the exact colours of every pixel, alpha 28 of 255 for the block in the world (shrouded_obsidian, shrouded_mossy_cobblestone, shrouded_white_wool) and 128 of 255 for the item (the same names with _item). Constants: there is no shroudAlpha setting. No copies of the three opaque textures: the models name minecraft:block/... directly. Say in the asset map that they are derived from vanilla. Done: the six files have vanilla's colours pixel for pixel at those alphas, and make contract-check MOD=oxidized_pressure_plates OWNER=asset-smith is clean.

Size: ~60k tokens.
Covers: shroud_rendering, config
Read first: spec 2.4 Look, 2.5 Settings, 11. Open questions
Files: mods/oxidized_pressure_plates/asset-map.json, mods/oxidized_pressure_plates/content/assets/oxidized_pressure_plates/textures/block/*.png

## Comments

### 2026-12-28T15:21:27Z · @asset-smith

[asset-smith] done: Six shrouded textures derived from Minecraft 26.4.1's obsidian, mossy_cobblestone and white_wool: exact colours, alpha 28 (world) and 128 (item); recorded in asset-map.json.
Files: mods/oxidized_pressure_plates/asset-map.json, mods/oxidized_pressure_plates/content/assets/oxidized_pressure_plates/textures/block/shrouded_obsidian.png, mods/oxidized_pressure_plates/content/assets/oxidized_pressure_plates/textures/block/shrouded_obsidian_item.png, mods/oxidized_pressure_plates/content/assets/oxidized_pressure_plates/textures/block/shrouded_mossy_cobblestone.png, mods/oxidized_pressure_plates/content/assets/oxidized_pressure_plates/textures/block/shrouded_mossy_cobblestone_item.png, mods/oxidized_pressure_plates/content/assets/oxidized_pressure_plates/textures/block/shrouded_white_wool.png, mods/oxidized_pressure_plates/content/assets/oxidized_pressure_plates/textures/block/shrouded_white_wool_item.png
STATUS: done. TEXTURES: 6 block (3 of them for the items), 0 item, 0 gui. SOUNDS: 0. UNMAPPED: none. GENERATED: none drawn; the six are derived from vanilla, for the human to review. Source: the official 26.4.1 client.jar, downloaded from Mojang's public version manifest into the session scratchpad (SHA-1 c51ee711a01fe08367403248f57ab6be85b372ac checked), because no copy was in the folders I may list; nothing of it is in the repo. Each output was read back and equals vanilla's RGB at every pixel with the stated alpha (16x16 RGBA). The derivation script was a one-off in the scratchpad, not kept in the repo; the asset map records source, version and alpha. CHECKS: make contract-check OWNER=asset-smith is clean, but it was clean before the work too, so it does not check these textures. make check-mods COMPLETE=1 FAILS with 8 'missing -> content-author' lines: the eight plate blocks are not in the port yet; none is for asset-smith. Not seen in the game: no model uses the textures yet. For content-author: reference oxidized_pressure_plates:block/shrouded_<obsidian|mossy_cobblestone|white_wool> in the block models and the same names with _item in the item models.

## Resolution

### 2026-12-28T15:21:27Z · @conductor

Six shrouded textures derived from Minecraft 26.4.1's obsidian, mossy_cobblestone and white_wool: exact colours, alpha 28 (world) and 128 (item); recorded in asset-map.json.
