---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- ticket
- role:test-smith
- needs-split
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: recheck: research, aspects, crucible, altar, worktables, wands and items

# thaumrust_3: recheck: research, aspects, crucible, altar, worktables, wands and items

Recheck mode, over one part of the finished port (not a diff). Everything here has unit tests and has passed its contract scenarios in the
game, so do not repeat those: look for what a scenario would not notice. For each feature in the area take the original's method
(`make java-outline CLASS=`, `java-show MEMBER=`; never whole classes) and hold our Rust beside it, line by line for constants, order,
conditions and random ranges. Known kinds of fault found late in this port:
- something right on the server but wrong on the player's screen (a client's copy that moves, turns or is lit differently; an old picture name);
- an effect across dimensions or in unloaded chunks;
- a value lost on /summon or on a save and reload;
- behaviour nobody wrote a scenario for: other mobs than the player using it, dispensers, creative mode, survival costs, sounds, particles, tooltips,
  config options, what happens when a block is replaced or its chunk unloads.

Left out by the person's decision, not findings: Flying Carpet, Rod of the Nine Hells, own art. Deferred features are named in the spec.
Never report a difference you did not see in both sources: give both places (Java method:line, our file:line), what a player would notice, and how sure
you are. Report at most the 15 that matter most; rank them.

Area A: research and Thaumonomicon, aspects, crucible and alembic, infusion altar, arcane worktable, research table, all wands and their upgrades, tools, armour, foods, other items, enchantments, recipes. Our code: mods/thaumrust_3/src and mods/thaumrust_3/hooks/src/glue (items, crucible*, research*, wand*, infusion*).

Acceptance
- [ ] Every feature of the area compared with the Java; the report lists what was compared.
- [ ] Findings with both places, ranked.

owns: (nothing: read only)

## Comments

### 2026-12-29T07:22:40Z · @conductor

A review only: change no file of the port. Write each finding to target/fleet/progress/tc3-recheck-a.md when you make it, and the whole ranked list in the report (report status done when the area is compared, partial if not). The Java: make java-outline / java-find / java-show DIR=assets/decompiled/Thaumcraft. target/e2e-report/summary.json is old: ignore it.

### 2026-12-29T07:26:11Z · @test-smith

[test-smith] partial: About half of area A compared (elemental tools; casting, fire, lightning, trade and excavation wands; crucible): 2 findings, both about 1.4.7 against 26.4.1 amounts. Research, worktables, recipes, foods, enchantments and most of the altar are NOT compared; I stopped because my context was nearly full.
STATUS: partial
TESTS: 0 added (review only). cargo test: the last test binaries printed pass (15 passed; 1 ignored); I only kept the tail of the output, so earlier binaries were not seen.
E2E: dry-run finished with [OK]. make e2e-gen was NOT run: it writes the port's tests/e2e_actions.json and this ticket forbids changing the port.

RANKED FINDINGS
1. Pickaxe of the Core: number of clusters. Java ItemElementalPickaxe.java:128-137 with Utils.java:792-817: the cluster stack has the count of the block's drop. Ours hooks/src/glue/items/tools.rs:237-250: destroy_block is given the pickaxe with its Fortune, and the cluster stack takes the count of that raw metal drop. In 1.4.7 an iron or gold ore drops itself, one whatever the Fortune (that is vanilla knowledge, its source was not read); in 26.4.1 raw metal is multiplied by Fortune, and copper drops several even without it. A player sees: one lucky copper or Fortune III ore gives several clusters, each smelting to two ingots, so far more metal than the original's two ingots an ore. The spec says 'same count' and that ores now drop raw metal, but does not speak of this multiplication, so it may need a decision. Sure of both code paths; not tried in the game.
2. Hoe of Growth as bone meal. Java ItemElementalHoe.java:58,74 with Utils.java:54-82: for 5 wear it calls the sapling's grow method and the crop's fertilize method directly, with no chance roll in Thaumcraft's code; in 1.4.7 vanilla these finish the plant at once (vanilla knowledge, not read). Ours tools.rs:619 calls the engine's level.bone_meal, by its name today's bone meal, which adds a few stages to a crop and grows a sapling only by chance; I did not read the engine's function. A player sees: several clicks at 5 wear each where the original needs one. The spec says only 'works as bone meal'. Moderately sure.

COMPARED, both sources read
- Axe of the Stream, Pickaxe of the Core, Shovel of the Earthmover, Hoe of Growth, Sword of the Zephyr (tools.rs up to line 909; its client smoke after that not read).
- Casting wand: vis recharge, discount and payment, tooltip, crucible, Thaumonomicon, furnace and node magnet making, alembic pouring, crucible craft and spill, golem pickup. The shape tables in src/items/wand_structures.rs were not checked line by line.
- Wands of Fire and Lightning (server side), Equal Trade (WorldTicker#swapTicks), Excavation (server side; src/items/excavation.rs and swap_queue.rs only by their constants).
- Crucible: heating, boiling, melting, burning, spilling, leaking, water bucket, sounds. Its client froth and bubbles: only the Java was read.
- Repair enchantment timing on a player's gear.

READ ON ONE SIDE ONLY
- Infusion altar: Java source search (TileInfusionWorkbench) and our offer/pay code (infusion_altar.rs:70-241), but not the counterparts of each, so no verdict.
- Wand of Frost: Java only.

NOT COMPARED
Research, notes, Thaumonomicon and research table; aspect tables and derived aspects; alembic itself; infusion altar and arcane worktable; recipes; Portable Hole; goggles, robes, boots and thaumium armour; phials, essentia and wisp essence; keys; foods and nuggets; enchantment definitions; loot; dispensers; config options; client drawing of the wand streams and beam.

UNTESTED: everything under NOT COMPARED, for lack of context.

### 2026-12-29T07:30:20Z · @test-smith

[test-smith] partial: Most of area A's behaviour compared over two agents: 4 findings, 2 of them new (Repair mends the whole pack instead of the hotbar and armour; Haste boots also speed up mobs). Not compared: the data tables (recipes, research entries, aspect entries), the Thaumonomicon and other screens, crucible experiment messages, golem placers and mirrors.
Files: target/fleet/progress/tc3-recheck-a.md
STATUS: partial
TESTS: 0 added (review only). cargo test: all printed results ok (1041 + 5 + 1 + 1 + 15 passed, 0 failed, 1 ignored).
E2E: dry-run pass ([OK]). make e2e-gen was NOT run: it writes the port's tests/e2e_actions.json and this ticket forbids changing the port.

RANKED FINDINGS (none tried in the game)
1. Pickaxe of the Core, number of clusters (first agent). Java ItemElementalPickaxe.java:128-137 with Utils.java:792-817: the cluster stack has the count of the block's drop. Ours hooks/src/glue/items/tools.rs:237-250: it takes the count of the raw metal drop, broken with the pickaxe's Fortune. In 1.4.7 iron and gold ore drop themselves, one each (vanilla knowledge, source not read); today raw metal grows with Fortune and copper drops several. A player gets several clusters from one ore, so far more metal than the original. Sure of both code paths; may need a decision.
2. Repair enchantment, which slots (new). Java EventHandler.java:224-231 loops a < qw.h() over the main inventory, then 233-240 the 4 armour slots. Ours hooks/src/glue/items/worn.rs:174-215 (VisRepair::inventory_tick) mends in every slot of the player, as its comment and src/items/vis_repair.rs:1 say. qw.h() is InventoryPlayer.getHotbarSize, 9: known from the obfuscated name, the vanilla source was not read. A player sees: damaged Repair gear stored in the backpack mends and drains 1 vis a mending from the nearest node; in the original only the hotbar and worn armour did. The off hand is a choice our comment already explains. Fairly sure.
3. Hoe of Growth as bone meal (first agent). Java ItemElementalHoe.java:58,74 with Utils.java:54-82 calls the plant's own grow method for 5 wear, with no chance roll in Thaumcraft's code; in 1.4.7 that finishes it at once (vanilla knowledge). Ours tools.rs:619 calls level.bone_meal, by its name today's bone meal: a few stages for a crop, a chance for a sapling (engine function not read). A player needs several clicks at 5 wear each. Moderately sure.
4. Haste on mobs, minor (new). Java EventHandler.java:222 and 243-248: only a player wearing the boots gets the speed. Ours content/data/thaumrust_3/enchantment/haste.json gives it as minecraft:movement_speed attribute effects on the feet slot, which the game applies to any living thing. Haste is also in minecraft:non_treasure (content/data/minecraft/tags/enchantment/non_treasure.json:7), which as far as I know feeds the enchantments of armour mobs spawn with (not read). A player sees: a zombie in Haste III boots walks faster by 0.045. Sure of our file and the Java; that mobs spawn with it is from memory.

COMPARED, both sources read
First agent: the five elemental tools; casting wand; Wands of Fire, Lightning, Equal Trade and Excavation (server side); crucible.
This agent, no difference found unless listed above:
- Infusion altar: source search, offer, payment, shift-click. Arcane worktable: offer and use of the grid. Their wand charging was read, but recharge() itself was not.
- Alembic: add, take, spill.
- Glass and essentia phials.
- Portable Hole: createHole and TileHole on the server.
- Research table: aspects offered, all surroundings bonuses row by row, chances, losses, notes, lost research, knowledge fragments; experiment progress.
- Aspects derived from arcane and crafting recipes, and those of gear and enchantments.
- Goggles, robes and Traveller boots: powers and enchantment rules; the six enchantments' costs, levels, exclusions and item tags.
- Keys: messages, sounds, use.
- Alumentum: throw, explosion, burn time. Nuggets: food values, eating time, wolf food.

READ ON ONE SIDE ONLY, no verdict
- Learning from a Discovery: our glue and the Java read, but not the rule function right_click in src/items/research_items.rs:74.
- Ward::use_key, the click and recharge rules of the Portable Hole item, potion effects in with_contents, infusion recipes in the derived aspects: one side not read.
- Portable Hole sparkles, Wand of Frost, wisp essence: Java only.
- Greatwood log as fuel: Java Thaumcraft.java:114-120 gives 400; I did not find or look further for ours.

UNTESTED (not compared, context nearly full)
- Recipe tables (arcane, infusion, crucible, crafting) and their costs; the 85 research entries; the aspect table's entries.
- Thaumonomicon and all other screens, the research popup, HUD and client particles.
- Crucible experiment messages, golem placers, hand mirror, loot, config options, dispensers other than alumentum.

### 2026-12-29T07:30:20Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-29T07:38:37Z · @conductor

Split into a2, a3, b2, b3, c2.
