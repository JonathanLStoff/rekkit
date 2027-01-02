---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:paint-stencil-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-squeegee-stencil', '@openblocks-squeegee-stencil-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: stencil: data files (content)

Write the item model for stencil under mods/openblocks/content/: one item id whose pattern is a component, so the model picks the cover texture per pattern (stencilcover_<name>, fifteen names; stencilcover_full for the default). No recipe: the drawing table makes it. Textures in the For base list, never in this ticket's files.

Size: ~20k tokens.
Covers: stencil
Read first: spec stencil
Files: mods/openblocks/content/models/item/stencil.json

## Comments

### 2026-12-30T15:05:48Z · @content-author

[content-author] done: The stencil has its item, 15 pattern pictures plus the full one, its creative entries and its place in the dungeon chests (off by default).
Files: mods/openblocks/content/data/openblocks/horizon/item/stencil.json, mods/openblocks/content/assets/openblocks/items/stencil.json, mods/openblocks/content/assets/openblocks/models/item/stencil.json, mods/openblocks/content/assets/openblocks/models/item/stencil/balloon.json, mods/openblocks/content/assets/openblocks/models/item/stencil/border.json, mods/openblocks/content/assets/openblocks/models/item/stencil/corner.json, mods/openblocks/content/assets/openblocks/models/item/stencil/corner2.json, mods/openblocks/content/assets/openblocks/models/item/stencil/corner3.json, mods/openblocks/content/assets/openblocks/models/item/stencil/creeperface.json, mods/openblocks/content/assets/openblocks/models/item/stencil/heart.json, mods/openblocks/content/assets/openblocks/models/item/stencil/heart2.json, mods/openblocks/content/assets/openblocks/models/item/stencil/hole.json, mods/openblocks/content/assets/openblocks/models/item/stencil/music.json, mods/openblocks/content/assets/openblocks/models/item/stencil/spiral.json, mods/openblocks/content/assets/openblocks/models/item/stencil/splat.json, mods/openblocks/content/assets/openblocks/models/item/stencil/storage.json, mods/openblocks/content/assets/openblocks/models/item/stencil/stripes.json, mods/openblocks/content/assets/openblocks/models/item/stencil/thickstripes.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
Played (try.py): pstA with a window 3 of 3 (icon of pattern 0 in the hotbar, icon of damage 15, my proof 'stencils in slots'); pstC with a window, the two icon scenarios again, 2 of 2; pstB without a window: 65 stencils do not fit one stack, pattern 14, stairs refuse a stencil, damage 15 on a canvas all passed as written. The other five stencil scenarios of pstB failed because of their steps; see the report of openblocks-stencil-put for the corrected ones.
Looked at: all patterns in slots. They are the original's textures; the border pattern looks almost plain in a slot because its texture is.
Kind of a stencil: first float of custom_model_data (base/kind.rs), as the other items of this mod with kinds.
The loot entry is code (hooks/src/paint/stencil.rs, in openblocks-stencil-put): proof 'no loot by default' and 'loot when switched on' passed in pstD.
Shared file: creative tab, 15 stencil lines added with the Edit tool.
make check-mods MOD=openblocks passes.

## Resolution

### 2026-12-30T15:05:48Z · @conductor

The stencil has its item, 15 pattern pictures plus the full one, its creative entries and its place in the dungeon chests (off by default).
