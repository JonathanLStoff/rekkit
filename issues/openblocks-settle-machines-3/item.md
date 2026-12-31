---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- mod:openblocks
- step:2
- role:test-smith
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: settle contracts: autoanvil

Two writers wrote these contracts without seeing each other: writer A in planning/mods/openblocks.contract/, writer B in planning/mods/openblocks.contract_b/. You are the third and may read and edit both files of your names, and no others. Read planning/mods/openblocks.steps.md first; its rule about one folder does not apply to you, its other rules do. Then for each name:

1. `make contract-compare MOD=openblocks 2>&1 | grep "<name>:"` shows the differences. Settle each from the Java member that decides it, never by taking one writer's word, and write the same right value into both files (texture paths without assets/ and without #; no keys that `make contract-check SCHEMA=1` does not have: move such facts into `java` or `use`). One `use` text in both.
2. `covers` holds the attribute text of planning/mods/openblocks.features.json, word for word, without `L3: `. Texts there were changed after some files were written: bring the old ones up to date.
3. Every attribute a step can test has a scenario in at least one file. Add what is missing; planning/mods/openblocks.steps.md shows sneaking, screens, recipes, redstone, settings, loot, worn things.
4. Correct every scenario that breaks a rule of that page: a state that relies on a default direction, a `sneak` option, `give` followed by `hold`, a regex that puts a property next to its value, 0.5 in `summon` or `tp`, a check that cannot fail.
5. Where both files prove the same thing, keep the stronger scenario and delete the other. No two scenarios of a name have the same title.
6. Decisions 1 to 18 in planning/mods/openblocks.groups.md win.
7. Blocks: both files have the keys `gui` and `energy` and the machine proofs of the page's section "Facts and machine proofs". An open or closed screen is checked with `ctl screen`, as the page shows, never with `ctl menu`.

Done: `make contract-compare` names no difference for your names, and writer A's check and `py -3 target/fleet/check_b.py <names>` name no placeholder and no broken step in your names. An attribute that only the other file covers may stay listed by one of the two checks; one that no file covers is named in the report's notes with the reason.

Size: ~90k tokens.
Covers: autoanvil
Files: planning/mods/openblocks.contract/autoanvil.json, planning/mods/openblocks.contract_b/autoanvil.json

## Comments

### 2026-12-30T01:41:18Z · @test-smith

[test-smith] done: autoanvil: both contract files hold the same settled contract (16 scenarios). Every features attribute has a scenario except the sound, which no step can hear. Compare names no difference; test_gaps prints nothing for autoanvil; check_b names only the sound. cargo test, e2e-gen and e2e-mod DRY_RUN were not run (user: build nothing, no e2e target).
Files: planning/mods/openblocks.contract/autoanvil.json, planning/mods/openblocks.contract_b/autoanvil.json
TESTS: 0 added to Rust (none touched); cargo test not run. E2E: not run (user said no e2e target); the e2e draft was not generated. UNTESTED: (1) L3 sound random.anvil_use on repair: no step can hear a sound; kept in the use text for a person; contract-check still names it because no file covers it. (2) L1 not opaque and TESR-only render: no step reads opacity or the render mode; the placement and photo scenarios cover the state and the drawn model. (3) L3 GUI tabs and decor sprites (hammer at 80,34, plus at 36,41): a person's check; the side sets and flags the tabs set are tested by data merge. (4) L4 every 42 ticks: no step times one repair; scenarios show a repair within 60 ticks, none with a short tank, and the stall; the exact 42-tick interval is not proved. (5) L5 counter: the cooldown is not in saved data, so no step reads it. DIFFERENCES SETTLED (Java line that decided): attributes: B had the list, A none; both now carry the 9 features texts incl. L3 recipe (planning/mods/openblocks.features.json). gui.decor: GuiAutoAnvil.java 30-31 (hammer 80,34; plus 36,41), not a schema key, moved into java. gui.restricted: ContainerAutoAnvil.java 11-13 and TileEntityAutoAnvil.java 62-65 (slot 0 refuses unless damageable or enchanted book; slot 2 refuses all), moved to java. gui.tabs: GuiAutoAnvil.java 37-72 (order tool, modifier, xp, output; colours; icons diamond_pickaxe, enchanted_book, bucket, fortune; labels from en_US.lang openblocks.gui.autoextract/autoeject/autodrink), moved to java. gui.gauges from: A gave a path, B null: GuiAutoAnvil.java 32-34 draws the fluid icon with GuiComponentTankLevel(140,30,17,37), not a sheet slice, so null; A's BoxRenderer frame text was not verified and is dropped. tank: A only, not a schema key: TileEntityAutoAnvil.java 51 TANK_CAPACITY = getLiquidForLevel(45); LiquidXpUtils.java 17-20; EnchantmentUtils.getExperienceForLevel 77-87 gives 2490 at 45; ratio 20 gives 49 800; moved to java. use: A's text kept, checked at TileEntityAutoAnvil.java 140 (random.anvil_use 0.3F, 1.0F). Scenario key setup (A, invented): removed; replaced by ctl data merge block with names tank, toolSides, modifierSides, outputSides, xpSides, automaticSlots (TileEntityAutoAnvil.java 59-87); AutoSlots bits tool 1, modifier 2, output 4, xp 8 (enum 256-261); sides west 16, east 32. Repairs: the XP goes straight into the anvil's own tank, no xpjuice block anywhere (none exists as a block). Repair timing: updateEntity 114-117 (cooldown-- < 0 with no output, then cooldown 40: one attempt every 42 ticks; the count keeps falling while slot 2 is full). repairItem 125-143 drains exactly liquidXp(getExperienceForLevel(levelCost)), moves the tool to slot 2, removes the modifier cost, plays the sound. VanillaAnvilLogic.java 31-46 and 176: one diamond on a 1000-damage diamond pickaxe gives damage 610 and levelCost 3, cost 51 xp = 1 020 mB; new scenarios: 1 020 repairs, 1 000 does not. Fill: updateEntity 90-100 fillFromSides(100) each tick while the xp flag is set. The neighbour is openblocks:tank with Amount 10000 and Capacity 16000 (TileEntityTank.java 99-101 gives 1000 x bucketsPerTank; the default was not read, 16000 is the coordinator's value); the test checks the tank holds 10000 before, the anvil 10000 after 120 ticks, and the 60-tick checkpoint lies in 5000 to 6999. Gauge photos: 0.2 from the fill, 0.5 set directly to 24900, 1 set directly to 49800, all against an empty photo. Model: ModelAutoAnvil.java 13-39 (128x32; base 16x6x10 at y0; neck 8x5x4 at y6; top 10x1x8 at y11; cap 14x4x12 at y12) matches B's text; the renderer's lift and turn text was not read. Shape and faces: BlockAutoAnvil.java 10-25 (TWO_DIRECTIONS, TESR_ONLY, opaque false, side solid false, no setBlockBounds, anvil sound). Scenarios: A's x/z states kept; B's player placement kept; B's axis-turn dropped as a duplicate; A's photo scenario kept; tool/modifier rewritten with give and shift-click, plus refusal and enchanted-book scenarios; output refusal via a shifted stone with a diamond in the modifier; A's repair, empty-tank, three-diamond (repeat), stall (with eject), tool auto-extract and reload kept, with data merge; B's short-tank replaced by 1 000 mB; new modifier auto-extract (modifierSides 16, flag 2; TileEntityAutoAnvil.java 110-112); reload keeps tank, xp side and flag (expect_data 32b and 8b). B's recipe kept: iii/iai/rrr is grid slots 0-8 row by row. Assumption for the harness: expect_data regex Slot W+1 on Inventory matches the harness's data names. No outline mistake found, so follow_ups is empty.

## Resolution

### 2026-12-30T01:41:18Z · @conductor

autoanvil: both contract files hold the same settled contract (16 scenarios). Every features attribute has a scenario except the sound, which no step can hear. Compare names no difference; test_gaps p
