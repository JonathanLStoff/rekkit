---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: a levitator must end another levitator's column

Severity medium. Owner: hook-engineer. Port: mods/thaumrust_3/hooks/src/glue/blocks/arcane_levitator.rs, measure() (is_solid_render), with src/arcane_levitator.rs:49-58 Range::measure. Java: TileLifter:33 and :45 stop at World.s (isBlockOpaqueCube); BlockLifter:28-30 overrides only b() (renderAsNormalBlock), so c() (isOpaqueCube; BlockMagicalLeaves:223 shows which is which) stays true and a levitator is opaque. In a stack only the top one lifts and only the bottom one cushions, with the longer range. The port's block has the template minecraft:glass, so by reading is_solid_render is false for it and every levitator of a stack acts through the others: n times 0.1 upward speed a tick, 0.9^n cushioning and n times the vis. Not run in the game. Fix: count a levitator as solid in measure(), and add a test with a stack of two.

## Resolution

### 2026-12-28T21:52:24Z · @conductor

In tc3-blocks-points.
