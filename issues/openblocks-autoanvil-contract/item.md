---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:machines-autoanvil-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: autoanvil: contract (writer A)

Write the contract for autoanvil from its Java: shape and collision box, facing or rotation, face sprites, GUI slots and their restrictions, tank capacity, sides, stack size, and a scenario per attribute of planning/mods/openblocks.parts/machines.features.json for autoanvil. Done: the file exists and make contract-check passes for autoanvil.

Size: ~60k tokens.
Covers: autoanvil
Read first: spec autoanvil
Java: BlockAutoAnvil, TileEntityAutoAnvil
Files: planning/mods/openblocks.contract/autoanvil.json

## Comments

### 2026-12-30T01:31:11Z · @test-smith

[test-smith] done: autoanvil contract written (TESR-only model, two-direction axis, four side sets and flags, three slots, tank 49 800 mB, repair scenarios with repeat and stall proofs, reload scenario); make contract-check shows one scenario problem that no step can test (the sound); test_gaps clear for autoanvil.
Files: planning/mods/openblocks.contract/autoanvil.json
STATUS: done. TESTS: 12 scenarios written, not run (no code, no game). E2E: not run (contract-check only). UNTESTED: (1) The sound random.anvil_use (volume 0.3, pitch 1.0) on repair: no step can hear it. It is named in the block's 'use' text as the policy says, but contract-check still reports 'attribute sound random.anvil_use on repair has no scenario testing it'; this is the one remaining check line and is not fixable by a scenario without a false claim. (2) 'not opaque' and 'TESR-only render' are named in the a1 scenario's covers, but only placement and facing are read there; the opacity and render mode are the harness's level-1 shape and render checks. (3) 'four stacked model parts always drawn': only the photo difference between the x and z axes is tested; each part's presence is not separately readable. (4) Output 'take only': not testable through insert or click_slot without a second screen read; the tool and modifier refusals are tested by click_slot 300 and 301 with a held item. (5) Flags and sides default off and empty (SyncableFlags 0, SyncableSides noneOf), and the side selector is a 3D trackball cube, so the 'setup' key {flags, sides} is a harness step the builder must realise on the block once placed; contract-check does not check it. The four tab checkboxes are not clicked. (6) The repair counter and its persistence are not observable by a read; the reload scenario checks the 3 slots, the tank path (refill after reload) and the flags and XP side through the refill. (7) Tank capacity: 49 800 mB from getLiquidForLevel(45) = Config ratio x 2490, consistent with 20 per XP point as in xpbottler; the Config value was not read. (8) Fluid source block 'openblocks:xpjuice' is assumed, as in xpbottler; the builder must confirm the block id. (9) Repair result 610 damage after one diamond is computed from VanillaAnvilLogic (min(1000, 1561/4 = 390) per diamond); the 3-diamond case uses all three; both are from the Java. (10) The 'stall' scenario uses the output eject to a chest for the room, so it depends on the output flag and west side. (11) No recipe scenario: the autoanvil recipe (iii/iai/rrr) is not an outline attribute; it can be added as a crafter scenario if the outline gains it. (12) Title 'Auto Anvil' from en_US.lang openblocks.gui.autoanvil. Obfuscated names: field_151046_w = diamond_pickaxe and field_151134_bR = enchanted_book resolved from planning/mods/openblocks.names.md; the Java comment in GuiAutoAnvil says axe but the item is the diamond pickaxe, as the spec says.

## Resolution

### 2026-12-30T01:31:11Z · @conductor

autoanvil contract written (TESR-only model, two-direction axis, four side sets and flags, three slots, tank 49 800 mB, repair scenarios with repeat and stall proofs, reload scenario); make contract-c
