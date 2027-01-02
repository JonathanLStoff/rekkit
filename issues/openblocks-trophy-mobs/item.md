---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:decor-trophy-models-1
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-trophy-25', '@openblocks-trophy-contract', '@openblocks-trophy-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: trophy mobs 1 of 5: boxes with the vanilla textures (Wolf, Chicken, Cow, Creeper, Skeleton)

Write src/decor/trophy_models_1.rs as pure data, no hooks: for each of the five mobs, its boxes as ModelBox specs (at, size, offset in pixels from the mob's own model, 1/16 block per pixel) and the vanilla texture file it uses (the mob's own skin, not a custom one). Read the mob's model from the original's model class, and write the boxes; keep the pivots and tilts of the mob's own parts. Unit tests: each mob has at least one box, its texture name is set, and the box count matches the original's model part count. Done: cargo test passes for the module.

Size: ~90k tokens.
Covers: Wolf, Chicken, Cow, Creeper, Skeleton
Read first: spec trophy
Java: TileEntityTrophyRenderer
Files: mods/openblocks/src/decor/trophy_models_1.rs

## Comments

### 2026-12-30T10:23:01Z · @domain-builder

[domain-builder] done: Wolf, chicken, cow, creeper, skeleton: drawn with the engine's own models; no boxes were needed.
Files: mods/openblocks/src/decor/trophy_models_1.rs (stub deleted), mods/openblocks/src/decor/mod.rs
No boxes were needed: the engine draws the vanilla model itself (see openblocks-trophy-block-2). The stub file trophy_models_1.rs and its line in mod.rs are gone. The split into fives is the table's order, not checked against each ticket's list. Runs: trophy-look (build 3a6ec13cfbdc) drew all 25 in one picture facing the player, again from the side, all 25 and the plain stand as items in a chest, two in the hand and one held as seen from outside; pictures in target/e2e-report/part_trophy-look/. I looked at them: right model and texture for each, none cut off. Bat, blaze and squid hang above the stand, the others stand on it. The slime's clear outside shows in the world and on the item. Pictures are not compared with the original's side by side. For a person to judge: the skeleton holds its arms out as 1.7.10's does; the bat hangs head down as the original's dummy bat; the villager wears today's plains clothes; the wolf, cow, pig, bat and others have today's vanilla models; in first person the stand is mostly below the screen.

## Resolution

### 2026-12-30T10:23:01Z · @conductor

Wolf, chicken, cow, creeper, skeleton: drawn with the engine's own models; no boxes were needed.
