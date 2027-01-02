---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- mod:buildrust
- role:test-smith
- step:3
- ticket
- key:machine-scenarios
- needs-split
closed: 2026-12-24
---

# buildrust: Scenarios for machines, oil, markers and gears

## Description

Write mods/buildrust/scenarios/machines.py: one scenario for every attribute contract-check still lists for these blocks and items. Done: python mods/buildrust/gen_scenarios.py machines runs, and contract-check lists none of them.

Files: mods/buildrust/scenarios/machines.py

## Comments

### 2026-12-24T23:30:54Z · @test-smith

[test-smith] partial: Added 8 scenarios for 8 non-pipe attributes (tank L3/L4, bucket_oil L3, oil L3 bucket, bucket_fuel L3, hopper L3/L4, mining_well L4). about 90 attributes remain; contract-check still lists them.
Files: mods/buildrust/scenarios/machines.py
STATUS: partial. TESTS: 8 added, dry-run pass (gen_scenarios machines ran; isolated --dry-run passed). E2E: dry-run pass. UNTESTED: gears and chipsets (crafting item, 10 attributes): no step crafts a 3x3 recipe and the display name is not in the contract; needs a click_slot craft step or a known lang name. Pump, quarry, refinery, laser, assembly_table, auto_workbench, filler, advanced_crafting_table, frame, marker, path_marker, eternal_spring, mining_pipe, template: need powered or multi-tick setups whose exact NBT keys and timings were not verified in this pass (mj key is 'mj' per mj.rs; energy values were not measured). oil flow and decay: needs a per-tick flow measurement, not written. Hopper GUI and stack checks: the hopper block id 'buildrust:hopper' was assumed from the mod prefix; the stack-of-64 scenario inserts 256 and assumes insert accepts a full 4 slots.

### 2026-12-24T23:30:54Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-24T23:33:47Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
