---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:machines-autoenchantmenttable-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: autoenchantmenttable: contract (writer B)

Write the contract for autoenchantmenttable from its Java: shape and collision box, facing or rotation, face sprites, GUI slots and their restrictions, tank capacity, sides, stack size, and a scenario per attribute of planning/mods/openblocks.parts/machines.features.json for autoenchantmenttable. Done: the file exists and make contract-check passes for autoenchantmenttable.

Size: ~60k tokens.
Covers: autoenchantmenttable
Read first: spec autoenchantmenttable
Java: BlockAutoEnchantmentTable, TileEntityAutoEnchantmentTable
Files: planning/mods/openblocks.contract_b/autoenchantmenttable.json

## Comments

### 2026-12-30T01:29:26Z · @test-smith

[test-smith] done: Writer B contract for autoenchantmenttable written: block shape 0.75 tall, faces, GUI 176x175 with two restricted slots and the tank gauge, and 6 scenarios. check_b reports 3 attributes with no step that can measure them (see notes).
Files: planning/mods/openblocks.contract_b/autoenchantmenttable.json
STATUS: done. TESTS: 6 scenarios added (contract), check_b: 3 attributes still without a scenario. E2E: not run (instructed: no e2e target). UNTESTED (no step can measure them, named for the harness owner): (1) 'target level slider 1 to 30 (synced int, default 1), max level shown from power and enchantability': the slider is a GUI widget no step drags, and the max-level label is GUI text; (2) 'fills its tank from neighbours on the XP faces, 80 mB per tick': no step fills a tank with xpJuice nor reads a tank amount; (3) 'client bookshelf particles ... and the floating book renderer': client-only, no step can see particles or the book. (4) The three side sets and three auto flags: only their default (no side, no flag: a chest beside the table keeps its pickaxe) is tested; the six-face side selectors and tabs are GUI widgets no step clicks. (5) The enchant success path (output gets the enchanted copy, tank drained by 16 500 mB) needs XP in the tank, so only the no-XP refusal is tested. (6) L5 persistence: the 2-slot inventory only; the original does not save the tank, sides, flags or target level (the class's save is inventory only), so the port-must-save part is not checkable against the original. GAUGE: the tank bar (at [140,30], 17x37, grow up, fluid, full 16500) has no 'from' sprite: the GuiAutoEnchantmentTable draw method was not found under the names tried (func_146976_a, drawBackground, initGui, init, drawGuiContainerBackgroundLayer, func_146979_b, func_73866_w_), and the BaseGuiContainer base lookup missed; the bar's texture coordinates are not in the contract. Also no proofs (repeat, stall, gauge) can be given for the gauge until a fluid can be placed. FACES: top openblocks/textures/blocks/autoenchantmenttable_top.png (the jar has an .mcmeta beside it: an animated top; the contract names the first frame file), bottom autoenchantmenttable_bottom.png, side autoenchantmenttable.png: the Java sets only top and bottom; the side is the block's registry-named icon (inferred, not read from a method). XP: TANK_CAPACITY = getLiquidForLevel(30) = xpToLiquidRatio(getExperienceForLevel(30)); getExperienceForLevel(30) = 825 read from OpenModsLib EnchantmentUtils (1.5*900 - 29.5*30 + 360); the ratio 20 mB per point is taken from the spec, the Config field was not found in the decompiled classes (member lookup missed), so 16 500 is the spec's value times 825. Enchant check: enchantability >= target and tank >= getLiquidForLevel(target); the copy's enchant is level-independent of the input's count. Scenario steps assume 'give' fills hotbar slot 0 of the empty creative inventory, and click_slot 0 picks it up; the enchanted-refusal regex 'minecraft:iron_pickaxe[enchantments={levels:{...}}]' and the expect_container regex on the enchanted component are unverified against the harness's matching. The Java input rule is isItemValidForSlot (non-enchanted): the enchanted-pickaxe refusal is the test of it. Writer A's folder was never opened.

## Resolution

### 2026-12-30T01:29:26Z · @conductor

Writer B contract for autoenchantmenttable written: block shape 0.75 tall, faces, GUI 176x175 with two restricted slots and the tank gauge, and 6 scenarios. check_b reports 3 attributes with no step t
