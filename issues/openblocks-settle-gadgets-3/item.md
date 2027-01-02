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

# openblocks: settle contracts: info_book, sonicglasses

Two writers wrote these contracts without seeing each other: writer A in planning/mods/openblocks.contract/, writer B in planning/mods/openblocks.contract_b/. You are the third and may read and edit both files of your names, and no others. Read planning/mods/openblocks.steps.md first; its rule about one folder does not apply to you, its other rules do. Then for each name:

1. `make contract-compare MOD=openblocks 2>&1 | grep "<name>:"` shows the differences. Settle each from the Java member that decides it, never by taking one writer's word, and write the same right value into both files (texture paths without assets/ and without #; no keys that `make contract-check SCHEMA=1` does not have: move such facts into `java` or `use`). One `use` text in both.
2. `covers` holds the attribute text of planning/mods/openblocks.features.json, word for word, without `L3: `. Texts there were changed after some files were written: bring the old ones up to date.
3. Every attribute a step can test has a scenario in at least one file. Add what is missing; planning/mods/openblocks.steps.md shows sneaking, screens, recipes, redstone, settings, loot, worn things.
4. Correct every scenario that breaks a rule of that page: a state that relies on a default direction, a `sneak` option, `give` followed by `hold`, a regex that puts a property next to its value, 0.5 in `summon` or `tp`, a check that cannot fail.
5. Where both files prove the same thing, keep the stronger scenario and delete the other. No two scenarios of a name have the same title.
6. Decisions 9 to 17 in planning/mods/openblocks.groups.md win.

Done: `make contract-compare` names no difference for your names, and writer A's check and `py -3 target/fleet/check_b.py <names>` name no placeholder and no broken step in your names. An attribute that only the other file covers may stay listed by one of the two checks; one that no file covers is named in the report's notes with the reason.

Size: ~90k tokens.
Covers: info_book, sonicglasses
Files: planning/mods/openblocks.contract/info_book.json, planning/mods/openblocks.contract_b/info_book.json, planning/mods/openblocks.contract/sonicglasses.json, planning/mods/openblocks.contract_b/sonicglasses.json

## Comments

### 2026-12-30T01:22:05Z · @test-smith

[test-smith] done: info_book and sonicglasses contracts settled: identical files in openblocks.contract and openblocks.contract_b; make contract-compare names no difference for either; check_b and contract-check name only two uncovered parts (info_book pages, sonicglasses loot), explained in notes.
Files: planning/mods/openblocks.contract/info_book.json, planning/mods/openblocks.contract_b/info_book.json, planning/mods/openblocks.contract/sonicglasses.json, planning/mods/openblocks.contract_b/sonicglasses.json
TESTS: 0 added to mods/; scenarios written: info_book 7, sonicglasses 6 (in each contract file). E2E: not run (the ticket says build nothing and run no e2e target; so cargo test, make e2e-gen and make e2e-mod DRY_RUN=1 were skipped; the fleet brief asks for them, the ticket overrides). UNTESTED: (1) info_book L4 'the book's pages ...': no step can reach a page past the opening spread (GuiInfoBook#createRoot, lines 68-109: blank, intro, credits, contents at page 4, sections, changelog; no step turns a page or clicks a book button), so the opening is checked by photo only; not covered by any file, reason stated. (2) sonicglasses L3 'loot into the dungeon chest when sonicGlassesLoot is on (weight 2)': Config.java 315 default false, so a setting must be turned on first, and a count that fails less than once in 1000 needs the dungeon pool's total weight (vanilla ChestGenHooks, not in the mod's Java); not covered by any file, reason stated. (3) sonicglasses L1 parts: 'helmet only' (no step says a slot is refused), creative tab and render index 2 are not visible to a step; only registration and stack are checked. (4) sonicglasses L4 sound icons: the harness has no sound; only the first-person dim (SoundEventsManager#renderEvents lines 157-165) is tested. (5) info_book 'client only' rule: the harness plays on the client. DIFFERENCES DECIDED: info_book name: A 'Info Book', B 'World Domination with OpenBlocks'; lang en_US item.openblocks.info_book.name=World Domination with OpenBlocks (OpenBlocks jar) -> lang value in both. info_book tab: B key 'tab' not in the contract schema -> moved into java/use text (ItemInfoBook ctor, func_77637_a tabOpenBlocks, ItemInfoBook.java line 13). info_book use: one text written; right click in air client only, returns the stack (ItemInfoBook#func_77659_a lines 17-21); join grant (EntityEventHandler#onEntityJoinWorld lines 76-87, Config.spamInfoBook default true, Config.java 327; full inventory drops the book; givenManual persistent tag). info_book scenarios: A's 'keeps in hand' used give+hold -> hold only; B's menu regex 'GuiInfoBook|[Bb]ook' could match the held book in an inventory reply, so it cannot prove a screen: replaced by A's photo test; B's 'Miscellanea on the contents page' removed (page 4, unreachable, see UNTESTED 1); A's 'first page' photo duplicate removed; A's relog scenario kept (only one that covers the given-once text); recipe: Config.java 799-800 ShapelessOreRecipe clay_ball (field_151119_aD) + book (field_151122_aG), names verified in the names table; B's paper negative and A's book-alone negative both kept (they catch different mistakes), B's reload_chunk kept on the full recipe. sonicglasses tab: B key removed, OpenBlocks tab in text (ItemSonicGlasses ctor line 24). sonicglasses armour texture: B wrote openblocks:textures/models/glasses.png; written as openblocks/textures/models/glasses.png (ItemSonicGlasses#getArmorTexture line 50). Armour facts (ItemSonicGlasses ctor line 23: IRON, render index 2, type 0; isValidArmor line 27-28) and the max stack 1 / durability 165 / armor 2 / toughness 0 were the same in both. sonicglasses use: B's dim text is right (glasses_obsidian.png is textures/misc/, SoundEventsManager line 33; sonicGlassesOpacity 0.95 Config.java 138; sonicGlassesUseTexture true Config.java 141); A had none. sonicglasses recipe: Config.java 657-663 rows ihi/oso/blank, stickWood, iron_helmet, obsidian, ingotIron; A's 'no obsidian in bottom row' removed slot 5, which is the middle row's right obsidian: renamed. A's worn-wear covers were empty: merged into one level-2 scenario covering the armour and wear text, with the worn durability read from equipment.head (after equip the glasses are not in the inventory, so B's inventory read could not show wear). B's 'worn helmet draws' only read armour and inventory: replaced by an F5 photo diff from behind (min_changed 100 is our threshold, not from the Java). Added an item replace of armor.head to air before each equip scenario so that each starts bare (assumes fresh state per scenario). Expected 'missing -> content-author in the contract, not in the port' lines are normal: no code exists.

## Resolution

### 2026-12-30T01:22:05Z · @conductor

info_book and sonicglasses contracts settled: identical files in openblocks.contract and openblocks.contract_b; make contract-compare names no difference for either; check_b and contract-check name on
