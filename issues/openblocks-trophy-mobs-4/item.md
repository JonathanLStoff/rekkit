---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:decor-trophy-models-4
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-trophy-25', '@openblocks-trophy-contract', '@openblocks-trophy-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: trophy mobs 4 of 5: boxes with the vanilla textures (CaveSpider, Slime, Ghast, Enderman, LavaSlime)

Write src/decor/trophy_models_4.rs as pure data, no hooks: for each of the five mobs, its boxes as ModelBox specs (at, size, offset in pixels, 1/16 block per pixel), its pivots and tilts, and the vanilla texture file it uses. The slime and the lava slime are the size 1 cube, the ghast's texture is its own. Unit tests: each mob has at least one box, its texture name is set, and the box count matches the original's model part count. Done: cargo test passes for the module.

Size: ~90k tokens.
Covers: CaveSpider, Slime, Ghast, Enderman, LavaSlime
Read first: spec trophy
Java: TileEntityTrophyRenderer
Files: mods/openblocks/src/decor/trophy_models_4.rs

## Comments

### 2026-12-30T10:22:56Z · @domain-builder

[domain-builder] done: Cave spider, slime, ghast, enderman, magma cube: drawn with the engine's own models; no boxes were needed.
Files: mods/openblocks/src/decor/trophy_models_4.rs (stub deleted), mods/openblocks/src/decor/mod.rs
No boxes were needed: the engine draws the vanilla model itself (see openblocks-trophy-block-2). The stub file trophy_models_4.rs and its line in mod.rs are gone. The split into fives is the table's order, not checked against each ticket's list. Runs: trophy-look (build 3a6ec13cfbdc) drew all 25 in one picture facing the player, again from the side, all 25 and the plain stand as items in a chest, two in the hand and one held as seen from outside; pictures in target/e2e-report/part_trophy-look/. I looked at them: right model and texture for each, none cut off. Bat, blaze and squid hang above the stand, the others stand on it. The slime's clear outside shows in the world and on the item. Pictures are not compared with the original's side by side. For a person to judge: the skeleton holds its arms out as 1.7.10's does; the bat hangs head down as the original's dummy bat; the villager wears today's plains clothes; the wolf, cow, pig, bat and others have today's vanilla models; in first person the stand is mostly below the screen.

## Resolution

### 2026-12-30T10:22:56Z · @conductor

Cave spider, slime, ghast, enderman, magma cube: drawn with the engine's own models; no boxes were needed.
