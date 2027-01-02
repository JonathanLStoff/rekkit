---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:machines-autoanvil-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: autoanvil: contract (writer B)

Write the contract for autoanvil from its Java: shape and collision box, facing or rotation, face sprites, GUI slots and their restrictions, tank capacity, sides, stack size, and a scenario per attribute of planning/mods/openblocks.parts/machines.features.json for autoanvil. Done: the file exists and make contract-check passes for autoanvil.

Size: ~60k tokens.
Covers: autoanvil
Read first: spec autoanvil
Java: BlockAutoAnvil, TileEntityAutoAnvil
Files: planning/mods/openblocks.contract_b/autoanvil.json

## Comments

### 2026-12-30T01:30:23Z · @test-smith

[test-smith] done: autoanvil contract (writer B) written from the Java: two-direction axis, TESR model face, 3 restricted slots at (14,40), (56,40), (110,40), tank gauge (140,30) 49800 mB, 5 scenarios. check_b passes except 3 attributes no step can measure yet (fill, sides and flags, sound).
Files: planning/mods/openblocks.contract_b/autoanvil.json
TESTS: no Rust tests (contract only). E2E: not run (build nothing, per brief). Verified: TANK_CAPACITY = LiquidXpUtils.getLiquidForLevel(45) = EnchantmentUtils.getExperienceForLevel(45) (3.5*45^2 - 151.5*45 + 2220 = 2490) x Config.xpToLiquidRatio 20 = 49 800 mB, as the brief says. GUI 176x175 (GuiAutoAnvil ctor). Slots (14,40), (56,40), (110,40) (ContainerAutoAnvil ctor). Gauges: only the tank bar (140,30, 17x37, grow up); the hammer and plus are decorative sprites (GuiComponentSprite), not bars, so not listed. Block: BlockAutoAnvil ctor sets TWO_DIRECTIONS, TESR_ONLY, anvil material, anvil step sound; no setBlockBounds, so shape is full (the model's box is not checked, per the spec). Model texture openblocks/textures/models/autoanvil.png exists in the jar. UNTESTED (check_b reports them as blockers): (1) 'fills its tank ... from neighbours on the XP faces, 100 mB per tick' and (2) 'four side sets ... and four auto flags with GUI tabs' and (3) 'sound random.anvil_use on repair': the flags and side sets start empty and false (SyncableSides EnumSet.noneOf, no flag set in the constructor), and no step can set them (GUI tab toggles and side selectors are not container slots). Without them the tank never fills, so the repair's positive path (exact XP drained, modifier cost removed, output in slot 2) cannot run; scenario 4 tests only the negative path (a short, empty tank leaves the pickaxe in slot 0 over 100 ticks, two cycles of 40). The repair counter and the cadence are in the Java (cooldown-- < 0 and !hasOutput, reset to 40). Sound is not testable (named in the java text). Output 'take only': a player insert into slot 2 has no step (shift-click never targets it), so only the tool and modifier rules are tested; the isItemValidForSlot rule (slot 2 always false) is in the Java. Tool rule: the Java uses the item's damageable check (func_77616_k on the item) or Items.enchanted_book; that name is NOT in planning/mods/openblocks.names.md (grepped), so it is written as 'damageable item' and not guessed. Assumptions to confirm at build time: 'give' fills hotbar slots 0 and 1 in order (scenarios 2, 3 and 5 click slot 0 then slot 1 with shift); 'damage=100' is the 26.x component syntax on give. Scenario 5 (recipe iii/iai/rrr with an anvil, iron and redstone, Config 508-511 from the spec) has no covers because the autoanvil outline has no recipe attribute (see follow_ups). Save names: the Java writes only the inventory (writeToNBT); tank, sides, flags and counter are not in this class's save, so the reload scenario covers the inventory only.

## Resolution

### 2026-12-30T01:30:23Z · @conductor

autoanvil contract (writer B) written from the Java: two-direction axis, TESR model face, 3 restricted slots at (14,40), (56,40), (110,40), tank gauge (140,30) 49800 mB, 5 scenarios. check_b passes ex
