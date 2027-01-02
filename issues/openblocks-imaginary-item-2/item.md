---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:imaginary-item
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@openblocks-imaginary-item', '@openblocks-imaginary-modes', '@openblocks-imaginary-block-3', '@openblocks-imaginary-block', '@openblocks-imaginary-block-2', '@openblocks-pencil-crayon', '@openblocks-pencil-crayon-2', '@openblocks-serious-glasses', '@openblocks-serious-glasses-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: imaginary item: placing, modes, uses, pick, crafting remainder

The item over the modes ticket's pure code. Placing (use_item_on_block): refused at build height limit for solid, without edit rights, with an entity in the way, with uses <= 0 (stack to 0) or uses < cost; else the block goes beside the clicked face (unless the clicked block is replaceable), block meta = damage, the block entity gets colour (crayon only), inversion and the shape of the mode (stairs facing from the yaw, via get2dOrientation). Sound openblocks:crayon.place at 0.75 volume and 0.8 pitch. After placing: uses minus cost outside creative, stack to 0 at 0; creative keeps. Sneak right click in the air cycles the mode (chat openblocks.misc.mode.<name>). Pick (clone_item_stack, block part): the block's item with its colour and full uses, creative only; survival makes nothing. Crafting remainder (crafting_remainder): a copy with uses - 1, none at 0. Done: the item's placing and mode steps pass their scenarios at levels 1 and 3 in the game; no duplication in survival.

Size: ~120k tokens.
Covers: imaginary, imaginary_pick
Read first: spec imaginary_item, imaginary_pick
Java: ItemImaginary#func_77648_a, ItemImaginary#func_77659_a, ItemImaginary#afterBlockPlaced, TileEntityImaginary#getPickBlock
Files: mods/openblocks/src/imaginary/item.rs, mods/openblocks/hooks/src/imaginary/item.rs

## Comments

### 2026-12-30T12:07:30Z · @domain-builder

[domain-builder] done: Placing, mode change, uses, pick block and crafting remainder of the pencil and the crayon.
Files: mods/openblocks/src/imaginary/item.rs, mods/openblocks/hooks/src/imaginary/item.rs, mods/openblocks/hooks/src/imaginary/block_entity.rs, mods/openblocks/hooks/src/lib.rs
TEST: contract imaginary, 29 scenarios: 19 passed as written, 10 with corrected steps (runs img3, img4, img5, img20, img22; the placing ones again on the last code in img20 and img22). FOUND AND FIXED in play: a refused placing (0.4 uses) fell through to the engine, which then placed a plain block. Pick block: creative gives the crayon with its colour and 10 uses, survival nothing (own steps, img24). NOT PLAYED: the height limit and a player without edit rights (in the code only). LEFT OUT: imaginary.numberOfUses reaches pick block only; the recipes and the creative tab have 10 in their files. DEFERRED: none.

## Resolution

### 2026-12-30T12:07:30Z · @conductor

Placing, mode change, uses, pick block and crafting remainder of the pencil and the crayon.
