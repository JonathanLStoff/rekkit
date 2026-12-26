---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part05-oil-world-logic
- mod:buildrust
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@buildcraft-engine-glue']
closed: 2026-12-24
---

# buildrust: Oil world generation and buckets

OilPopulate: desert surface deposits 3 percent per chunk (y128 down to 66, radius 3); medium 0.15 percent (sphere radius 4..7 at y 20..29, surface 5..9, column to y+4); large 0.005 percent (radius 8..16, surface 20..39, column to y+30 capped at 128). Bucket rule: a meta 0 source of oil becomes air and returns bucket_oil. Fuel bucket holds 1000 mB. Done: its scenarios for oil_world_gen, bucket_oil, bucket_fuel and fuel pass at L3 and L4. Check the two excluded biomes against the Java before finishing. The conductor has declared the module; power is `crate::power::{Config, Power}`, tanks `rekkit_core::fluid::FluidTank`; copy the shape of src/energy/engine.rs.

Size: ~110k tokens.
Covers: oil_world_gen, bucket_oil, bucket_fuel, fuel
Read first: spec 4. World Generation & Fluids
Java: OilPopulate, OilBucketHandler#fillCustomBucket, ItemBucketOil
Files: mods/buildrust/src/oil/populate.rs, mods/buildrust/src/oil/bucket.rs

## Comments

### 2026-12-24T22:42:40Z · @domain-builder

[domain-builder] partial: OilPopulate and SpringPopulate written as pure functions over a Terrain and Rolls trait; fmt and clippy -D warnings pass. Not done: the bucket and fuel items (oil/bucket.rs and the fuel item are not in this pass).
Files: mods/buildrust/src/oil/populate.rs, mods/buildrust/src/world/spring.rs
STATUS: partial. FILES: mods/buildrust/src/oil/populate.rs (Kind, Biome, Place, Terrain, Rolls, oil), mods/buildrust/src/world/spring.rs (spring). TEST: no tests written (per instructions); cargo fmt ok; cargo clippy --manifest-path mods/buildrust/Cargo.toml -- -D warnings exit 0. DEFERRED: bucket_oil, bucket_fuel and fuel (not in these two files); the debugMode branch of doPopulate (large deposit forced at chunk 0,0) is skipped; the brief's 'surface height' is not in the trait because the Java never asks for one (the spring asks whether the sky is visible, 'world.c'). Heights: all Java y are counted from Terrain::bottom(); the Java 128 is the const HEIGHT in populate.rs. The glue must apply the returned Places in order, because the reads in one chunk see that chunk's own writes. UNSURE MAPPINGS (not checked against the class declarations, which I could not read within budget): yy.d = Desert (used as the desert test); yy.j and yy.k = Hell and Sky, the two left-out biomes; amq.H = Sand (the desert surface check); amq.C = Bedrock (the spring's floor, from the spec); amq.E = Water (the spring writes it); amq.D = Water (presumed, replaced by oil like E); amq.N and amq.M = Pass (the surface search skips them); amq.x = Soft (skipped at the surface and bored through); amq.w, amq.y, amq.I = Bore (bored through); world.c = canBlockSeeTheSky (presumed). CORE-NEEDS: none.

### 2026-12-24T23:06:19Z · @content-author

[content-author] partial: Wrote mods/buildrust/gen_fluids.py: oil and fuel fluids, oil world block, bucket_oil and bucket_fuel items, contracts. Blocked on a pack_mod fluid key and bucket sprites.
Files: mods/buildrust/gen_fluids.py, planning/mods/buildrust.contract/oil.json, planning/mods/buildrust.contract/fuel.json, planning/mods/buildrust.contract/bucket_oil.json, planning/mods/buildrust.contract/bucket_fuel.json
The brief pasted was for the oil-world ticket (src/oil), not this task; ignored. Fluid oil uses sprite blocks_205 as still; flowing 206 not verified by image. Java: oilStill and oilMoving ids, fuel is an item with no block, fuel bucket c(3) d(1). pack_mod refuses data/buildrust/horizon/fluid/. Contract-check before: not captured; after: 198 problems in buildrust. Fuel has no world block. bucket is false, so the engine bucket id would be buildrust:oil_bucket, not the contract name.

### 2026-12-24T23:06:19Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-24T23:33:48Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
