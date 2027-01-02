---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:decor-trophy-draw
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-trophy-block', '@openblocks-trophy-mobs', '@openblocks-trophy-mobs-2', '@openblocks-trophy-mobs-3', '@openblocks-trophy-mobs-4', '@openblocks-trophy-mobs-5', '@openblocks-trophy-contract', '@openblocks-trophy-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: trophy: block entity draw (the mob at its scale and offset) and the item's view

Write src/decor/trophy_draw.rs and hooks/src/decor/trophy_draw.rs: block_entity_submit draws the kind's model (the model_part list of the five model tickets, through the standalone model host and rekkit_hooks::model_box) at the block centre, lifted by the kind's vertical offset plus 0.2, turned by the facing, scaled by the kind's scale; with no kind set, nothing. The item's view in the inventory and in hand (ItemRendererTrophy): the block drawn, then the mob at (0, -0.5, 0) turned 270 degrees, moved to (0.5, 0.7, 0.5) in hand first. Every hook checks its openblocks: namespace first. Done: make contract-check is clean for trophy and the L3 draw scenarios pass.

Size: ~90k tokens.
Covers: trophy
Read first: spec trophy
Java: TileEntityTrophyRenderer, ItemRendererTrophy
Files: mods/openblocks/src/decor/trophy_draw.rs, mods/openblocks/hooks/src/decor/trophy_draw.rs

## Comments

### 2026-12-30T10:22:24Z · @domain-builder

[domain-builder] done: All 25 mobs are drawn with the engine's own baked models, in the world and, through model files written from the same drawing, as items.
Files: mods/openblocks/src/decor/trophy_draw.rs, mods/openblocks/hooks/src/decor/trophy_draw.rs, mods/openblocks/hooks/src/decor/trophy_item_models.rs, mods/openblocks/hooks/src/decor/mod.rs, mods/openblocks/hooks/src/lib.rs
The engine can draw a vanilla mob's model from a block entity (ClientHost::bake_layer, BlockEntityDrawContext::model_part). Items can only show model files, so an ignored test writes them; its head comment has the command. They are fixed copies of this game version's models: run it again after a version update. Runs: trophy-look (build 3a6ec13cfbdc) drew all 25 in one picture facing the player, again from the side, all 25 and the plain stand as items in a chest, two in the hand and one held as seen from outside; pictures in target/e2e-report/part_trophy-look/. I looked at them: right model and texture for each, none cut off. Bat, blaze and squid hang above the stand, the others stand on it. The slime's clear outside shows in the world and on the item. Pictures are not compared with the original's side by side. For a person to judge: the skeleton holds its arms out as 1.7.10's does; the bat hangs head down as the original's dummy bat; the villager wears today's plains clothes; the wolf, cow, pig, bat and others have today's vanilla models; in first person the stand is mostly below the screen.

## Resolution

### 2026-12-30T10:22:24Z · @conductor

All 25 mobs are drawn with the engine's own baked models, in the world and, through model files written from the same drawing, as items.
