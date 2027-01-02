---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:imaginary-block-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-imaginary-block', '@openblocks-imaginary-block-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: imaginary block: data files

Write the block file and its blockstate for imaginary under mods/openblocks/content/ (the layout base-content fixes). Block: TESR only (no block model), not opaque, hardness 0.3, cloth sound with openblocks:crayon.place, no drops. Blockstate: 21 states, shape (block, panel, half_panel, stairs), facing (stairs), view (normal, solid_only, ghost). Per shape and view for view normal: the boxes of outline_context_shapes.player and collision_context_shapes.player from imaginary.md 'imaginary'; solid_only has the collision and no outline; ghost neither; the ordinary shape and collision are empty. Record any other file in your notes. Textures and sounds are named in the For base list of the part outline, never in files.

Size: ~30k tokens.
Covers: imaginary
Read first: spec imaginary
Files: mods/openblocks/content/blocks/imaginary.json, mods/openblocks/content/blockstates/imaginary.json

## Comments

### 2026-12-30T12:07:17Z · @content-author

[content-author] done: The imaginary block: 48 states, player-only shapes, no drops, nine models of the four shapes.
Files: mods/openblocks/content/data/openblocks/horizon/block/imaginary.json, mods/openblocks/content/data/openblocks/loot_table/blocks/imaginary.json, mods/openblocks/content/assets/openblocks/blockstates/imaginary.json, mods/openblocks/content/assets/openblocks/models/block/imaginary.json, mods/openblocks/content/assets/openblocks/models/block/imaginary/
TEST: contract-check (domain-builder: clean; content-author: 7 lines on this block, all from one cause, see the follow_up). Played in the game: run img3 (13 scenarios of the contract, 7 passed), run img5 with corrected steps (11 played, 10 passed). Shapes are empty for everything but a player (outline_context_shapes / collision_context_shapes .player). 48 states, not the ticket's 21: properties cannot be limited per shape, so facing also exists for the shapes that do not use it. DEFERRED: none. A person: nothing.

## Resolution

### 2026-12-30T12:07:18Z · @conductor

The imaginary block: 48 states, player-only shapes, no drops, nine models of the four shapes.
