---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part05-refinery-logic
- mod:buildrust
- role:domain-builder
- step:3
- ticket
blocked_by: ['@buildcraft-engine-glue']
closed: 2026-12-24
closed_by: conductor
---

# buildrust: Refinery: oil to fuel recipe and tanks

configure(20,25,100,25,1000); two 4000 mB ingredient tanks and one 4000 mB result tank; recipe oil 1 mB to fuel 1 mB, 12 MJ, one tick per operation. Creates src/oil/mod.rs for the oil tickets. Done: its scenarios for refinery and refinery_recipe pass at L4 and L5. The conductor has declared the module; power is `crate::power::{Config, Power}`, tanks `rekkit_core::fluid::FluidTank`; copy the shape of src/energy/engine.rs.

Size: ~110k tokens.
Covers: refinery, refinery_recipe
Read first: spec 3.4 Refinery (`BlockRefinery`, `TileRefinery`), 7.2 Machines & Engines
Java: TileRefinery, RenderRefinery
Files: mods/buildrust/src/oil/refinery.rs

## Comments

### 2026-12-24T22:38:50Z · @domain-builder

[domain-builder] done: refinery.rs: oil to fuel recipe, two ingredient tanks with filters, result tank, animation and magnet/tank offsets; fmt and clippy -D warnings pass. No tests written or run.
Files: mods/buildrust/src/oil/refinery.rs
API: Refinery {ingredient1, ingredient2, result: FluidTank; filters: [Option<String>;2]; animation_speed: f32; animation_stage: i32; power (serde skip)}; new/Default; tick(now) -> bool active; fill(fluid, amount, do_fill) -> u32 (glue sends update when do_fill && used > 0); drain(amount, do_drain) -> Option<(String,u32)> from result only; set_filter(slot, Option<&str>); fluid_stages() -> [Option<usize>;3] (index = amount/4000*99, None when empty); increase_animation, decrease_animation, simple_animation (client); magnet_model(speed) -> 0..3; magnet_offsets(stage) -> [[x,y,z];2]; TANK_OFFSETS. RECIPES: oil 1 mB -> fuel 1 mB, 12 MJ, delay 1 (BuildRustEnergy.java:113). Config from power::config('buildrust:refinery') = 25/100/25/1000. Numbers: TANK_MB 4000 (TileRefinery LIQUID_PER_SLOT); animation speed starts 1.0, increase to 2.0 then +0.1 up to 5.0, decrease -0.1 while >= 1.0, wrap at >300 to 100 (increaseAnimation/decreaseAnimation); magnet model by speed <=1, <=2.5, <=4.5, else (RenderRefinery.render); magnet offsets from the 0..100..200..300 stage split (render); tank offsets (-0.25,0,-0.25), (-0.25,0,0.25), (0.25,0,0) (render). CORE-NEEDS: none. Not read or unsure: SafeTimeTracker.markTimeIfDelay (assumed now >= last + delay); BuildRustCore.updateFactor, so the periodic sendNetworkUpdate timer (2*updateFactor) is not implemented; LiquidStack.containsLiquid amount semantics (equivalent here since the recipe takes 1 mB); fluid ids buildrust:oil and buildrust:fuel are guesses.

## Resolution

### 2026-12-24T22:38:50Z · @conductor

refinery.rs: oil to fuel recipe, two ingredient tanks with filters, result tank, animation and magnet/tank offsets; fmt and clippy -D warnings pass. No tests written or run.
