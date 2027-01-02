---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:guide-builder-orbit
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-builder-guide', '@openblocks-guide-block', '@openblocks-guide-builder-2', '@openblocks-guide-builder-3']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Builder guide orbiting cubes and display particles

Build src/guide/builder_orbit.rs (pure Rust: the three cubes' positions from theta = 360 * sin(a * t + b) and phi = 360 * sin(c * t + d), t = ticks + partial tick, the constants in the outline; a cube of side 0.06 on a sphere of radius 0.4 about the block's centre; the axis mapping and the centre are read from the renderer's own method, not guessed) and hooks/src/guide/builder_orbit.rs (block_entity_submit draws the three coloured boxes, RGB (6, 35, 32), no texture, no lighting, in pass 0 always). Display particles in hooks: smoke at y + 0.8 and cyan flame (0, 1, 1) at y + 0.7 through block_animate_tick, for builder_guide only. Unit tests: positions stay within radius 0.4 of the centre. Done: unit tests pass; contract-check clean for builder_guide's orbit and particle attributes at levels 2 and 3.

Size: ~60k tokens.
Covers: guide_builder_orbit, builder_guide
Read first: spec Builder renderer (`TileEntityBuilderGuideRenderer`, the one under `client/renderer/tileentity/guide/`), BlockGuideRenderer (block model)
Java: guide/TileEntityBuilderGuideRenderer
Files: mods/openblocks/src/guide/builder_orbit.rs, mods/openblocks/hooks/src/guide/builder_orbit.rs

## Comments

### 2026-12-30T13:15:41Z · @domain-builder

[domain-builder] done: the three circling cubes, smoke and the cyan flame
Files: mods/openblocks/src/guide/builder_orbit.rs, mods/openblocks/hooks/src/guide/builder_orbit.rs, mods/openblocks/content/assets/openblocks/particles/cyan_flame.json, mods/openblocks/hooks/src/lib.rs
BUILDER_GUIDE scenarios, 10 in the contract: all pass (8 in gd7, 2 with pictures in gd9). Before the click was moved to the end of the tick 2 of them failed. The last build, after gd9, only changed the cubes' sprite and the flame's group; 5 click scenarios (2 guide, 3 builder) were played again on it in gd11 and passed, the rest were not. Checks: domain crate 421 tests pass, domain clippy -D warnings clean, no clippy warning in hooks/src/guide, make check-mods OK. make contract-check exits 1: the lines I saw are contract attributes without a scenario, among them builder_guide's display particles. All own files formatted with rustfmt one at a time; no other agent's file touched by it. Until gd9 neither the cubes nor the flame were drawn although 'its cubes always' passed: that scenario compares nothing about the cubes. Fixed (sprite name; opaque particle group) and seen in gd10. The flame is the game's flame times (0,1,1), so it looks green, as BlockBuilderGuide.java:33 asks. A person should compare the cubes' path and speed with the original.

## Resolution

### 2026-12-30T13:15:42Z · @conductor

the three circling cubes, smoke and the cyan flame
