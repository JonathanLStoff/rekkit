---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:gadgets-devnull-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: devnull: contract (writer B)

Write the contract from the Java: shape, facing, texture, stack size, durability, the creative tab, the recipe, the scenarios per attribute of planning/mods/openblocks.features.json for this item and the spec section devnull. Done: the file exists and make contract-check passes for devnull.

Size: ~40k tokens.
Covers: devnull
Read first: spec devnull
Files: planning/mods/openblocks.contract_b/devnull.json

## Comments

### 2026-12-30T00:38:18Z · @test-smith

[test-smith] partial: devnull contract written from ItemDevNull, DevNullInventory, ContainerDevNull, GuiDevNull, the Config default and the en_US lang; depth refusal and the drawn renderer are untested; the outline's pickup line is wrong (the Java voids the overflow of a full devnull).
Files: planning/mods/openblocks.contract_b/devnull.json
TESTS: 9 scenarios: registration (L1); absorb a matching pickup (L3); a full devnull discards the rest of a matching pickup (L3, Java: any matching devnull zeroes the pickup, the lang says 'once it's full, any more dirt you pick up will be discarded'); non-matching pickup kept; empty devnull absorbs nothing (containedStack null, no match); sneak opens the screen, plain right click does not (Config.devNullSneakGui defaults to true); protected held slot not takeable; block placed on the clicked face's neighbour; snow layer clicked is replaced (vanilla ItemBlock placement into the replaceable clicked cell); recipe shapeless cobblestone + apple (L5, recipe source not re-read). Window size 176x137, slot at (80,22). UNTESTED: depth refusal and achievement (needs a devnull nested six deep; no step gives nested contents); renderer draws the held stack and the overload icon at depth 5 (drawn-mode check, not a step). Step argument shapes for expect_item, expect_container, click_slot, use_item face, key and insert count are from the brief's step names and need confirming against planning/harness.md when the harness runs. contract-check: my scenarios are not flagged; it reports two placeholder scenarios named 'devnull places the block it holds on a stone face' and 'devnull places the block it holds in place of a clicked snow layer' that are not in my file (another writer's devnull file in another folder); I did not open it. No E2E run (no code yet).

## Resolution

### 2026-12-30T00:42:59Z · @conductor

The contract file is written and read by the conductor or the check. What it leaves open (attributes without a scenario, step spelling) is settled with the other writer's file in this step's settle ticket.
