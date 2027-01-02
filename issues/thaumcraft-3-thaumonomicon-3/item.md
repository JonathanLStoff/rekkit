---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:be1-gui-research-recipes
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@thaumcraft-3-thaumonomicon-2', '@thaumcraft-3-research-12', '@thaumcraft-3-research-10', '@thaumcraft-3-research-11', '@truly-astonishing-transport', '@markedly-fixed-cactus', '@thaumcraft-3-book', '@thaumcraft-3-book-2']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Thaumonomicon pages: arcane and infusion

Pages for arcane and infusion recipes, with tooltips and the NERFED stamp. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Recipes come from the loaded book: `recipe_types::server_book` (server) and `client_book` (client), never a table of your own. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~140k tokens.
Covers: research
Read first: spec Thaumonomicon recipe pages
Java: GuiResearchRecipe:199-334, GuiResearchRecipe:336-488
Files: mods/thaumrust_3/src/thaumonomicon_recipes.rs, mods/thaumrust_3/hooks/src/glue/blocks/thaumonomicon_recipes.rs

## Comments

### 2026-12-28T15:26:59Z · @domain-builder-pro

[domain-builder-pro] done: The Thaumonomicon draws its arcane and infusion pages from the loaded recipe book, with tooltips, the click to an ingredient's research, turning alternatives, aspects and the NERFED stamp. Compiled and unit-tested, not played.
Files: mods/thaumrust_3/src/thaumonomicon_recipes.rs, mods/thaumrust_3/hooks/src/glue/blocks/thaumonomicon_recipes.rs, planning/mods/thaumrust_3.engine/screens.md
STATUS: done. TEST: cargo test (domain) 773 passed, 0 failed; cargo clippy (domain) -D warnings clean; hooks crate: clippy reports no errors and nothing for this file, cargo test run at the end. contract-check: 120 problems in the mod, none of the lines name research or the Thaumonomicon. NOT PLAYED: no scenario was run and no photo looked at; places are from the Java. WIRED: register calls thaumonomicon_pages::draw_recipes_with(draw); no line in lib.rs needed. FOR thaumonomicon-4: draw_recipes_with takes one function only, and it is now draw() in glue/blocks/thaumonomicon_recipes.rs; its empty arm for Kind::Crafting and Kind::Compound is where those pages are to be called. SPEC DIFFERS FROM JAVA: the spec says door pages are stamped NERFED; the Java names ARCANEDOOR only in drawArcaneCraftingPage (line 322), and the door's page is an infusion one, whose method has no stamp, so the door is never stamped; the port follows the Java. CHOICES: a tag ingredient (wool, logs) turns with the page's own seconds, where the original uses the player's age; aspects are in order of name, the original's is that of a HashMap. Warded stone, one fake recipe in the original, is found by the 16 recipes' results and turns together with its dye. DEFERRED: crafting and compound pages (thaumonomicon-4). CORE-NEEDS: none.

## Resolution

### 2026-12-28T15:26:59Z · @conductor

The Thaumonomicon draws its arcane and infusion pages from the loaded recipe book, with tooltips, the click to an ingredient's research, turning alternatives, aspects and the NERFED stamp. Compiled an
