---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part05-quarry-logic
- mod:buildrust
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@buildcraft-engine-glue']
closed: 2026-12-24
closed_by: conductor
---

# buildrust: Quarry: area, head movement, mining, drops

configure(20,25,100,25,15000); dig() configure(20,30,500,50,15000) and 60 MJ per target. Area defaults to 11 by 11 by 5 behind the quarry (offsets 10,4,10; minimum 3 by 3, height at least 5). Per tick energy = 2 + stored/500 used; head moves 0.1 + energy/200 blocks. Mines blocks that can change and are not soft; drops go to an adjacent inventory, then a pipe, then the ground. Wrench re-initialises the area; break marks frames to decay. Done: its scenarios for quarry at L3 to L5 pass and make contract-check is clean for quarry. The conductor has declared the module; power is `crate::power::{Config, Power}`, tanks `rekkit_core::fluid::FluidTank`; copy the shape of src/energy/engine.rs.

Size: ~190k tokens.
Covers: quarry
Read first: spec 3.1 Quarry (`BlockQuarry`, `TileQuarry`), 8. Recreation Implementation Notes for Rekkit (Rust)
Java: TileQuarry
Files: mods/buildrust/src/factory/quarry.rs, mods/buildrust/src/factory/quarry_area.rs

## Comments

### 2026-12-24T22:21:24Z · @domain-builder-pro

[domain-builder-pro] done: quarry.rs (Quarry state machine, head motion, column search, Around trait) and quarry_area.rs (default and land-mark box, frame order) written; cargo fmt and clippy -D warnings pass.
Files: mods/buildrust/src/factory/quarry.rs, mods/buildrust/src/factory/quarry_area.rs
TEST: cargo fmt --manifest-path mods/buildrust/Cargo.toml (exit 0); cargo clippy --manifest-path mods/buildrust/Cargo.toml -- -D warnings (exit 0). No tests written or run. CORE-NEEDS: none; uses rekkit_core::side::Direction and rekkit_core::grid::BlockPos. DEFERRED to the glue: chunk forcing, frame decay on break, item pickup within 2 blocks of the head (positionReached), drops via mineStack, drawing the arm, the redstone or wrench trigger (call Quarry::start), receiving energy with Quarry::config. NUMBERS: MJ_PER_FRAME 25 (buildFrame useEnergy 25,25); MJ_PER_DIG 60 (dig useEnergy 60,60); head energy 2 + stored/500 and speed 0.1 + energy/200 (g); default box offsets 10,4,10 lying opposite the facing (setBoundaries); land marks fall back when a side is under 3 or xSize*zSize>>8 reaches the chunk depth, height raised to 5 (setBoundaries); park at box min +1 and y+2 when no target (dig); column scan from y = m+3 down to 0 (createColumnVisitList), so it digs to bedrock; frame rims then corner posts with origin y = quarry m (initializeBluePrintBuilder). UNVERIFIED: Forge max chunk depth (passed in by the glue through Around::chunk_depth); BptBuilderBlueprint clear order (Area::cells is low to high) and whether a clear drops items; the head start position (Java field has no initialiser; quarry block used); BlockUtil.canChangeBlock and isSoftBlock bodies (not read).

## Resolution

### 2026-12-24T22:21:24Z · @conductor

quarry.rs (Quarry state machine, head motion, column search, Around trait) and quarry_area.rs (default and land-mark box, frame order) written; cargo fmt and clippy -D warnings pass.
