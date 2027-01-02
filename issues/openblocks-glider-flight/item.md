---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:glider-flight
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-hangglider-hang', '@openblocks-hangglider-hang-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Glider flight numbers (pure Rust, unit tests)

Pure Rust, no engine types: the vertical target (base -0.052 normal, -0.176 sneaking, coefficient 0.4 when the noise is at least 0 else 0.32, floor -0.32), the horizontal push (0.03 normal, 0.1 sneaking, along head yaw plus 90 degrees), the gate (the owner's vertical motion below the last target), the fall-distance reset on a gated tick, and the five-tick vario window counters as plain data. Unit tests for every number of the flight section, the gate both ways, and the no-lift case (noise 0).  Done: cargo test passes for flight.rs; the level-3 scenarios of glider_flight pass at their level.

Size: ~120k tokens.
Covers: glider_flight
Read first: spec flight, hang_glider
Java: EntityHangGlider#func_70071_h_, EntityHangGlider#fixPositions
Files: mods/openblocks/src/glider/flight.rs

## Comments

### 2026-12-30T15:05:15Z · @domain-builder

[domain-builder] done: Flight targets, push, gate and the five-tick window as pure Rust with unit tests
Files: mods/openblocks/src/glider/flight.rs
Targets -0.052 / -0.176, 0.4 up and 0.32 down, floor -0.32, push 0.03 / 0.1 along head yaw + 90, the gate against the last target. A simulation of 100 ticks with the game's gravity and drag gives 5.2 down and about 30 forward upright, 17.6 down and about 100 forward sneaking. The fall distance is reset by the hook (openblocks-hang-glider). No contract of its own exists; its scenarios are in hang_glider.json and are played with openblocks-hang-glider. No velocity guard, as the conductor decided. TEST: cargo test (mods/openblocks, all glider tests) pass, clippy -D warnings clean, contract-check names nothing of these features. CORE-NEEDS: none.

## Resolution

### 2026-12-30T15:05:15Z · @conductor

Flight targets, push, gate and the five-tick window as pure Rust with unit tests
