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
- role:test-smith
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: recheck: research entries, aspect tables, Thaumonomicon and its screens

# thaumrust_3: recheck: research entries, aspect tables, Thaumonomicon and its screens

A review only: change no file of the port. Write each finding to target/fleet/progress/<this ticket>.md when you make it. One context holds about ten classes: compare those a player meets first.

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



Area: Research entries (Config's ResearchItem list: key, tags, place, parents, siblings, flags; pages), the aspect tables of blocks and items, the Thaumonomicon map, pages and search, the research popup. Ours: mods/thaumrust_3/src/research, src/aspects, src/thaumonomicon*, hooks/src/glue/blocks/thaumonomicon*.

Acceptance
- [ ] The report lists what was compared and what was not.
- [ ] Findings with both places, ranked.

owns: (nothing: read only)

## Comments

### 2026-12-29T07:41:31Z · @test-smith

[test-smith] partial: Recheck stopped at the context budget: research entries, aspect tables and most of the screens compared, 2 low-ranked findings; research.xml texts, page recipe keys and the pause check are left, and the brief's three commands were not run.
STATUS: partial
TESTS: 0 added; cargo test NOT run
E2E: e2e-gen and dry-run NOT run (e2e-gen also writes a draft file, while the ticket says to change no port file)
UNTESTED: see NOT COMPARED

FINDINGS, ranked
1. Raw metals have no aspects. Original: the ore block a player picks up has them, iron Metal 6 Rock 2 (Config.java:1913), gold Metal 6 Rock 2 Valuable 4 (Config.java:1930), oreCopper Metal 5 Exchange 1 Rock 2 (Config.java:2862-2864). Ours: iron_ore, gold_ore and c:ores/copper have entries (item_aspects/vanilla_plain.json, src/aspects/objects_mods.rs:16), but a search of item_aspects for raw_ finds nothing and objects_mods.rs has none. If mining gives raw_iron/raw_gold/raw_copper as in the current game, the player sees no aspects on them and cannot use them in the crucible or research table. Sure of the missing entries; the effect is inferred (drops and recipe-derived result not checked in game). The 1.4.7 original has no raw metals, so it is an adaptation gap and a choice of amounts.
2. Inventory key is fixed to E. Original closes the map and leaves the pages with the player's bound key (GuiResearchWindow.java:88, GuiResearchRecipe.java:77). Ours compares with key.keyboard.e (hooks/src/glue/blocks/thaumonomicon_map.rs:33 and :216). A player who rebound it cannot close with that key, and E still closes. Sure; the comment at line 32 says the engine does not tell a mod the binding, which I did not verify.

COMPARED, no difference seen
- All 85 research entries by script: key, aspects and amounts, column, row, parents, hidden parents, siblings, flags, metal condition; icons by eye (Config.java:2158-2780 against entries_a..d.rs). BALC and BART get their parents later in the original (2242, 2279); ours has them.
- Map: limits, drag, glide, background, lines, frames, tints, pointing, tip, click, reopening (GuiResearchWindow.java:43-431).
- Pages: frame, title, arrows, sound, crucible, arcane, infusion, structure, shaped crafting layout, reference click (GuiResearchRecipe.java:49-690, 768-917).
- Popup clock, layout, queue, map position (GuiResearchPopup.java:57-179). The original's joke texts when the achievement DNSAchieve exists (Config.java:3088-3096) are not in our popup.
- Book item use and cheat sheet without popup; login, death and single completion (ItemThaumonomicon.java, PacketHandler.java:323-404, 681-710, ResearchManager.java:358-468).
- Aspect tables by eye: Config.java:1843-2097 against item_aspects/*.json; 2822-3086 against objects_mods.rs, where the xychorium, xychoridite and natural aluminium names are left out.
- Aspects of potions, gear, enchantments and recipes (ThaumcraftCraftingManager.java:386-1028 against bonus.rs, derive.rs).

NOT COMPARED, left for the next agent
- research.xml names, texts and pages against the lang file and pages.json (assets/decompiled/Thaumcraft/thaumcraft/resources/research.xml).
- Config.java:800-961 and the later craftingRecipesForResearch puts against src/research/book.rs, including structures. Check whether a crafting page with several recipes should change: GuiResearchRecipe.java:613-627 reads only the first, ours cycles through all it finds (src/thaumonomicon_recipes.rs:250-258).
- Shapeless crafting page (GuiResearchRecipe.java:690-766).
- cullTags against src/aspects/table.rs:51; armour and tool numbers of the mod's own gear (ThaumcraftApi.java:22-25) against bonus.rs:79.
- Whether our map and pages pause a single player game: the original's do not (GuiResearchWindow.java:428, GuiResearchRecipe.java:894). Start at horizon/crates/horizon-client/src/game/interface/pointer_capture.rs:63.
- glue/aspect_table.rs, the end of glue/derived_aspects.rs (reload on client and server), the map search if there is one (none seen in GuiResearchWindow).
- cargo test, make e2e-gen, make e2e-mod DRY_RUN=1.

The progress file has the compared parts and the two candidates; this report is the full list. Scratch files (not part of the port): target/fleet/scratch-a2, with cmp.py for the entries.

## Resolution

### 2026-12-29T07:59:03Z · @conductor

Compared: research entries, map, pages, popup, aspect tables. Its candidates are taken up.
