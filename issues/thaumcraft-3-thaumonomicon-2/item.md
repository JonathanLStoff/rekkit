---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-gui-research-pages
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@thaumcraft-3-thaumonomicon', '@thaumcraft-3-research-12', '@thaumcraft-3-research-10', '@thaumcraft-3-research-11', '@truly-astonishing-transport', '@markedly-fixed-cactus', '@thaumcraft-3-book', '@thaumcraft-3-book-2']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Thaumonomicon pages: frame, text and crucible

The open book with two pages, arrows, going back, text pages, crucible pages, changing alternatives and the click on an ingredient to its research. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `screens.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Recipes come from the loaded book: `recipe_types::server_book` (server) and `client_book` (client), never a table of your own. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~150k tokens.
Covers: research
Read first: spec Thaumonomicon recipe pages
Java: GuiResearchRecipe:84-197, GuiResearchRecipe:768-901
Files: mods/thaumrust_3/src/thaumonomicon_pages.rs, mods/thaumrust_3/hooks/src/glue/blocks/thaumonomicon_pages.rs

## Comments

### 2026-12-28T15:22:19Z · @domain-builder-pro

[domain-builder-pro] done: The Thaumonomicon's open book: frame, name, arrows with sound, text pages, crucible pages with tooltips, alternatives that change each second, and the click on an ingredient to its research. Wired into lib.rs. Compiled and unit-tested, not played.
Files: mods/thaumrust_3/src/thaumonomicon_pages.rs, mods/thaumrust_3/hooks/src/glue/blocks/thaumonomicon_pages.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/screens.md
STATUS: done. TEST: cargo test (domain) 758 passed, 1 failed: warding::tests::the_blocks_asked_for_are_those_the_content_defines, not this ticket's file (follow_up); the 11 tests of thaumonomicon_pages pass. cargo clippy (domain) -D warnings: clean. Hooks crate: 275 tests pass; clippy without -D warnings has no errors. It has 4 dead-code warnings in my glue file (draw_recipes_with, PageDraw.cycle, PageDraw::ingredient, click_hint), all waiting for their first caller, thaumonomicon-3; other tickets' files have such warnings too. contract-check: 125 problems in the mod, see the summary of the research filter in this report's last line. NOT PLAYED: no scenario was run, and no photo was looked at: places, the uniform font of the text pages and the tooltip box are from the Java and the engine's documentation only. FOR thaumonomicon-3 and -4: in thaumonomicon_recipes::register call thaumonomicon_pages::draw_recipes_with(f), f: fn(&mut PageDraw, Kind, &str). Until then arcane, infusion, crafting and compound pages are blank. PageDraw::ingredient does the tooltip, 'Click for research' and the click; cycle.shown(&list) the alternatives. The click itself has not been exercised by any page yet, since crucible pages have no ingredients. CHOICE: as in the Java (drawArcaneCraftingPage, findRecipeReference) an ingredient leads to its research also when the reader has not finished it; the spec says 'another finished research'. A key with no entry gives no hint, where the original would crash. ENGINE looked up and added to screens.md: ItemResource::tooltip, gui_tooltip, play_local_sound from &dyn ClientHost. DEFERRED: nothing of this ticket. CORE-NEEDS: none. No contract problem is listed for research, research_book or the Thaumonomicon if the filter printed nothing.

## Resolution

### 2026-12-28T15:22:19Z · @conductor

The Thaumonomicon's open book: frame, name, arrows with sound, text pages, crucible pages with tooltips, alternatives that change each second, and the click on an ingredient to its research. Wired int
