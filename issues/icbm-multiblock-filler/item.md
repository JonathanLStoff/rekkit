---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:base-multiblock-filler
- mod:icbm
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@icbm-contracts-contraption', '@icbm-contracts-contraption-2']
---

# rustbm: Multiblock filler (bJia): click, break, pick, save

The filler block on the 26.4.1 side through rekkit_core::multiblock: a full-cube hitbox with no model, click forwarded to the main block's onActivated (no fall-through), break calls the main's onDestroy then drops nothing, pick returns the main block's item, hardness 0.8, mainBlockPosition saved in NBT with the null guard. Done: make contract-check clean for multiblock_filler; its levels 1, 3, 4 and 5 scenarios pass.

Size: ~80k tokens.
Covers: multiblock_filler
Read first: spec Base: BlockMulti and TileEntityMulti (multiblock filler, bJia)
Java: BlockMulti#makeFakeBlock, BlockMulti#getPickBlock, TileEntityMulti#onBlockRemoval, TileEntityMulti#onBlockActivated, TileEntityMulti#b
Files: mods/icbm/hooks/src/glue/multiblock_filler.rs
