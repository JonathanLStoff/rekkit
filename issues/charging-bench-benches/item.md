---
created: 2026-12-30
updated: 2026-12-30
type: task
status: open
priority: normal
epic: charging-bench-3-2
labels:
- key:bench-hooks
- mod:charging_rustbench
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@charging-bench-blocks', '@charging-bench-bench']
---

# charging_rustbench: The benches in the game

Block entity, EU in and out on six sides, charging through EU_ITEM, screen and bolt, slot rules, automation, wrench. Done: every scenario of the three contracts passes with inrustrialcraft_2 beside it.

Size: ~180k tokens.
Covers: charging_bench_mk1, charging_bench_mk2, charging_bench_mk3, bench_grid
Read first: spec 2.4 On the EU network, 2.5 Screen, 2.6 Automation, 2.7 Saved, 9. Hooks needed, 10. Uses from rekkit_core
Files: mods/charging_rustbench/hooks/src/lib.rs, mods/charging_rustbench/hooks/src/glue/mod.rs, mods/charging_rustbench/hooks/src/glue/bench.rs, mods/charging_rustbench/hooks/src/glue/screen.rs, mods/charging_rustbench/hooks/src/glue/wrench.rs

## Comments

### 2026-12-30T08:47:54Z · @hook-engineer

[hook-engineer] partial: The three benches are wired into the game: block entity with 17 slots, EU in and out on six sides, charging and draining through EU_ITEM, screen with bolt, slot and hopper rules, shift-click, wrench. Clippy clean, contract-check and check-mods pass. Nothing has been built or played: partial until the 207 scenarios have run.
Files: mods/charging_rustbench/hooks/src/lib.rs, mods/charging_rustbench/hooks/src/glue/mod.rs, mods/charging_rustbench/hooks/src/glue/bench.rs, mods/charging_rustbench/hooks/src/glue/slots.rs, mods/charging_rustbench/hooks/src/glue/grid.rs, mods/charging_rustbench/hooks/src/glue/screen.rs, mods/charging_rustbench/hooks/src/glue/wrench.rs, mods/charging_rustbench/content/data/charging_rustbench/horizon/menu/charging_bench.json
HOOKS. bench.rs: block_entity_tick (load Buffer, Bench::tick in one transaction, send packet, store, data), can_place_item (hoppers, by item key), menu_slot_rules (hand), menu_quick_move_v2 (shift-click in), screen, screen_draw_v2, block_container (all 17 slots on all faces, outputs 0-12 only). slots.rs: the domain World over the slots, one scratch stack and one EU_ITEM handle per slot per tick. grid.rs: own EuTile on six sides (takes always; demand and inject nothing with a signal), send() offers the packet side by side with the remainder. screen.rs: layout, bolt, two labels. wrench.rs: use_item_on, called from the block entity's own part.
DECISIONS. Wrench (lead's decision): any side takes the bench away, it never turns it; always the bench item; the 17 slots' items drop with their charge; the bench's own EU is not kept; 10 points of wear; an electric wrench without enough charge does nothing; sneaking with the electric wrench is left to that item's mode switch. Dropping the 17 slots is left to the engine, which scatters a block_container's stacks when the block goes (block_container_keeps_contents is not set), so no hook spills them. A bench that has not ticked yet asks for nothing and hands an injected packet back instead of blowing up. With a signal a packet is handed back even if it is over the limit. data_slots is now 1 (the lit rows 0-14, from the server), because data slots are 16-bit and energy with storage upgrades does not fit. An electric item of another mod than IC2 may be put in the source slot by hand; if it gives nothing it just stays there. can_place_item has no host, so hoppers put such items in the work slots only. IC2 item keys are requested only when inrustrialcraft_2 is installed.
DEVIATION. Spec 2.5 says the screen also opens when sneaking: that holds with empty hands; sneaking with an item in hand follows the game (it uses the item).
NOT RUN. make agent-gate (the brief lists it, the lead's list of checks does not), native build, any scenario, any test suite.
UNPROVEN, PLAY FIRST (Mk1): 'its screen shows every slot' and 'the bolt at empty, half and full' (one shared menu for three blocks, bolt data); 'broken by hand' and 'a wrench on its north side takes it away' (the engine's scatter, one bench only, charge kept); 'one tick on two items: the first gets its share first' and 'a stack of three is spread and keeps its charge' (nested transactions on scratch stacks); 'seventeen overclockers count as sixteen' (301 calls a slot: watch tick time); 'with a signal it sends one packet a tick by each of its six sides' and 'two receivers share one packet'; 'a 128 EU packet blows it up, 32 EU does not'; 'a hopper below empties its work slots and leaves its upgrades'; 'it reloads as it was'.
BUILD LINE: scripts/qa/native_build.sh charging_rustbench+inrustrialcraft_2 <nightly tag>. The tag was not confirmed: the last one named in the fleet's reports is nightly-2026-12-27-32847fd, but horizon has local changes since, so use the tag of the lead's current builds. Then scripts/qa/run_part.py with --with inrustrialcraft_2.
contract-check listed no findings at all, the 18 texture ones included.
