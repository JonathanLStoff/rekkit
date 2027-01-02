---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: open-blocks
labels:
- mod
- mod:openblocks
- path:planning/mods/openblocks
- step:1
- role:spec-writer
closed: 2026-12-29
closed_by: conductor
---

# openblocks: spec part paint

Part mode, part `paint`: the Java in target/fleet/parts/openblocks/paint.txt. The part is a group of planning/mods/openblocks.groups.md, not one kind of thing: write up its blocks, items, entities and screens together.

## Comments

### 2026-12-29T22:34:41Z · @spec-writer

[spec-writer] partial: paint part outline written; features json and tickets not written (token budget reached)
Files: planning/mods/openblocks.parts/paint.md
REGISTRY: 5 blocks (paintcan, paintmixer, canvas, canvasglass, drawingtable), 3 items plus the paint can item (paintBrush, squeegee, stencil), 4 block entities, 2 containers, 2 GUIs, 15 stencil patterns. TICKETS: 0 written. HOOKS: register_face_sprite_pickers, BlockEntityDrawContext quad and model_part (found by make hook-find). CORE: base materials unprepared_stencil and sketching_pencil. OPEN: 6 (see Open questions in paint.md). Remaining: (1) remove the hand-converted hex values in the colour table of paint.md (sed not run); (2) write planning/mods/openblocks.parts/paint.features.json; (3) write planning/mods/openblocks.tickets/paint.json with paint- keys: paint-layers (after base-scaffold only), contract tickets per name a/b, content-author data tickets paint-<name>-content, domain-builder code tickets paint-<name> after content and both contracts; (4) run make fleet-tickets MOD=openblocks CHECK=1. Also paint.md says PaintUtils.isAllowedToReplace is not checked (outside this part). Colour table: ColorMeta and ColorUtils read from OpenModsLib, ids and rgb taken from the Java.

### 2026-12-29T22:40:34Z · @spec-writer

[spec-writer] partial: paint part: colour table decimals checked against ColorUtils, decisions applied (127 layer cap, unknown stencil skipped on load, mixer overwrite kept), paint.features.json and paint.json (26 tickets, 1130k) written; fleet-tickets CHECK clean for paint lines except one stale merged entry outside my files.
Files: planning/mods/openblocks.parts/paint.md, planning/mods/openblocks.parts/paint.features.json, planning/mods/openblocks.tickets/paint.json
TICKETS: 26 tickets, 1130k tokens (6 contract tickets in 3 groups a/b, paint-layers, 8 content, 11 code). Keys depended on in other parts: base-scaffold and base-content (base's). HOOKS: register_face_sprite_pickers, BlockEntityDrawContext::quad (canvas drawing), BlockEntityDrawContext::model_part (mixer model); no API level beyond the block entity, item use, GUI container and sync. CORE: no rekkit_core item used; base materials openblocks:unprepared_stencil and openblocks:sketching_pencil. OPEN: 4 (paint.md open questions 3 to 6; 1 and 2 decided). Decisions applied: colour rgb column is the decimal ColorMeta value (all 16 match ColorUtils.java); a side holds at most 127 layers, a use that would add a 128th changes nothing and returns false; a layer with unknown or missing stencil name is skipped on load; mixer overwrite of a used can is kept. Choices made here, for review: the stencil is one item id with the pattern as component (decision 6), the paint can and paint brush are one id each with colour as component; the brush id is paint_brush as in the mod table (the tickets use it, the key uses paintbrush). Stale entry: planning/mods/openblocks.features.json still holds an item entry with id paintbrush (an earlier draft of my features, name 'paint brush (display name: base-content, from en_US.lang)'); the merge does not prune it, so CHECK reports 'no ticket covers item paintbrush'. Not my file: delete that entry in the merged outline (the paint_brush entry at the paint group is the right one).

### 2026-12-30T00:27:39Z · @conductor

Closed after a check: paint outline, features file and 26 tickets are written, and fleet-tickets CHECK=1 is clean for all 385 tickets.
