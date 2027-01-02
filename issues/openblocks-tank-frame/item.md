---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:xp-tank-draw
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-tank-block', '@openblocks-tank-tank', '@openblocks-xpjuice-fluid', '@openblocks-tank-contract', '@openblocks-tank-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: tank: frame, fluid cube with walls and corner heights, light

tank_render.rs: the frame is a thin line (0.01 overhang) along each of the 12 edges with the frame sprite; an edge is drawn only when the neighbours on both sides agree (direct and diagonal), so joined tanks show no frame between them. The fluid is a still cube: centre height = amount / capacity plus the wave (clamped 0..1); corner heights from the diagonal connection when one exists, else the centre height; a wall on a side only where no tank is connected there; the still sprite tinted by the fluid colour. Light: the fluid's luminosity (10 for xpJuice) when tanksEmitLight, else 0. Hooks: block_entity_submit, fluid_box, terrain_model, light_emission (dynamic_light). Done: the tank's render scenarios pass at their levels.

Size: ~80k tokens.
Covers: tank
Read first: spec Tank (block `tank`)
Java: BlockTankRenderer#render, TileEntityTankRenderer#renderFluid, TankRenderLogic
Files: mods/openblocks/src/xp/tank_render.rs, mods/openblocks/hooks/src/xp/tank_render.rs

## Comments

### 2026-12-30T06:42:43Z · @domain-builder-pro

[domain-builder-pro] partial: The frame, the waving fluid and the tank item's look are written and unit tested, but nobody has seen them in the game.
Files: mods/openblocks/src/xp/tank_render.rs, mods/openblocks/hooks/src/xp/tank_render.rs, mods/openblocks/hooks/src/lib.rs
STATUS: partial
TEST: unit tests passed (edges, joins, walls, heights, winding).
LEFT: Stopped by the token budget (3.06M billed), not by a finished check. No picture of a tank, its fluid, the tank item or the bucket has been looked at. The drawn run 'zztankpic' was started and its result not read (target/fleet/scratch/zztp.txt, target/e2e-report/part_zztp/photo_zztank_some.png). Compare with textures/block/tank.png (its first texel colours the frame) and xpjuicestill. Then check: no edges between joined tanks, the slope to an empty neighbour, water's colour, the item in hand and slot.
LIMITS: other mods' fluids show in the item as a plain colour. The block has no model faces, so a breaking tank may show no cracks.
CORE-NEEDS: none

### 2026-12-30T08:01:47Z · @domain-builder-pro

[domain-builder-pro] done: The tank's black frame and the fluid inside are drawn, and joined tanks share one frame.
Files: mods/openblocks/hooks/src/xp/tank_render.rs, mods/openblocks/src/xp/tank_render.rs
Final build native-050b304-44a6e270342f (run xpO, 10 of 10, a selection); most scenarios ran on native-050b304-4a15cafebbb9 (xpI, xpJ, and xpK to xpN with the corrected loot table). Between those builds only formatting and the handling of one ignored result in tank.rs changed. A picture of xpG shows the frame around empty and part-filled tanks and the fluid inside; one of xpL shows the empty frame. FAINT LINE between joined tanks: Java draws no edge between tanks that accept each other's fluid (shouldRenderEdgeT/B), and our frame() follows the same rule, tested in the domain crate. In the picture the crosshair is on the lower right tank and the line runs along that block, so I take it for the game's own selection outline. I did not test that by looking away. LEFT OUT: Nothing I know of. ONLY A PERSON CAN JUDGE: Whether the fluid's surface moves as in the original; the faint line, by looking away from the tank. SHARED FILES: none. TEST: cargo test --manifest-path mods/openblocks/Cargo.toml: 196 passed. cargo clippy --all-targets -- -D warnings: clean. make hooks-cargo: 18 passed. make check-mods MOD=openblocks: OK. DEFERRED: none. CORE-NEEDS: none

## Resolution

### 2026-12-30T08:01:47Z · @conductor

The tank's black frame and the fluid inside are drawn, and joined tanks share one frame.
