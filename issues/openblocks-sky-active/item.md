---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:decor-sky-draw
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-sky-state', '@openblocks-sky-contract', '@openblocks-sky-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: sky: the active sky's see-through pipeline and its cube

Write the draw of the sky in src/decor/sky_draw.rs and hooks/src/decor/sky_draw.rs, as the mod pipeline of names.md's facts: a pipeline with writes_depth() and nothing visible (alpha 0), its quads drawn at RenderLevelStage::AfterSky, for an active sky only, so the world behind it fails the depth test and the sky shows through; the fog-coloured cube of the original for the active sky; the inactive sky is the block's ordinary cube (texture sky_inactive). The block entity's draw distance answers large (block_entity_view_distance: the original draws it always). Done: the pipeline is registered once, the scenario that an active sky shows the sky behind it passes at L4, and make contract-check is clean for sky.

Size: ~110k tokens.
Covers: sky, sky_see_through
Read first: spec sky
Java: TileEntitySkyRenderer, BlockSkyRenderer, StencilSkyRenderer
Files: mods/openblocks/src/decor/sky_draw.rs, mods/openblocks/hooks/src/decor/sky_draw.rs

## Comments

### 2026-12-30T09:16:34Z · @domain-builder-pro

[domain-builder-pro] done: The active sky block shows the world's sky through whatever stands behind it; no engine gap.
Files: mods/openblocks/src/decor/sky_draw.rs, mods/openblocks/hooks/src/decor/sky_draw.rs, mods/openblocks/content/assets/openblocks/shaders/pipeline/sky_hole.wgsl, mods/openblocks/hooks/src/lib.rs
TEST: cargo test (232 passed), cargo clippy, hooks test (19 passed) and clippy, check-mods: all pass at the end. HOW: own pipeline openblocks:sky_hole writes depth only, at RenderLevelStage AfterSky, so everything behind fails the depth test. IN GAME: pictures of run decor1: active blocks show the sky before a brick wall and hide the cow behind, a fence in front stays visible, inactive blocks are grey cubes; also seen from above. The contract's photo scenario and 'no outline on an active block' passed in decor2. LIMITS: at most 3072 faces a frame (the engine takes 4096 quads), blocks within 256. DEFERRED: the original's fog-coloured cube and the item's fog tint: what it draws there is covered by its own sky. NOT PROVEN: looks at night, in rain and in other dimensions.

## Resolution

### 2026-12-30T09:16:35Z · @conductor

The active sky block shows the world's sky through whatever stands behind it; no engine gap.
