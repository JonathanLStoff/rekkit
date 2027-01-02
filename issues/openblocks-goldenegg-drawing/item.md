---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:egg-goldenegg-draw
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-goldenegg-block-2', '@openblocks-goldenegg-block', '@openblocks-goldenegg-contract', '@openblocks-goldenegg-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: goldenegg: drawing the egg at each stage

The tile entity renderer of the golden egg, client side. golden_egg_draw.rs: the six-box egg model with texture egg.png (128 by 64), flipped to hang from the block top and raised by progress times 5 blocks; the spin per stage; the brightness ramp 128 to 255; in FLOATING, FALLING and EXPLODING the additive phantom copy and the star of up to 60 beams (seed 432, fade from progress 0.8). hooks/src/egg/golden_egg_draw.rs: block_entity_submit with BlockEntityDrawContext (model_part, quad, rotate_about) and a bounding box covering the whole column. The client's spin and progress are not saved. Done: each stage looks as the spec's table says in the game, the star and phantom show only in the three stages, and the egg is never drawn as a vanilla or swapped texture.

Size: ~100k tokens.
Covers: goldenegg
Read first: spec goldenegg: drawing, Engine features
Java: TileEntityGoldenEggRenderer:13-111, ModelEgg:6-30
Files: mods/openblocks/src/egg/golden_egg_draw.rs, mods/openblocks/hooks/src/egg/golden_egg_draw.rs

## Comments

### 2026-12-31T03:15:09Z · @domain-builder

[domain-builder] partial: egg, ghost and star written; not yet proven in the game
Files: mods/openblocks/src/egg/golden_egg_draw.rs, mods/openblocks/hooks/src/egg/golden_egg_draw.rs, mods/openblocks/content/assets/openblocks/shaders/pipeline/egg_star.wgsl
Interim report: build 1 (native-050b304-33ff4df87b12) is made, run egg_u1 is still going, no result read yet. Nothing is claimed as passed.

## Resolution

### 2026-12-31T04:40:47Z · @conductor

In e6a6868c7. Compared with TileEntityGoldenEggRenderer and ModelEgg; passed in eg4, eg5; photos looked at.
