---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:machines-autoanvil-drawing
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@openblocks-autoanvil-block']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: autoanvil: drawing (renderer, model)

ModelAutoAnvil: four stacked parts always drawn (base 16 by 6 by 10, neck 8 by 5 by 4, top 10 by 1 by 8, cap 14 by 4 by 12) with the renderer moving it up 1 block, turning it 180 degrees about x and by minus the block orientation about y. Texture openblocks:textures/models/autoanvil.png, 128 by 32. Done: L3 scenario for the four parts and orientation passes.

Size: ~90k tokens.
Covers: autoanvil
Read first: spec autoanvil
Java: ModelAutoAnvil
Files: mods/openblocks/src/machines/autoanvil_render.rs

## Comments

### 2026-12-30T22:41:57Z · @domain-builder-pro

[domain-builder-pro] done: The four boxes of ModelAutoAnvil, turned with the axis.
Files: mods/openblocks/src/machines/autoanvil_render.rs, mods/openblocks/hooks/src/machines/autoanvil_draw.rs
Played on build native-050b304-64541d090d4b, whose machine sources were compared with the tree and are the same. Passed: ad1 (picture changes with the axis), ad2 (front and back). Looked at from two sides on both axes, in the tab, slot and hand: thin, its own texture, nothing missing. The outline is the full cube, as in the original.

## Resolution

### 2026-12-30T22:41:57Z · @conductor

The four boxes of ModelAutoAnvil, turned with the axis.
