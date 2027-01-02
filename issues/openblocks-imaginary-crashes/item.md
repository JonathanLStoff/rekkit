---
created: 2026-12-29
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-30
closed_by: conductor
---

# openblocks imaginary: crashes on bad NBT (Uses, Mode, Color, Type)

policy 1: getUses throws on a non-numeric Uses; getMode indexes VALUES[Mode] (crash for Mode >= 8); CrayonMixingRecipe unboxes a null Color; CollisionType.VALUES[Type] crashes on load. The port clamps or ignores bad values.

## Resolution

### 2026-12-30T22:03:41Z · @conductor

Mode::of and the block entity's reader take a default for bad numbers (modes.rs unit test covers them): no crash.
