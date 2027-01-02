---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:machines-autoenchantmenttable-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: autoenchantmenttable: contract (writer A)

Write the contract for autoenchantmenttable from its Java: shape and collision box, facing or rotation, face sprites, GUI slots and their restrictions, tank capacity, sides, stack size, and a scenario per attribute of planning/mods/openblocks.parts/machines.features.json for autoenchantmenttable. Done: the file exists and make contract-check passes for autoenchantmenttable.

Size: ~60k tokens.
Covers: autoenchantmenttable
Read first: spec autoenchantmenttable
Java: BlockAutoEnchantmentTable, TileEntityAutoEnchantmentTable
Files: planning/mods/openblocks.contract/autoenchantmenttable.json

## Comments

### 2026-12-30T01:29:29Z · @test-smith

[test-smith] partial: autoenchantmenttable contract written with 9 scenarios; enchant, XP fill and the gauge/repeat/stall proofs are blocked on putting XP in the table's tank, which needs its XP side set through the GUI selector.
Files: planning/mods/openblocks.contract/autoenchantmenttable.json
TESTS: 9 scenarios added (writer A), not run (no code). E2E: not run (contract-only). Covered: placement 0.75 tall (L1), slot restrictions input/output (L3), max level 8 for a pickaxe and 0 for stone with no bookshelves (L3), sides/flags default-off via a chest (L3), inventory kept through reload_chunk (L5). UNTESTED: (1) enchant to target level and XP drain 16500 mB at level 30 (L4): needs XP in the tank; the table's tank fills only from neighbours on the XP faces, default none, so a side must be set in the GUI; the side selector's click spots (GuiComponentSideSelector in OpenModsLib, not read) are needed for click_at. (2) tank fill 80 mB per tick from XP neighbours (L4): same blocker. (3) the sides and flags set in the GUI (click part) (L3): only the default-off part is covered. (4) gauges: the tank bar (140,30, 17x37, fluid, full 16500) needs repeat, stall and gauge proofs, all blocked by (1). (5) slider 1 to 30, default 1 and the level's effect: the slider is a GUI component (GuiComponentSlider at 44,39, 45 px) whose value mapping was not read; no scenario sets or reads the target level. (6) bookshelf particles and the book renderer turning to a player within 3 blocks: no step reads particles; the book needs a photo diff with a calibrated region, not set. (7) L5 must also keep tank, sides, flags and target level: only the inventory is covered (the tank/side parts wait on 1). Java facts used: shape 0..0.75 from the block ctor; facing none (no placement override); faces top/bottom from func_149651_a, sides from the default texture openblocks:autoenchantmenttable; GUI 176x175; slots (18,40) and (100,40); XP per level from OpenModsLib EnchantmentUtils.getExperienceForLevel: level 30 = 825 points, so 16500 mB at 20 mB per point. calcEnchantability ignores the enchantability value when power is 0: max level 8 for any item with enchantability above 0, 0 for enchantability 0. Bookshelf power (ForgeHooks.getEnchantPower) is not in the decompiled tree, so no scenario with shelves. Item ids used: openblocks:autoenchantmenttable (block item assumed), minecraft:iron_pickaxe, minecraft:stone. The xp bucket item id was not needed here. Display texts from en_US.lang: 'Max. Level: %d' (openblocks.gui.max_level). Writer B folder was never opened.

## Resolution

### 2026-12-30T02:35:21Z · @conductor

Settled and merged with writer B's file since; the enchanting, filling, gauge, repeat and stall proofs are in it (test-gaps clean).
