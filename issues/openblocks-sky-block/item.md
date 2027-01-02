---
created: 2026-12-30
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-31
closed_by: conductor
---

# openblocks: the sky block in the inventory has no fog colour

## Description

## Comments

### 2026-12-31T05:45:02Z · @domain-builder-pro

[domain-builder-pro] done: The item of both sky blocks has the last fog colour in slot, hand and on the ground. But read the notes: the original game probably never showed that tint.
Files: mods/openblocks/hooks/src/decor/sky.rs, mods/openblocks/hooks/src/lib.rs, mods/openblocks/src/decor/sky.rs, mods/openblocks/content/assets/openblocks/items/sky.json, mods/openblocks/content/assets/openblocks/models/item/sky.json
build 2 = data-builds/native-data-492ae6fdcf3c; old build = data-builds/native-data-e0e5dbecf7fb. render_fog keeps the colour, an item tint source openblocks:fog gives it. Played: gt7 the item of both sky blocks (slots, day and night): fails on the old build (gtb2), passes in gta1 and gta2. Hand, ground and nether: photos of gta1 (build 1, same code), judged by eye: blue by day, nearly black at night, dark grey in the nether (that world had a grey-fog biome there, not the red one). DOUBT: ItemSkyBlock#func_82790_a is only the item colour. As I remember 1.7.10, RenderBlocks.renderBlockAsItem sets the colour again from Block.getRenderColor (func_149741_i), which BlockSky does not override (it overrides func_149635_D, getBlockColor); BlockSkyRenderer calls renderInventoryBlock without a colour. Then the original showed the plain grey block. The game is not on this machine, so not proven. To undo: remove "tints" from items/sky.json.

## Resolution

### 2026-12-31T05:45:02Z · @conductor

The item of both sky blocks has the last fog colour in slot, hand and on the ground. But read the notes: the original game probably never showed that tint.
