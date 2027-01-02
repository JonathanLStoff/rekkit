---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:test-smith
- ticket
blocked_by: ['@tc3-java-config', '@tc3-jar-weather', '@tc3-notes-tint', '@tc3-queues', '@tc3-odd-ends', '@tc3-candle-tops']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the unit tests earlier agents asked for

# thaumrust_3: the unit tests earlier agents asked for

Write the tests of this list that do not exist yet (`grep -rn "fn <words>"` in `mods/thaumrust_3/src`, `hooks/src` and `tests` first; many were written since). A test that shows a difference from the Java stays out of the commit: describe it as a follow-up of type bug with file and line. Duplicates in the list are one test.

- Unit test amber_bearing_stone's fortune formula: uniform 1 to 1 + level. BlockCustomOre:85 gives 1 + nextInt(fortune + 1), uniform. Vanilla's ore_drops bonus gives the same range with more ones, which a live scenario cannot tell apart reliably; check the loot table's function (uniform_bonus_count, bonusMultiplier 1) in a unit test.
- Unit tests for the casting wand's tooltip text and the 50 discount cap. Neither can be proven by a scenario: no known step reads tooltip text, and worn gear gives at most 10%.
- a test that every recipe id of the book has a file. The book.rs tests call missing() with a stand-in for the loaded ids, so 25 misnamed golem files passed. Call it with the ids under content/data/thaumrust_3/recipe.
- check that no glue asks for the key of an item or block that has no JSON. The engine refuses unknown item and block keys when it prepares the parts, and unit tests and clippy do not show it. Warding had this fault for blocks. contract-check still lists as not in the port: portable_hole, wand_of_equal_trade, wand_of_excavation, goggles_of_revealing, boots_of_the_traveller, warded_jar, brain_in_a_jar and the thaumium tools and armour. I did not check whether other glue calls item_key or block_key for them. A check in make check-mods would catch it.
- require crucible recipes in the recipe/research test once their files exist. the_mods_recipes_and_research_find_each_other (src/research/mod.rs) only asserts grid > 0, since there are no thaumrust_3:crucible recipe files. After thaumcraft-3-recipes-3 writes them, also assert crucible > 0 and remove the comment above it, or the crucible half can pass while checking nothing.
- unit test for the 50% cap on the worn vis discount. WandManager#spendCharge:26 caps the total at 50, but the original's gear gives 10 at most, so no scenario can reach it. A total of 60 must still make 100 vis cost 50.
- unit test for the 50% cap on vis discounts. WandManager.java:26 min(50, sum): worn gear reaches only 10, so play cannot show the cap. Test sums of 10, 50 and 60.
- unit test for the thaumometer needle's angles. The photo scenarios pass for any movement of the needle, also in the wrong direction. HandheldItemRenderer:293-336 gives the angles, the 1/33 step a frame and the return to 0 without a node.
- unit test for the vis discount cap of 50%. WandManager#spendCharge:26 caps the discount at 50, but worn gear gives 10% at most, so no scenario can reach it. Test 0, 5, 10, 50 and 60 percent on a cost of 25, with Math.round (half up).
- unit test that all 26 sounds and 53 files are there. /playsound takes any name, so the scenario cannot prove a file is there. Names and files are in sounds.json's facts.
- unit test that each spawn switch removes only its own spawn. Config#initEntitySpawns:781-787. No agreed command or scenario step changes the config, so the attribute 'a config switch turns each of the two spawns off' cannot be proven in play. A test command or a harness step that sets an option would also do.
- unit test that sounds.json has the 26 sounds and all 53 files. The play scenario cannot tell a missing sound from a present one. The full table is sounds.json facts.sounds in the contract.
- unit test that the Thaumometer is uncommon and cannot be repaired. The notes of thaumometer.json ask for it. The rarity is in content/data/thaumrust_3/horizon/item/thaumometer.json, which the item ticket owns; repair was not checked.
- unit tests for Repair above level II and the 50% vis discount cap. Neither can be reached with these items in normal play: EventHandler:198-205 (interval 20 - min(15, (level - 2) x 2)) and WandManager:26.
- unit tests for chunk regeneration with a switch on. No scenario can show it: every saved chunk is marked with the current key (EventHandler:97-100), so an old chunk needs a changed config between two sessions. The scenario that covers the attribute passes on a port that never regenerates. The list is in chunk_regeneration.json's notes.
- unit tests for message round trips, client config swap and the 64-block receivers. One client on its own server cannot show these three networking attributes. networking.json facts.messages has the field layouts; the port must offer encode/decode, the config swap and the choice of receivers as functions.
- unit tests for messages, server config and the 64 block range. One client on its own server cannot show a refused message, two different configs or a receiver 65 blocks away. The list is in networking.json's notes.
- unit tests for particle counts, HUD gauge height, flux words and needle easing. These numbers are pure functions of the Java (GUITicker:230-255, ClientProxy:566-572, HandheldItemRenderer:291-337) and no scenario can measure them today.
- unit tests for phial and wisp essence tints, tooltips, sounds and creative tab entries. The scenarios cannot read these: 48 colours for ItemEssence (overlay ss_core.png#177 over #176) and ItemWispEssence (#179), the aspect's meaning and 'Holds N essentia' tooltips, liquid.swim at volume 0.25, one tab entry per aspect without unknown.
- unit tests for phial, wisp essence and filled jar tints and tooltips. No scenario step used here reads a tint or tooltip. Needed: the EnumTag colour of all 48 aspects on ss_core #177 and #179, the meaning tooltip, and 'Holds N essentia' (ItemEssence:48-65, ItemWispEssence:33-35, ItemJarFilledItem:110-117).
- unit tests for recipe NBT matching (arcane, infusion and the NBT-list kind). The original registers no recipe of the NBT-list kind and none carrying NBT was found in Config, so no scenario can reach it. Test in Rust: a recipe tag absent or different on the input fails, equal passes, extra tags pass (ShapedArcaneCraftingRecipes:78-88); the NBT kind needs any one listed tag on every input (ShapelessInfusionCraftingWithNBTRecipes:36-74).
- unit tests for research item tooltips, sounds and rarity. The harness steps cannot read tooltips or sound names. Test notes at 0, 19, 20, 33, 34 and 100% progress, the Discovery's name line, the Cheat Sheet line, and the learn (0.75) and page sounds.
- unit tests for the HUD and particle formulas. Photos cannot read them: gauge height (level / (2 x base) x 48, capped at 48), flux words and colours at 0/50/150/500, rise/fall arrow and flux bubble frames, vis bar width, and particle count 0 / x1 / x2. The builder should keep them as plain functions so they can be tested.
- unit tests for the arcane pressure plate's access list, setting sprites and warding. Key holders and other players need a second player, so no scenario can prove them (BlockWoodenDevice:273, :466-478). Sprites 55-57 by setting (:83-93) and the unbreakable, no-drop, restored plate with allow_warded_stone on (:99-134) are also not covered in play.
- unit tests for the aspect list, enchantment data, loot weights and config defaults. These facts are in the four contract_b files, but no scenario can show them in play.
- unit tests for the infernal furnace's flux chance and bonus exclusion list. TileArcaneFurnace:227-258: 1 in 15 + 5 x bellows for 1 Fire or Evil flux, and no nuggets for excluded inputs. Neither can be shown reliably in play.
- unit tests for the magic mirror's throw and cross-dimension link. Pickup delay 20, speed 0.15 out of the face, spawn 0.3 behind the centre (TileMirror#transport:140-150), an unloaded dimension keeping the link (#isLinkValid:73-76) and the destination's dimension name on the drop cannot be shown by a scenario.
- unit tests for the mobs' spawn entries, rare drops and experience. Angry zombie weight 6, group 1; the giant's rare drop (one of thaumium ingot, carrot, potato, amber) and 15 experience; the wisp's 5 experience. No scenario measures them.
- unit tests for the regeneration decision, steps and seed, and for the bonus of tin, silver, lead and dusts. These depend on config, on other mods' ingots and on rolls, which the ticket wants proven by fixed seed and not in play.
- unit tests for the wizard tower's pool file, the doubled nugget offer and the wizard texture. Weight 15, the limit per village, the offer listed twice and the skin's pixels cannot be proven by a scenario.
- unit tests for the world wands' and portable hole's rules that scenarios cannot show. Sounds, per-dimension swap queue, dropped swaps, per-player dig count, wear charged at the next pull and the full hole blacklist tag have no scenario; they need tests in mods/thaumrust_3/tests once the items exist.
- unit tests over aspect_table, definitions, entries and defaults in the four contract files. Aspect names, colours and flags, reduceAmount and negative amounts, enchantment weights and costs, exact loot weights and the config defaults cannot be read in play.
- command or unit test for the two mob spawn switches turned off. Config.java:781, 785: no allowed command changes the config, so the switch-off half of the L3 attribute is not proven by its scenario.
- check that wands cannot be repaired by combining two. ItemWandBasic sets canRepair = false and isRepairable() = false. Leaving out minecraft:repairable only stops repair with a material; two damaged wands may still combine on an anvil, in a grindstone or in the crafting grid, which data cannot refuse. Not tested in game.
- confirm the creative tab's alumentum entry and icon resolve to a registered item. The first check-mods run failed with 'thaumrust_3:alumentum is not one of this mod's items or block items', and horizon/item/ did not exist at the end of this run. The last run stopped on another error, so this may still be open.
- check that sword_of_the_zephyr's enchantment tags exist in 26.4.1. minecraft:enchantable/melee_weapon and enchantable/durability were written from memory. If a name is wrong the sword silently gets no sharpness, knockback, looting or unbreaking at the enchanting table.

Acceptance: `cargo test --locked` in both crates and `make agent-gate MOD=thaumrust_3` pass; the report lists each point as existed / written (file) / bug found.

owns: mods/thaumrust_3/tests, mods/thaumrust_3/src, mods/thaumrust_3/hooks/src

## Comments

### 2026-12-28T23:58:32Z · @test-smith

[test-smith] done: 15 tests added and 2 strengthened, all passing; most points already had tests; one bug found: damaged wands can be combined to repair them.
Files: mods/thaumrust_3/tests/original_data.rs, mods/thaumrust_3/tests/e2e_actions.json, mods/thaumrust_3/src/research/mod.rs, mods/thaumrust_3/src/research/book.rs
TESTS: 15 added in tests/original_data.rs, 2 strengthened in src/research; all pass (main crate 1062, hooks 597).
E2E: dry-run pass; e2e-gen added one entry (crystal_capacitor placed on stone), checked against its contract, draft mark removed. agent-gate passed. Not played in game.
How checked: 'existed' means a test on that subject was found; many were matched by name and not read line by line. The decompiled Java is not on this machine, so new tests compare with the contract's facts and the ticket's Java lines.

EACH POINT (file):
- amber fortune: written (tests/original_data.rs)
- casting wand tooltip, 50 discount cap (5 points): existed (src/items/wand_vis.rs)
- every book recipe id has a file: written (src/research/book.rs every_key_of_the_original_resolves)
- glue keys without JSON: written (tests/original_data.rs, two tests; a text scan resolving constants by module, it does not follow arrays or renamed imports). None missing found.
- crucible recipes in the research test: written (src/research/mod.rs)
- thaumometer needle angles and easing: existed (src/client/needle.rs)
- 26 sounds, 53 files (2 points): written (tests/original_data.rs)
- spawn switches (2 points): existed (src/config.rs, hooks mobs/mod.rs)
- thaumometer uncommon, no repair: written (tests/original_data.rs)
- Repair above II: existed (src/items/vis_repair.rs)
- chunk regeneration, steps, seed (2 points): existed (hooks worldgen/regen.rs)
- messages, client config, 64 blocks (2 points): existed (src/net.rs)
- particle counts, HUD gauge, flux words, vis bar (2 points): existed (src/client/goggles_hud.rs, wand_hud.rs, hooks client/particles.rs)
- phial, wisp essence, filled jar tints, tooltips, sounds, tab (2 points): existed (hooks items/essentia.rs, essentia_jar.rs)
- recipe NBT matching: existed (src/recipes/grid.rs, infusion.rs)
- research item tooltips and sounds: existed (src/items/research_items.rs, hooks items/research_items.rs)
- pressure plate access, sprites, warding: existed (src/arcane_pressure_plate.rs, src/warding.rs)
- aspect_table, enchantments, loot weights: written (tests/original_data.rs); aspect list arithmetic and config defaults: existed (src/aspects/list.rs, src/config.rs)
- furnace flux and exclusion list; tin, silver, lead and dusts: existed (src/infernal_furnace.rs, src/recipes/bonus.rs)
- mirror: throw and links existed (src/magic_mirror); pickup delay 20 written (tests/original_data.rs)
- mob spawn weights, experience, giant's rare drop: written (tests/original_data.rs)
- wizard tower: limit, doubled nugget offer and skin existed (hooks worldgen/tower.rs, villager_look.rs, src/worldgen/wizard_trades.rs); chest weights written (tests/original_data.rs). The pool weight is 1, not the original's 15: deliberate, explained at tower.rs:279 and asserted by an existing test.
- world wands and hole: queue, dropped swaps, per-player digs, wear and blacklist existed (src/items/swap_queue.rs, excavation.rs, src/portable_hole.rs)
- wands combining: bug found (follow-up)
- alumentum tab entry and icon: written (tests/original_data.rs), every tab entry resolves
- zephyr sword tags: written (tests/original_data.rs); both tag names were confirmed in the 26.4.1 game jar

UNTESTED: the name and volume of the equal trade and excavation wands' sounds (only the rumble's timing is tested); that wands cannot be combined, because of the bug.
git ls-files prints nothing for src/research/mod.rs or tests/, so these files look untracked: the conductor should check they get into the commit.

## Resolution

### 2026-12-28T23:58:32Z · @conductor

15 tests added and 2 strengthened, all passing; most points already had tests; one bug found: damaged wands can be combined to repair them.
