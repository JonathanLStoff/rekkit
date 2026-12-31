---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-3-code
labels:
- key:other-reading
- mod:ccsensors
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@ccsensors-scaffold-mod', '@ccsensors-controller-methods', '@ccsensors-contract-sensor', '@ccsensors-second-contract-3']
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Channels, targets, readings and the module table, as pure Rust

Pure Rust, no mod_api. network.rs: members by (channel, kind, dimension, place), join leaves the old channel first, the lowest free channel, first joined wins a name; the channel limit is an argument (Q3). reading.rs: the order of the cube, the clamp to 1 to 10 and to the setting, the text of a target read from the right, the chosen target kept as text, probes by name or number, the flat list, the item text, the failure texts. Range and chosen target behind one accessor, so Q4's answer changes one place. modules.rs: the 11 rows of 2.8.1 (number, full and short name, default range, the mod it needs) and each probe's name and keys for the World, Inventory and Proximity cards. It fills the trait of calls.rs. What stands in the world comes in through a small trait the hooks implement. Done: the crate builds and clippy is clean.

Size: ~180k tokens.
Covers: sensor_network, reading_engine, basic_modules, card_registry
Read first: spec 2.1 Sensor network and channels, 2.4 Reading engine, 2.5 World, Inventory and Proximity modules, 2.8 Card registry and the add-on API
Java: BaseSensor#getReading, BaseSensor#getAvailableTargets, BaseSensor#getValuesEx
Files: mods/ccsensors/src/network.rs, mods/ccsensors/src/reading.rs, mods/ccsensors/src/modules.rs, mods/ccsensors/src/lib.rs

## Comments

### 2026-12-30T01:49:47Z · @domain-builder-pro

[domain-builder-pro] done: network.rs, modules.rs and reading.rs are in: channels, the 11 modules, targets and readings; the crate builds and clippy is clean.
Files: mods/ccsensors/src/network.rs, mods/ccsensors/src/modules.rs, mods/ccsensors/src/reading.rs, mods/ccsensors/src/calls.rs, mods/ccsensors/src/sensor.rs, mods/ccsensors/src/lib.rs
STATUS: done
TEST: cargo clippy --all-targets -D warnings pass; make contract-check MOD=ccrustsensors 0 problems. No unit tests written and cargo test not run (the user's rule). A throwaway program in target/fleet/scratch/ccsensors-channels-targets drove call() with a fake world: inventory, double chest, reactor, proximity, world and disabled cards answered as specified. Not played in the game; Network was only compiled.
HOOKS MUST CALL: implement reading::World {has_mod, blocks, entities, slots, values, surroundings} and pass &mut Reader{world:&mut W, max_range:i32} as the modules argument of calls::call. calls::Member has a NEW field dimension:String: build Member{dimension,place,sensor}. Members go in the order of Network::members, first joined first; write changed sensors back after a call. One Network and one Aims for the server; clear both when the world closes.
CHANGED: of two sensors with one name the FIRST joined is meant (was the later) and getAllReadings skips the hidden one. Aims::default takes ranges from the module table, so the World card's SensorRange is 0 (was 2), as in the original. sensor::SENSOR_ID added.
CHOICES: a chosen place with nothing there says No Available Targets. (spec 2.4.1); an empty search says no results, or nothing for the Inventory card, which always looks 2 far. A chosen creature is looked up by name and whole place, so one that walked on is no longer found. Animals gives type and name, and a double chest is listed once as LargeChest: both are Q10's proposal, not yet decided by a person. A chosen target may be any distance away if loaded, as in the original.
DEFERRED: the Magic card (Q8) and Forestry card (Q6) are Needs::Never until decided. Q4 stays shared per module, in Sensor::aim alone.
CORE-NEEDS: none

## Resolution

### 2026-12-30T01:49:47Z · @conductor

network.rs, modules.rs and reading.rs are in: channels, the 11 modules, targets and readings; the crate builds and clippy is clean.
