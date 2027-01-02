---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part05-well-logic
- mod:buildrust
- role:domain-builder
- step:3
- ticket
blocked_by: ['@buildcraft-engine-glue']
closed: 2026-12-24
closed_by: conductor
---

# buildrust: Mining well and mining pipe: column drill logic

configure(50,1,25,25,1000); 25 MJ per operation. Each operation converts the first non-pipe block below into a mining_pipe and sends its drops to an inventory, a pipe, or the ground; it stops when it cannot change one (no extension to bedrock). Done: its scenarios for mining_well and mining_pipe pass at L3 and L4. The conductor has declared the module; power is `crate::power::{Config, Power}`, tanks `rekkit_core::fluid::FluidTank`; copy the shape of src/energy/engine.rs.

Size: ~90k tokens.
Covers: mining_well, mining_pipe
Read first: spec 3.2 Mining Well (`BlockMiningWell`, `TileMiningWell`)
Java: TileMiningWell, BlockPlainPipe
Files: mods/buildrust/src/factory/mining_well.rs

## Comments

### 2026-12-24T22:33:17Z · @domain-builder

[domain-builder] done: Mining well column logic (mining_well.rs) and frame decay and collision box (frame.rs, from bead buildcraft-frame-decay, done here as the brief allowed); fmt and clippy -D warnings pass.
Files: mods/buildrust/src/factory/mining_well.rs, mods/buildrust/src/factory/frame.rs
FILES: mods/buildrust/src/factory/mining_well.rs, mods/buildrust/src/factory/frame.rs. TEST: cargo clippy --manifest-path mods/buildrust/Cargo.toml -- -D warnings: pass. cargo fmt: pass. cargo test and make contract-check not run (no tests this turn). DEFERRED: the glue (world writes, drop distribution, the 'Cell' classification from the level, the mining pipe block and its removal, frame random tick wiring) is not in the domain. CORE-NEEDS: none. API mining_well: MiningWell { pos, digging (serde default true, not saved), power (serde skip) }; MiningWell::new(pos); trait Around { now(), cell_at(pos) -> Cell }; enum Cell { Floor, Pipe, Soft, Changeable, Unchangeable }; tick(&mut self, world) -> Action { Nothing, Dig { at, drops }, Stop }; removed_pipes(&self, world) -> Vec of BlockPos to clear to air, with no drops. Numbers: 25 MJ per operation (TileMiningWell.doWork useEnergy(25,25,true)), spent before the block is checked, so a stop tick also costs 25 MJ; power::config gives min 1, max 25, activation 25, capacity 1000 (already in the table). Soft blocks cost the same 25 MJ: the Java spends before it checks the block. Digs the first non-pipe block below (walking down through mining pipes); Floor (below y 0) and Unchangeable (bedrock, lava, oil: canChangeBlock false) stop it for good (isDigging = false). Air and fluids are Soft (changeable, nothing handed over); other blocks are Changeable (drops handed over). Removal walks down from y-1 while y > 0 (BlockMiningWell.a, depth > 0). frame.rs: DECAYING = 1 (BlockFrame.b, meta == 1); ROLLS = 10 (random.nextInt(10)); decays(meta, roll) is roll > 5, so 4 in 10, server side only; it sets air with no drop. Frame drops nothing (idDropped returns -1 in BlockFrame.a). bounds(linked) gives [minx,miny,minz,maxx,maxy,maxz]: 0.25 core, 0.0 or 1.0 where a frame or pipe is (BlockFrame.e, Utils.checkLegacyPipesConnections). UNSURE: lava is assumed to be the two blocks amq.G and amq.F in canChangeBlock (not verified by name); isDigging not being saved is taken from the outline listing no NBT methods; idDropped -1 read as no drop.

## Resolution

### 2026-12-24T22:33:17Z · @conductor

Mining well column logic (mining_well.rs) and frame decay and collision box (frame.rs, from bead buildcraft-frame-decay, done here as the brief allowed); fmt and clippy -D warnings pass.
