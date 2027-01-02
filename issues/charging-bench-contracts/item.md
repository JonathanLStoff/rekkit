---
created: 2026-12-30
updated: 2026-12-30
type: task
status: done
priority: normal
epic: charging-bench-2-2
labels:
- key:bench-test-a
- mod:charging_rustbench
- role:test-smith
- step:2
- ticket
closed: 2026-12-30
closed_by: conductor
---

# charging_rustbench: Contracts of the three benches: check them

The three contract files exist, written with the outline. Check their numbers and scenarios against the original and planning/harness.md and correct what is wrong. Done: make contract-check has no contract problem but the missing port.

Size: ~60k tokens.
Covers: charging_bench_mk1, charging_bench_mk2, charging_bench_mk3
Read first: spec 2.1 Tick, 2.4 On the EU network, 2.8 Where the port differs from the original
Files: planning/mods/charging_rustbench.contract/charging_bench_mk1.json, planning/mods/charging_rustbench.contract/charging_bench_mk2.json, planning/mods/charging_rustbench.contract/charging_bench_mk3.json

## Comments

### 2026-12-30T08:37:00Z · @test-smith

[test-smith] done: Both contract sets of the three benches checked and merged: 70 + 70 + 67 scenarios. contract-compare: 0 differences before and at the merge. contract-check: '3 contract problem(s) in charging_rustbench', only the three blocks not in the port yet.
Files: planning/mods/charging_rustbench.contract/charging_bench_mk1.json, planning/mods/charging_rustbench.contract/charging_bench_mk2.json, planning/mods/charging_rustbench.contract/charging_bench_mk3.json
State found: all six files parse; the interrupted worker's edit script (target/fleet/scratch/charging-bench-contracts/fix.py) had been applied to the three files of the first set.
Changed by that worker in the first set: click tests now also place a battery and an upgrade by hand; the placed-again test keeps the picked-up bench and checks it was used; wrench tests read the dropped battery's charge from the item instead of an exact nbt match; the send tests start from 30000 EU with storage upgrades, let the network settle 25 ticks, then measure exactly one tick; longer tick steps for the six-side and refill tests.
Changed now in the first set (one step of each kind per tier): the shift-click test no longer reads an empty source slot (redundant: the only battery is already proved to be in slot 300), and the reload test matches the facing as 'facing[^a-z]+east', the form other contracts use, not '[...facing=east'.
Checked: the numbers of both sets by hand against the outline, for the three tiers; by script, positions on the plot's floor, whole-block tp, slot and photo steps only with a screen open, every screen closed, every freeze undone, every expect_value name saved. No key step in either set. The Java was not read again: two independent readings of it agree.
Merge: B's 39, 39 and 37 scenarios (names end in [b]) were added to .contract/. .contract_b/ is KEPT on disk, unchanged; the merge does not delete it. Do not run --merge again: not tried whether it adds them twice.
Decisions: battery stacks in tests carry max_stack_size 16, as the port's RE battery stacks to 1; facing is the four horizontal ones, energy and hoppers all six sides; steps that read empty slots in set B expect vanilla's 'Found no elements'.
Not run: no scenario has been played (no port, no game started); the brief's cargo test and e2e commands need mods/charging_rustbench. Not covered: opening the screen while sneaking, pipes of other mods, the bolt with a storage upgrade.
For domain/hooks/content: data keys the tests read or write are energy, eu_capacity, Items (Slot 0-16); with a signal one tick must fill from the batteries at the input limit before it sends; a hopper below empties the source slot too, never the upgrades; the blast drops no bench item; the wrench loses 10 durability.

## Resolution

### 2026-12-30T08:37:01Z · @conductor

Both contract sets of the three benches checked and merged: 70 + 70 + 67 scenarios. contract-compare: 0 differences before and at the merge. contract-check: '3 contract problem(s) in charging_rustbench',
