---
created: 2026-12-30
updated: 2026-12-30
type: task
status: done
priority: normal
epic: charging-bench-3-2
labels:
- key:bench-domain
- mod:charging_rustbench
- role:domain-builder
- step:3
- ticket
blocked_by: ['@charging-bench-contracts', '@charging-bench-contracts-2', '@charging-bench-skeleton']
closed: 2026-12-30
closed_by: conductor
---

# charging_rustbench: Bench rules: tick, source slot, upgrades

Pure rules for the three tiers: upgrade counts to operations, tier, limits and capacity; a tick with and without a signal over 17 slots; demand and the packet to send. The world's items are behind a trait. Done: it builds and gives the outline's worked numbers.

Size: ~80k tokens.
Covers: bench_tick
Read first: spec 2.1 Tick, 2.2 Source slot, 2.3 Upgrades, 2.4 On the EU network, 2.8 Where the port differs from the original, 10. Uses from rekkit_core
Files: mods/charging_rustbench/src/lib.rs, mods/charging_rustbench/src/bench.rs

## Comments

### 2026-12-30T08:42:06Z · @domain-builder

[domain-builder] done: The bench rules (tick, source slot, upgrades, demand, packet, bolt, slot rules) are in the domain crate; they give the outline's worked numbers and lint clean. Nothing is wired or played yet.
Files: mods/charging_rustbench/src/bench.rs, mods/charging_rustbench/src/lib.rs
STATUS: done
TEST: no tests written or run (not asked). cargo clippy --all-targets -D warnings: pass. cargo fmt --check: pass. contract-check OWNER=domain-builder: clean; without OWNER: only the 3 expected "not in the port" findings (content). A scratch program (target/fleet/scratch/charging-bench-bench/play) ran the outline's worked numbers and the main contract numbers: all match (100/28; 250/250 keeps 12; 600/600 keeps 848; source 100 then 128; spread 1628 and 5000->2000; dust 256; SU 1000; signal 32 and 128; overclockers 1..301).

API (crate charging_rustbench, module bench; all energy i32 EU, slot = index 0..17):
const SLOTS: usize = 17; WORK: Range<usize> = 0..12; SOURCE: usize = 12; UPGRADES: Range<usize> = 13..17; BOLT_HEIGHT: i32 = 14
const OVERCLOCKER, TRANSFORMER, STORAGE, DUST, SINGLE_USE_BATTERY: &str (item ids)
trait World, by slot over the 17 stacks:
  fn count(&self, slot: usize) -> u32                (0 = empty)
  fn is(&self, slot: usize, id: &str) -> bool
  fn electric(&self, slot: usize) -> bool            (true for any item with EU_ITEM, any tier, also when full)
  fn charge(&mut self, slot: usize, energy: i32, tier: i32) -> i32     (one operation; must obey transfer limit, room and tier; returns what the item took)
  fn discharge(&mut self, slot: usize, room: i32, tier: i32) -> i32    (one operation; must return 0 for an item that may not give EU; returns what it gave)
  fn split_one(&mut self, from: usize, to: usize)    (one item with all its data to an empty slot)
  fn use_one(&mut self, slot: usize)                 (shrink by one)
impl Bench:
  const fn tier(self) -> i32 (1/2/3); const fn packet(self) -> i32 (32/128/512: packet out and base input limit); const fn base_capacity(self) -> i32 (128/512/2048)
  fn tick(self, buffer: &mut rekkit_core::eu::Buffer, powered: bool, world: &mut dyn World) -> Done
  const fn demand(self, buffer: &Buffer, powered: bool) -> i32       (EuTile::demand)
  fn bolt(self, energy: i32, capacity: i32) -> i32                   (lit rows 0..=14, from the bottom; the bolt shows when > 0; pass the synced energy and eu_capacity)
struct Rates { pub operations: u32, pub tier: i32, pub max_in: i32, pub capacity: i32 }
  fn new(bench: Bench, overclockers: u32, transformers: u32, storage: u32) -> Rates; fn read(bench: Bench, world: &dyn World) -> Rates; fn apply(&self, buffer: &mut Buffer)
struct Done { pub packet: i32, pub into_items: [i32; 17], pub items_changed: bool }   (packet: EU to offer this tick, still in the buffer; into_items: EU into the slot's item, negative = out of it, dust and SU battery included)
fn is_upgrade(id: &str) -> bool
fn accepts(slot: usize, id: &str, gives_eu: bool) -> bool   (place rule for hand and hopper; gives_eu: a simulated discharge > 0 for other mods' items, IC2's own are known by id even when empty)
fn pipes_take(slot: usize) -> bool   (work and source yes, upgrades no)
fn shift_click_slots(id: &str) -> Range<usize>

STATE: the only saved state is rekkit_core::eu::Buffer. rekkit_hooks::eu_machine::{load, store} already save it under energy and eu_capacity, the keys the contracts read. The lead asked for a serde state struct; none was added because it would be a second copy of Buffer. Tier, limits and capacity are recomputed from the block and upgrades at the start of each tick.

TICK ORDER: 1 upgrades -> Rates, written into the buffer (capacity, max_in, over 0; negative saved energy becomes 0). 2 source slot once, while energy < capacity. 3a no signal: slots 0..11 while energy > 0; a stack of more than one electric item moves one to the first empty work slot; a single item is charged up to operations times. 3b signal: slots 0..11 discharge up to operations times, each at most min(max_in, room); then packet = min(energy, base packet).

DECISIONS
- Source slot: once a tick at the item's transfer limit, NOT capped to the input limit, with or without signal. The lead's brief said capped per operation; the contract wants 100 EU in the first tick on a Mk1 (limit 32) and spec 2.2 says transfer limit. The cap applies to the work slots under a signal.
- Stacks of more than one electric item are never discharged (work or source): one shared charge value would destroy EU. They stay untouched.
- Splitting happens only without a signal and while there is energy, as the outline says.
- Energy above capacity (dust, SU battery, storage upgrade removed) is kept, never cut.
- bolt rounds down.

FOR THE HOOKS TICKET
- After tick: rest = done.packet; for each side: rest -= eu::give(game, pos, &[side], rest); then buffer.energy -= done.packet - rest. Passing all six sides in one give call stops at the first sink that wants energy even if it took only part, so the rest would not reach a second receiver.
- EuTile: takes always true; demand = bench.demand(&buffer, powered) read live; inject = Buffer::inject, Explodes -> eu_machine::explode_machine (sets air first).
- Before the first tick a freshly placed bench's Buffer has capacity 0 and max_in 0: demand is 0, but a sender that injects without asking would blow it up. Apply Rates in inject when capacity is 0, or at placement.
- World::charge and discharge are called up to operations (301) times a slot in one tick: open one scratch stack per slot, not one transaction per call.
- Save and sync when items_changed or energy changed.
- Wrench: the contracts want the bench item plus everything inside dropped, each item's charge kept. The outline says the stored EU is lost when the block is taken; the lead's note says a wrench is 100 percent lossless. The domain holds nothing for it: the hooks ticket must settle whether the wrenched bench item carries the stored EU.

UNPROVEN UNTIL PLAYED: everything through the engine: EU_ITEM on real stacks, item data kept by split_one, sends to cables and neighbours, the redstone read, hoppers, the bolt on screen. No play or native build was run.
DEFERRED: none.
CORE-NEEDS: none that blocks.

## Resolution

### 2026-12-30T08:42:06Z · @conductor

The bench rules (tick, source slot, upgrades, demand, packet, bolt, slot rules) are in the domain crate; they give the outline's worked numbers and lint clean. Nothing is wired or played yet.
