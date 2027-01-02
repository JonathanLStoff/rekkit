---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:world-cannon-render
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-cannon-aim']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Cannon: model, recoil and aim line

The cannon's TESR: the four model parts with openblocks:textures/models/cannon.png, the translate and rotate (180 - yaw, then 180 about X), the 12-tick recoil keyframes and the shooter and wheel offsets, the 200-point aim line drawn only while the player holds the pointer (base's pointer item), and the 32-block render box. Done: make contract-check is clean for cannon and its level 5 scenarios pass.

Size: ~90k tokens.
Covers: cannon
Read first: spec cannon model and aim line (part of `cannon`)
Java: TileEntityCannonRenderer#func_147500_a, ModelCannon#render
Files: mods/openblocks/src/world/cannon_render.rs, mods/openblocks/hooks/src/world/cannon_render.rs

## Comments

### 2026-12-30T10:22:15Z · @domain-builder

[domain-builder] done: The cannon drawn from its four parts, with recoil, and its aim line while the pointer is held.
Files: mods/openblocks/src/world/cannon_render.rs, mods/openblocks/hooks/src/world/cannon_render.rs, mods/openblocks/hooks/src/lib.rs
PLAYED: the model after a chunk reload and the aim line pass as written (run wc2). PICTURES (wc2, looked at): three cannons at pitch 0/45/80 and yaw 0/90/-135 beside each other, six moments of the recoil with smoke, the three aim lines, each from its cannon in its own direction.
The line is 2 pixels wide: the original sets no width, and the game's block outline leaves 2 behind. It is drawn with the world's lines (render_level_stage, forwarded in lib.rs) and hidden behind blocks.

## Resolution

### 2026-12-30T10:22:15Z · @conductor

The cannon drawn from its four parts, with recoil, and its aim line while the pointer is held.
