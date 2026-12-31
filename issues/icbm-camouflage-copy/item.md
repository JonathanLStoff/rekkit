---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:contraption-camouflage-logic
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-contracts-contraption', '@icbm-contracts-contraption-2', '@icbm-content-proximity']
---

# rustbm: Camouflage: copy, texture, colour, collision and EMP

Pure Rust in src/camouflage.rs: the copy rule (full cube, render type 0 or 31), the per-side texture (flag, copied block, own texture), the grass colour average and the kept quirk (x passed as z), the collision flag (getCollisionBoundingBoxFromPool null when off; the outline always shows), the EMP reset, and the saved state. Glue in hooks/src/glue/camouflage.rs: the block and tile hooks and the render id, leaving the renderer to its own slice. Done: contract-check is clean for camouflage; its level 1 to 7 scenarios pass.

Size: ~120k tokens.
Covers: camouflage
Read first: spec Contraption: Camouflage
Java: BYinXing#onMachineActivated, BYinXing#d, BYinXing#b, BYinXing#onEMP, TYinXing#setFangGe, TYinXing#a
Files: mods/icbm/src/camouflage.rs, mods/icbm/hooks/src/glue/camouflage.rs
