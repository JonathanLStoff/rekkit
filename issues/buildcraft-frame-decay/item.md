---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part05-frame-logic
- mod:buildrust
- role:domain-builder
- step:3
- ticket
blocked_by: ['@buildcraft-engine-glue']
closed: 2026-12-24
---

# buildrust: Frame: decay and collision widening

Frame meta 1 decays on a random tick with a 40 percent chance (nextInt(10) > 5). Frames connect only to pipes and frames. Collision box 0.25..0.75, widened to the face of a frame or pipe neighbour. Done: its scenarios for frame pass at L3 and L4. The conductor has declared the module; power is `crate::power::{Config, Power}`, tanks `rekkit_core::fluid::FluidTank`; copy the shape of src/energy/engine.rs.

Size: ~60k tokens.
Covers: frame
Read first: spec 6.1 Blocks, 2.2 Pipe Network Mechanics
Java: BlockFrame
Files: mods/buildrust/src/factory/frame.rs

## Comments

### 2026-12-24T23:33:46Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
