---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:gadgets-info_book-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: info_book: contract (writer B)

Write the contract from the Java: shape, facing, texture, stack size, durability, the creative tab, the recipe, the scenarios per attribute of planning/mods/openblocks.features.json for this item and the spec section info_book. Done: the file exists and make contract-check passes for info_book.

Size: ~40k tokens.
Covers: info_book
Read first: spec info_book
Files: planning/mods/openblocks.contract_b/info_book.json

## Comments

### 2026-12-30T00:44:03Z · @test-smith

[test-smith] done: Wrote planning/mods/openblocks.contract_b/info_book.json: sprite openblocks/textures/items/info_book.png, max stack 64 (never set in the constructor), no durability, OpenBlocks tab, use text, and 5 scenarios: registration (L1), right click opens the book and keeps it in hand (L3), contents page lists Miscellanea (L4), the clay ball + book recipe with a reload (L5) and a paper negative (L5). make contract-check names only 'openblocks:info_book: [missing -> content-author] in the contract, not in the port'.
Files: planning/mods/openblocks.contract_b/info_book.json
TESTS: 5 scenarios written (levels 1, 3, 4 and 5). E2E: not run (no code of the mod exists; contract-check only). Java facts: ItemInfoBook constructor sets only the tab; func_77659_a opens GuiInfoBook on the client and returns the stack; no func_77648_a. Display name from en_US.lang is 'World Domination with OpenBlocks' (item.openblocks.info_book.name); the contract's name follows it, the outline's 'Info Book' is the ticket name. UNTESTED: 'given once on first join when spamInfoBook is on' (L3): no step makes a first join (the patch starts with an empty inventory and the grant runs on EntityJoinWorldEvent), so it is left out; the port's hook would be player_logged_in or entity_join_level. 'changelog left out': a negative cannot be read from the menu, so only the Miscellanea check is written. Book page texts (credits, intro, config) are not read by any scenario: the menu reply format for a non-container screen is not known to me, so the checks use the section title 'Miscellanea' and the screen name 'GuiInfoBook|[Bb]ook' as guesses; the harness owner should confirm what ctl menu replies for a book screen. Recipe: clay_ball (field_151119_aD) + book (field_151122_aG), shapeless, 1 info book, per the gadgets notes at lines 799-801; the crafter scenario uses minecraft:clay_ball and minecraft:book. Nothing was read from the other contract folder.

## Resolution

### 2026-12-30T00:44:03Z · @conductor

Wrote planning/mods/openblocks.contract_b/info_book.json: sprite openblocks/textures/items/info_book.png, max stack 64 (never set in the constructor), no durability, OpenBlocks tab, use text, and 5 sc
