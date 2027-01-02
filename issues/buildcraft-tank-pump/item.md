---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part05-tank-pump-logic
- mod:buildrust
- role:domain-builder
- step:3
- ticket
blocked_by: ['@buildcraft-engine-glue']
closed: 2026-12-24
closed_by: conductor
---

# buildrust: Tank and pump: liquid storage and flood fill

Tank: 16000 mB, moves liquid below. Pump: 1000 mB store, configure(20,1,10,10,100), 10 MJ per pumped block, flood fill of the same liquid with horizontal radius 64 (dx^2 + dz^2 > 4096 excluded), rescan every 100 ticks, tube lowers 0.01 per tick, outputs to an adjacent tank, optional removal of water sources. Creates src/factory/mod.rs for the other factory tickets. Done: its scenarios for tank and pump pass at L3 and L4. The conductor has declared the module; power is `crate::power::{Config, Power}`, tanks `rekkit_core::fluid::FluidTank`; copy the shape of src/energy/engine.rs.

Size: ~110k tokens.
Covers: tank, pump
Read first: spec 3.3 Pump (`BlockPump`, `TilePump`), 4. World Generation & Fluids
Java: TilePump, TileTank#moveLiquidBelow
Files: mods/buildrust/src/factory/tank.rs, mods/buildrust/src/factory/pump.rs

## Comments

### 2026-12-24T22:15:02Z · @domain-builder

[domain-builder] done: Tank column functions and Pump state with tick, flood fill, take, rescan and offer; fmt and clippy -D warnings pass.
Files: mods/buildrust/src/factory/tank.rs, mods/buildrust/src/factory/pump.rs
TEST: no tests written or run, per instruction. CLIPPY: cargo clippy --manifest-path mods/buildrust/Cargo.toml -- -D warnings, exit 0. FMT: cargo fmt exit 0. DEFERRED: none of the spec items; the glue (block entity, tube entity, neighbour closure, clearing the block on Take, the bucket and right-click tank fill) is not in the domain. CORE-NEEDS: none; uses rekkit_core fluid::FluidTank/FluidStack and grid::BlockPos, power::{config, Power}. Numbers: TANK_MB 1000 (TilePump.MAX_LIQUID); MJ_PER_BLOCK 10 (TilePump.g useEnergy(10,10)); TUBE_SPEED 0.01 (TilePump.g tube.u - 0.01); RESCAN_EVERY 100 (TilePump.g G % 100); RADIUS_SQ 4096 (addToPumpIfLiquid); CAPACITY_MB 16000 (ticket, TileTank constructor not read). Not read: Utils.liquidFromBlockId (BLOCK_MB 1000 inferred from a bucket); amq.E.cm taken as still water; BlockIndex compare order (BTreeSet on x,y,z used); TileTank tick order for settle (bottom first chosen).

## Resolution

### 2026-12-24T22:15:02Z · @conductor

Tank column functions and Pump state with tick, flood fill, take, rescan and offer; fmt and clippy -D warnings pass.
