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
- key:pipe-scenarios
- needs-split
closed: 2026-12-24
---

# buildrust: Scenarios for every pipe, wire, gate and facade

## Description

Write mods/buildrust/scenarios/pipes.py: one scenario for every attribute contract-check still lists for these blocks and items. Done: python mods/buildrust/gen_scenarios.py pipes runs, and contract-check lists none of them.

Files: mods/buildrust/scenarios/pipes.py

## Comments

### 2026-12-24T23:12:16Z · @test-smith

[test-smith] partial: 4 of about 92 pipe_ attributes covered with joins scenarios; the rest need texture, number, GUI, gate, facade or power measurements no step kind can read yet
Files: mods/buildrust/scenarios/pipes.py
TESTS: 4 added (joins scenarios: items cobblestone L2 refuses stone pipes; items sandstone L3 no inventories or machines, with a wood pipe as the positive control; structure cobblestone L2 joins only structure pipes; liquids sandstone L2 only joins pipes). E2E: dry-run pass (isolated, buildrust, 4823 steps). contract-check still lists 188 problems for buildrust, including the pipe_ attributes above. UNTESTED: texture and sprite attributes (not measurable: no step reads a texture); capacity and rate numbers (250 mB, flowRate, travelDelay, speeds, MJ costs: no step reads fluid or energy amounts without a prepared source); gate screens and trigger/action logic (no step opens or sets a gate); wire signal and colour joins (no step reads a wire's signal); facade sneak-use; power pipe explosion (needs a source to reach 10000 MJ); filters; void and iron behaviour; obsidian suction; pipe_liquids_emerald L3 is pending in the contract, not read; pipe_liquids_emerald L2 says assumed wood-like, unverified; pipe_structure_cobblestone L3 says not read further. Proposed rewording: split texture numbers out of behaviour attributes, e.g. stone item pipe refuses cobblestone pipes (texture 29 as its own attribute), and cobblestone item pipe moves items at 0.01 per tick, refuses stone-logic pipes unless alwaysConnectPipes.

### 2026-12-24T23:12:16Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-24T23:33:48Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
