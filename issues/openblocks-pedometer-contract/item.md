---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:gadgets-pedometer-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
- needs-split
closed: 2026-12-29
closed_by: conductor
---

# openblocks: pedometer: contract (writer A)

Write the contract from the Java: shape, facing, texture, stack size, durability, the creative tab, the recipe, the scenarios per attribute of planning/mods/openblocks.features.json for this item and the spec section pedometer. Done: the file exists and make contract-check passes for pedometer.

Size: ~40k tokens.
Covers: pedometer
Read first: spec pedometer
Files: planning/mods/openblocks.contract/pedometer.json

## Comments

### 2026-12-30T00:38:33Z · @test-smith

[test-smith] partial: pedometer contract written with 7 scenarios; contract-check has no pedometer blocker except 'missing in the port' (no code yet). Sound (openblocks:pedometer.use) is a human check, and the sneak reset is not exercised.
Files: planning/mods/openblocks.contract/pedometer.json
Java checked: constructor (setMaxStackSize 1, tab), getIcon (velocity squared > 0.01 gives pedometer_moving, else pedometer_still), func_77659_a (client: sneak resets, not running starts, running shows data; server plays openblocks:pedometer.use volume 1 pitch 1), showPedometerData (start point %.1f x3, speeds, distances, times), func_77663_a (client, slot < 9 updates), PedometerHandler.PedometerState init/update/getData (distance sums per-tick deltas, so a tp counts as movement). Test values: tp [2,1,2] then [5,1,2] gives start '2.5 1.0 2.5' and 3 m; then [8,1,2] gives 6 m. Lang text of the chat keys is not in the decompiled sources, so chat expectations match the numbers only. Recipe www/rcr/www from the brief's table: 6 planks, 2 redstone, 1 clock; grid slots 301-309 as in slimalyzer (result 300). Did not open the other contract folder.

### 2026-12-30T00:38:34Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T00:42:59Z · @conductor

The contract file is written and read by the conductor or the check. What it leaves open (attributes without a scenario, step spelling) is settled with the other writer's file in this step's settle ticket.
