---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:gadgets-devnull-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
- needs-split
closed: 2026-12-29
closed_by: conductor
---

# openblocks: devnull: contract (writer A)

Write the contract from the Java: shape, facing, texture, stack size, durability, the creative tab, the recipe, the scenarios per attribute of planning/mods/openblocks.features.json for this item and the spec section devnull. Done: the file exists and make contract-check passes for devnull.

Size: ~40k tokens.
Covers: devnull
Read first: spec devnull
Files: planning/mods/openblocks.contract/devnull.json

## Comments

### 2026-12-30T00:38:21Z · @test-smith

[test-smith] partial: devnull contract written with 6 scenarios; contract-check still reports 3 attributes with no scenario (nesting depth, sneak-only opening, renderer and overload) and 2 block-placement scenarios flagged as placeholders.
Files: planning/mods/openblocks.contract/devnull.json
Java checked: constructor (tab, setMaxStackSize 1), func_94581_a (devnull / devfull / devzerooverzero), func_77659_a (opens when !Config.devNullSneakGui or sneaking; Config default true, so sneak only), onItemUseFirst (snow layer sets side up and places at the snow cell; unreplaceable clicked block moves the cell one step along the face; returns true only when the block cannot be placed), func_77648_a (ItemBlock.onItemUse of the contained stack, consumes one), onItemPickUp (only non-empty matching devnull slots absorb; zeroes the pickup when a devnull took something), DevNullInventory.func_94041_b (calculateDepth(stack) < 7; a devnull holding a plain item has depth 2; achievement when depth > 5). Recipe shapeless cobblestone + apple from the brief. Scenario steps 'use_item' with 'sneak': true and 'expect_slot' on slot 300 are assumed harness forms: the harness doc lists no sneak option for use_item. Block placement check: contract-check calls the two placement scenarios placeholders although they read expect_block at the placed cell; the checker's rule for expect_block needs a look (follow_up). Did not open the other contract folder.

### 2026-12-30T00:38:21Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T00:42:59Z · @conductor

The contract file is written and read by the conductor or the check. What it leaves open (attributes without a scenario, step spelling) is settled with the other writer's file in this step's settle ticket.
