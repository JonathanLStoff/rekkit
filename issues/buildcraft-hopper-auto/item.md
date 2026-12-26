---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part05-hopper-autowb-logic
- mod:buildrust
- role:domain-builder
- step:3
- ticket
blocked_by: ['@buildcraft-engine-glue']
closed: 2026-12-24
closed_by: conductor
---

# buildrust: Hopper and auto workbench logic

Hopper: 4 slots of stack 64, every 5 ticks moves one item into the block below. Auto workbench: a 9-slot 3x3 recipe grid, materials pulled from neighbouring inventories (not stored), crafts when every input is supplied, result to (124,35). Done: its scenarios for hopper and auto_workbench pass at L3 and L4. The conductor has declared the module; power is `crate::power::{Config, Power}`, tanks `rekkit_core::fluid::FluidTank`; copy the shape of src/energy/engine.rs.

Size: ~130k tokens.
Covers: hopper, auto_workbench
Read first: spec 3.5 Auto Workbench (`BlockAutoWorkbench`, `TileAutoWorkbench`), 6.1 Blocks
Java: TileHopper, TileAutoWorkbench
Files: mods/buildrust/src/factory/hopper.rs, mods/buildrust/src/factory/auto_workbench.rs

## Comments

### 2026-12-24T22:29:58Z · @domain-builder

[domain-builder] done: hopper.rs (pick: 4 slots, 64 each, every 5 ticks, first slot the block below takes) and auto_workbench.rs (plan over 9-slot grid and neighbours, leftover for containers, crafts for pulls) written; fmt and clippy -D warnings pass.
Files: mods/buildrust/src/factory/hopper.rs, mods/buildrust/src/factory/auto_workbench.rs
STATUS: done. FILES: hopper.rs, auto_workbench.rs. TEST: cargo fmt exit 0; cargo clippy --manifest-path mods/buildrust/Cargo.toml -- -D warnings exit 0. No tests written or run, per instructions. DEFERRED: the glue must supply the damageable() test (rekkit_core ItemStack has no max durability) and the container item for each consumed stack; neighbours must be passed in probe order WEST, EAST, DOWN, UP, NORTH, SOUTH; the result slot (124,35) is not in stackList and the container class (ContainerAutoWorkbench) was not read. CORE-NEEDS: an item-registry query for max durability and container item (getContainerItemStack), since ItemStack carries neither.

## Resolution

### 2026-12-24T22:29:59Z · @conductor

hopper.rs (pick: 4 slots, 64 each, every 5 ticks, first slot the block below takes) and auto_workbench.rs (plan over 9-slot grid and neighbours, leftover for containers, crafts for pulls) written; fmt
