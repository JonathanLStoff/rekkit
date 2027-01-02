---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-3-2
labels:
- key:entities-rules
- mod:gravrust_gun
- role:domain-builder
- step:3
- ticket
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Gun arithmetic, list rule and fuel count

mods/gravrust_gun/src/rules.rs, no Horizon types: hold_point(eyes, yaw, pitch) (2.6, 3.5 blocks); launch_velocity(holder pos, eyes, target pos, target middle, supercharged), the added velocity with the distance at least 3; fireball_acceleration(velocity); block_allowed(hardness, listed, whitelist, forbidden), rules 1 and 2 of 'Which blocks the gun takes'; fuel_plan(slot counts, amount) giving what to take from each slot or none; fuel_cost(settings, creative, keep_inventory, launch), 0 for the free cases. lib.rs only gets `pub mod rules;`. Done: unit tests with numbers worked out from the spec, among them distance 1 and 3, both guns, fuel split over two stacks and one short, whitelist with a forbidden block.

Size: ~70k tokens.
Read first: spec Which blocks the gun takes, Launching, Fuel counting, 2.6 Hold and drop
Java: EntityHelper#consumeInventoryItem
Files: mods/gravrust_gun/src/lib.rs, mods/gravrust_gun/src/rules.rs, mods/gravrust_gun/tests/rules.rs

## Comments

### 2026-12-28T16:44:28Z · @domain-builder

[domain-builder] done: rules.rs has the gun's arithmetic, list rule and fuel count, with 11 passing tests on numbers worked out from the spec.
Files: mods/gravrust_gun/src/lib.rs, mods/gravrust_gun/src/rules.rs, mods/gravrust_gun/tests/rules.rs
STATUS: done
TEST: cargo test -q --manifest-path mods/gravrust_gun/Cargo.toml: pass (11 new tests); cargo clippy --all-targets -D warnings: pass; make contract-check MOD=gravrust_gun OWNER=domain-builder: pass (files only, no scenarios played).
FOR THE HOOKS: angles are in degrees, positions are [f64; 3]. launch_velocity returns the velocity to add, not the sum; its distance is the full 3D one between the two positions. fuel_plan takes one count per main inventory slot (0 where the slot holds anything else) and returns Some(items to take per slot) or None; an amount of 0 or less gives Some of zeros. fuel_cost takes a FuelSettings { enabled, custom, custom_amount } defined in rules.rs; which item is the fuel (glowstone dust or customFuelId) is the caller's choice. Zombies never need fuel: the caller skips fuel_cost for them. block_allowed covers rules 1 and 2 only; mobGriefing and shape stay with the hooks.
The launch and hold formulas were taken from the spec text; the Java of tryThrow and updateGrabbing was not in the brief and was not compared.
DEFERRED: none
CORE-NEEDS: none

## Resolution

### 2026-12-28T16:44:28Z · @conductor

rules.rs has the gun's arithmetic, list rule and fuel count, with 11 passing tests on numbers worked out from the spec.
