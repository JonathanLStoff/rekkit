---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:guide-block-model
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-guide-data', '@openblocks-builder-guide', '@openblocks-guide-builder-2', '@openblocks-guide-builder-3']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Guide block model: centre cube, twelve orientations, inventory view

Build src/guide/block_model.rs (pure Rust: the twelve orientations of the block's state mapped to the model's rotation, the centre cube element 0.375 .. 0.625 on each axis with the centre icon of its block) and hooks/src/guide/block_model.rs (the model's use for the world and the inventory view: the centre cube and the base with no bounds in the inventory). Unit tests: each of the twelve orientations maps to a rotation and the centre cube stays centred for every one. The model's textures are named in For base and are not edited here. Done: unit tests pass; contract-check clean for guide and builder_guide's model attributes at levels 1 and 2.

Size: ~60k tokens.
Covers: guide, builder_guide
Read first: spec BlockGuideRenderer (block model), guide, builder_guide
Java: BlockGuideRenderer
Files: mods/openblocks/src/guide/block_model.rs, mods/openblocks/hooks/src/guide/block_model.rs

## Resolution

### 2026-12-30T13:29:27Z · @conductor

Built with the guide-block bead (src/guide/block_model.rs, unit tests for all twelve states); textures looked at in gd1 and gd10.
