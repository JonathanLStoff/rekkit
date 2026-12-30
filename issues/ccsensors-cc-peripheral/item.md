---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: acceptably-dirty-gold
related: ['@ccsensors-3-code']
labels:
- mod:ccsensors
- role:hook-engineer
- step:3
- ticket
closed: 2026-12-29
closed_by: conductor
---

# computercraft: wrap any mod's block as a peripheral (rekkit_hooks::peripheral)

## Description

hook-engineer, in mods/computercraft only. The shared capability is landed: crates/rekkit_hooks/src/peripheral.rs (PERIPHERAL key, trait Peripheral: kind, methods, call, mounts, attached; Value, Caller, Reply, Mount; beside()). Wire it in mods/computercraft/hooks/src/glue/around.rs: Around::look, World::methods and World::call ask a neighbour that is not a computercraft: block for PERIPHERAL (Value <-> cc::computer::Data both ways, Reply.error -> Err); call attached() each tick a running computer has it; at a computer's start mount each Mount read-only before rom/apis loads (today only a drive's disk mounts: Attached.disk, mods/computercraft/src/computer.rs, rom.rs). ccrustsensors spec 9.1 and 2.3 say what the first user needs. One scenario with a stand-in peripheral is not possible without a second mod: say in the report how ccrustsensors' controller ticket proves it.

## Comments

### 2026-12-29T22:52:15Z · @hook-engineer

[hook-engineer] done: ComputerCraft wraps any mod's block that answers rekkit_hooks::peripheral::PERIPHERAL (type, methods, call, attached each tick), and its lent files join the read-only ROM at each start, before rom/apis loads. Clippy, check-mods and contract-check pass; untested and unplayed.
Files: mods/computercraft/hooks/src/glue/around.rs: Around::foreign asks the neighbour; look, methods, call and mounts use it; Data<->Value conversion, mods/computercraft/src/computer.rs: World::mounts (default none), start() joins the lent files to the ROM, mods/computercraft/src/files.rs: Source::Fixed holds owned or static files, mods/computercraft/Cargo.lock, mods/computercraft/hooks/Cargo.lock, mods/computercraft/Cargo.toml (version, not by hand), mods/computercraft/content/horizon-mod.toml (version, not by hand), planning/mods/computercraft.md: other mods' blocks, under `peripheral`
HOW A MOD IMPLEMENTS A PERIPHERAL (copy into the ccrustsensors controller ticket; not compiled against a second mod):
r.block_entity_capability(&PERIPHERAL, &entity, |_, at| Some(Box::new(Controller { at })));  // Controller { at: [i32; 3] }, in register(); `impl Peripheral for Controller`:
fn kind(&self, _: &mut dyn ServerHost) -> String { "<getType name>".into() }  fn methods(&self, _: &mut dyn ServerHost) -> Vec<String> { ["<method>"].map(String::from).to_vec() }
fn call(&self, host: &mut dyn ServerHost, caller: Caller, method: &str, args: Vec<Value>) -> Reply { match method { "<method>" => Reply::values(vec!["text".into()]), _ => Reply::error("No such method") } }
fn mounts(&self, _: &mut dyn ServerHost) -> Vec<Mount> { vec![Mount { path: "rom/apis/sensors".into(), text: include_str!("<file>").into() }] }
fn attached(&self, host: &mut dyn ServerHost, caller: Caller) { /* every tick while the computer is on: store caller and the tick; no call for some ticks = detached */ }

BEHAVIOUR: mounts() is asked in the tick the computer starts, before the BIOS runs; the files stay until the next start even if the block is removed. Only paths under rom/ are taken, others are dropped silently. ComputerCraft's own file wins over a lent one with the same path; between two peripherals the first side (top, bottom, front, back, left, right) wins. A turtle's own upgrade on a side hides the block there. kind() is asked every tick, also while the computer is off.
LIMIT: the Data<->Value conversion does tables both ways, but the Lua side (Data::of, existing, documented there as the original's rule) gives a table or function ARGUMENT to a peripheral as nil. I did not check that against the Java. If ccrustsensors needs a table argument, Data::of has to change.
HOW CCSENSORS PROVES IT: a scenario with a controller beside a computer: peripheral.getType, getMethods and call from Lua, an error reply through pcall, then attach, reboot, and check fs.exists("rom/apis/sensors"), fs.isReadOnly and that the global `sensors` table is there.

CHECKS: clippy -D warnings clean on mods/computercraft and mods/computercraft/hooks; check-mods OK (2 warnings in code this ticket did not touch: no logging::register in the hooks, tooltip colour at hooks/src/lib.rs:36); contract-check OK. agent-gate and check-mods for ccrustsensors not run: that mod does not exist yet.
UNTESTED: the mount order and the Data<->Value conversion have no test (owner's rule), and nothing was built natively or played.
VERSION: mods/computercraft/Cargo.toml and content/horizon-mod.toml went 0.1.1 -> 0.1.2 while I worked. I did not edit them; I did not find what did it. Both Cargo.lock files were refreshed by cargo.
SHARED CAPABILITY: peripheral.rs was enough; nothing is missing.

## Resolution

### 2026-12-29T22:52:16Z · @conductor

ComputerCraft wraps any mod's block that answers rekkit_hooks::peripheral::PERIPHERAL (type, methods, call, attached each tick), and its lent files join the read-only ROM at each start, before rom/api
