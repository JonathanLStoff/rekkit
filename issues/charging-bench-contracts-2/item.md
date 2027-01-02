---
created: 2026-12-30
updated: 2026-12-30
type: task
status: done
priority: normal
epic: charging-bench-2-2
labels:
- key:bench-test-b
- mod:charging_rustbench
- role:test-smith
- step:2
- ticket
closed: 2026-12-30
closed_by: conductor
---

# charging_rustbench: Contracts of the three benches, written independently

Write the three contract files from the original and the outline, a scenario for every attribute. Done: every attribute of the three blocks is covered.

Size: ~100k tokens.
Covers: charging_bench_mk1, charging_bench_mk2, charging_bench_mk3
Read first: spec 2.1 Tick, 2.2 Source slot, 2.3 Upgrades, 2.4 On the EU network, 2.5 Screen, 2.6 Automation, 3. Machines / devices
Files: planning/mods/charging_rustbench.contract_b/charging_bench_mk1.json, planning/mods/charging_rustbench.contract_b/charging_bench_mk2.json, planning/mods/charging_rustbench.contract_b/charging_bench_mk3.json

## Comments

### 2026-12-30T08:29:43Z · @test-smith

[test-smith] done: Second independent contract set of the three benches, 39 + 39 + 37 scenarios, every outlined attribute covered; 0 differences from the first set to settle.
Files: planning/mods/charging_rustbench.contract_b/charging_bench_mk1.json, planning/mods/charging_rustbench.contract_b/charging_bench_mk2.json, planning/mods/charging_rustbench.contract_b/charging_bench_mk3.json
Compared with the first set: make contract-compare reports 0 differences (faces, slots, gauge, energy role, sizes). Scenario numbers checked by hand: no contradiction, no error found in the first set. No edit of the first set is required.
Only in set B (the first set does not test it): (1) a dust at capacity-1 is burned and overfills to 2 x capacity - 1; three dusts are used one by one; (2) a battery above the tier, or a tool, in the source slot gives nothing (own tier or below, batteries only); (3) redstone and a tool are refused by upgrade/source slots by click, and an upgrade is refused by the source slot; (4) a stack with no free slot stays whole and uncharged; (5) wrench on back, both sides and top, cost of 10; (6) energy sides also for facing south and west, in and out; (7) overclockers multiply the drain with a signal; counts add over several slots; (8) three storage upgrades over two slots, and a source that stops at the enlarged capacity; (9) SU batteries on Mk3 as 1000, 2000, 3000 (3 used: 2000 is still under 2048); (10) the over-voltage blast drops no bench item; (11) a hopper below also empties the source slot; (12) the hopper fill also for facing east.
Only in set A: two receivers share one packet; a full bench goes on after its energy is sent away; all 12 slots over 3 ticks; an exact packet in the first tick. All agree with the original. Keep both (contract-compare ARGS=--merge).
Decisions: exact one-tick checks use tick freeze + tick step; stackable battery built with a max_stack_size 16 component, since the port's RE battery stacks to 1; left = sheet row 4 (west when facing north), right = row 5 (east), as advanced_rustchines does. Set A reads eu_capacity from the block data; set B proves capacity by behaviour only.
Original behaviour replaced on purpose by the outline (not differences): dust gives the enlarged capacity, a split loses the charge, shift-click reaches work slot 0 only, no slot filters.
Not run: no scenario has been played (the mod is not built yet) and the cargo/e2e commands of the brief need mods/charging_rustbench. contract-check only reports the three blocks as missing in the port. Not tested: opening the screen while sneaking (the original does open), pipes of other mods, bolt with a storage upgrade.

## Resolution

### 2026-12-30T08:29:43Z · @conductor

Second independent contract set of the three benches, 39 + 39 + 37 scenarios, every outlined attribute covered; 0 differences from the first set to settle.
