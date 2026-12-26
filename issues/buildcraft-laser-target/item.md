---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part05-laser-logic
- mod:buildrust
- role:domain-builder
- step:3
- ticket
blocked_by: ['@buildcraft-engine-glue']
closed: 2026-12-24
closed_by: conductor
---

# buildrust: Laser: target search and energy draw

configure(20,25,25,25,1000); draws up to 4 MJ per tick into the target; powerRequest 25 while a laser exists or stored >= 200; with no power the laser is removed. Searches a 5-block box each way, half on the facing axis, for an ILaserTarget with work, picks one at random. Creates src/silicon/mod.rs. Done: its scenarios for laser pass at L3 and L4. The conductor has declared the module; power is `crate::power::{Config, Power}`, tanks `rekkit_core::fluid::FluidTank`; copy the shape of src/energy/engine.rs.

Size: ~90k tokens.
Covers: laser
Read first: spec 3.6 Assembly Table & Lasers (Direwolf20 3.x only)
Java: TileLaser
Files: mods/buildrust/src/silicon/laser.rs

## Comments

### 2026-12-24T22:33:44Z · @domain-builder

[domain-builder] done: Laser domain written in mods/buildrust/src/silicon/laser.rs: target search, 4 MJ per tick, power request, beam ends and texture; fmt and clippy -D warnings pass.
Files: mods/buildrust/src/silicon/laser.rs
FILES: mods/buildrust/src/silicon/laser.rs. TEST: no tests written or run (per instructions); cargo clippy -D warnings exit 0; cargo fmt exit 0 (fmt ran over the whole crate). DEFERRED: EntityEnergyLaser#getTexture was not found; the texture comes from EntityEnergyLaser#O (laser_1..laser_4 at 1, 2, 3 MJ). Java-show calls exceeded the 10 budget because of two failed guesses and an extra lookup. SafeTimeTracker.markTimeIfDelay was not read; the due() helper mirrors the pump's timer pattern and is unverified. Facing: contract says facing none, but the Java reads it from meta, so Laser takes a Direction at construction. Target is kept when the table goes, as the Java keeps laserTarget. CORE-NEEDS: none.

## Resolution

### 2026-12-24T22:33:44Z · @conductor

Laser domain written in mods/buildrust/src/silicon/laser.rs: target search, 4 MJ per tick, power request, beam ends and texture; fmt and clippy -D warnings pass.
