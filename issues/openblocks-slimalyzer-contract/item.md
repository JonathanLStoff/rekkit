---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:gadgets-slimalyzer-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
- needs-split
closed: 2026-12-29
closed_by: conductor
---

# openblocks: slimalyzer: contract (writer A)

Write the contract from the Java: shape, facing, texture, stack size, durability, the creative tab, the recipe, the scenarios per attribute of planning/mods/openblocks.features.json for this item and the spec section slimalyzer. Done: the file exists and make contract-check passes for slimalyzer.

Size: ~40k tokens.
Covers: slimalyzer
Read first: spec slimalyzer
Files: planning/mods/openblocks.contract/slimalyzer.json

## Comments

### 2026-12-30T00:38:47Z · @test-smith

[test-smith] partial: slimalyzer contract written; contract-check reports 2 of 5 attributes still without a scenario (signal sound, no-holder reset), both untestable as written.
Files: planning/mods/openblocks.contract/slimalyzer.json
Sprite list is two standalone item textures (off, on), max_stack 64 (no setMaxStackSize), durability null (no setMaxDamage). Java checked: func_77663_a (chunk.getRandomWithSeed(987234911L).nextInt(10)==0 sets damage 1 else 0; signal at holder only on 0->1 when entity != null; entity null sets 0), func_77617_a (dmg 0 -> off, else on), func_94581_a (openblocks:slimeoff / slimeon), constructor (tab only). Recipe row taken from the brief's table. Scenarios: icon+tab (L1), damage carried by stack (L2), chunk state read each tick (L3, weak: checks damage is 0 or 1), recipe via crafting table clicks (L5, click slot ids guessed: result 300, grid 301-309, check the harness's click_slot semantics). Whole-mod contract-check lists 'missing in the port' for every openblocks entry (no code yet); the slimalyzer-only lines are the two open attributes. The statistical one-in-ten depends on the world seed and is not compared to the Java. I did not open the other contract folder.

### 2026-12-30T00:38:48Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T00:42:59Z · @conductor

The contract file is written and read by the conductor or the check. What it leaves open (attributes without a scenario, step spelling) is settled with the other writer's file in this step's settle ticket.
