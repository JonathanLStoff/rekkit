---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: advanced-machines-3-2
labels:
- key:machines-domain
- mod:advanced_rustchines
- role:domain-builder
- step:3
- ticket
blocked_by: ['@advanced-machines-contracts', '@advanced-machines-contracts-2', '@advanced-machines-scaffold']
closed: 2026-12-29
closed_by: conductor
---

# advanced_rustchines: Speed, upgrades, supplements: the machine's rules

The tick, rates, outputs, charge slot rules and supplement count as pure Rust over a small trait for the world. The fixes 8.1 to 8.4 of the outline are part of it: the supplement count is saved, a recipe's whole input is used, speed never passes the top speed, a missing supplement is no crash. Done: the crate builds and gives the numbers in the table of 2.1.

Size: ~120k tokens.
Covers: speed_machine, supplements
Read first: spec 2.1 Speed, progress and energy, 2.2 Energy input, 2.3 Supplements (Rotary Macerator), 2.4 Operation and outputs, 2.5 Upgrades
Java: TileEntityAdvancedMachine#n_, TileEntityAdvancedMachine#canOperate
Files: mods/advanced_rustchines/src/lib.rs, mods/advanced_rustchines/src/machine.rs, mods/advanced_rustchines/src/supplement.rs

## Comments

### 2026-12-29T23:06:47Z · @domain-builder

[domain-builder] done: The rules of the three advanced machines as pure Rust: rates with upgrades, spin-up and spin-down, energy per tick, operation over several outputs, charge slot, supplements with a count to save. Fixes 8.1 to 8.4 are in.
Files: mods/advanced_rustchines/src/lib.rs, mods/advanced_rustchines/src/machine.rs, mods/advanced_rustchines/src/supplement.rs
API for the hooks (advanced-machines-block): Machine::{from_id, INPUT, CHARGE, charge_slot, outputs, upgrades, supplement, slot_count}; machine::Rates::of(machine, &slots).apply(&mut buffer) when placed or when slots change between ticks; machine::State {speed, progress, supplement_left, active}.tick(machine, &mut buffer, &mut slots, &world) -> Done {active_changed, items_changed, interrupted}; State::click_supplement(&mut slot) before any click on slot 8; trait machine::World {tagged, max_stack, remainder, charge, set_charge, powered}. The hooks must: save supplement_left as well as speed and progress, all as plain NBT ints (the contract merges speed and progress at the top level, so not eu_machine/machine::store's JSON state); set each slot stack's max_stack_size to the item's own (bridge::stack always says 64), as IC2's kit::seen does. State.supplement_left can change in a tick with items_changed false (a supplement begun), so save the state every tick. The loop sound follows State.active. No unit tests, by the user's rule. cargo test not run. Numbers checked once with a throwaway program: first operation on tick 505 for 1512 EU, 3 at full speed in 49 ticks, 5031 EU, 2 and 32+ overclockers, 1 tin = 4, 1 water cell = 8, split counts two, 8 copper = 1 plate. Not run: the engine, coal's full 128, click_supplement, an emptied supplement slot, leftover-count blocking, debt repayment. Choices: the charge slot of the Rotary Macerator stays inert and the tier is 1 + transformers (open questions 1 and 2); a crafting remainder is left only when the input runs out, as IC2's port does (the original threw the rest of the stack away). Buffer::demand asks for any room, so a net may offer packets above 4999 EU; the surplus is handed back, as with IC2's machines.

## Resolution

### 2026-12-29T23:06:52Z · @conductor

The rules of the three advanced machines as pure Rust: rates with upgrades, spin-up and spin-down, energy per tick, operation over several outputs, charge slot, supplements with a count to save. Fixes
