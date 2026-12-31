---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:be1-gui-research-structures
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@thaumcraft-3-thaumonomicon-3', '@thaumcraft-3-research-12', '@thaumcraft-3-research-10', '@thaumcraft-3-research-11', '@truly-astonishing-transport', '@markedly-fixed-cactus', '@thaumcraft-3-book', '@thaumcraft-3-book-2']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Thaumonomicon pages: vanilla crafting and structures

Pages for vanilla crafting recipes and for compound ones (a structure in layers), with tooltips. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): structure page must draw lava, which has no item (thaumcraft-3-structure). Also left for it by others (detail in issues/<name>/item.md): page keys for vanilla crafting recipes and structures (thaumcraft-3-page). Recipes come from the loaded book: `recipe_types::server_book` (server) and `client_book` (client), never a table of your own. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~140k tokens.
Covers: research
Read first: spec Thaumonomicon recipe pages
Java: GuiResearchRecipe:490-609, GuiResearchRecipe:611-766
Files: mods/thaumrust_3/src/thaumonomicon_recipes.rs, mods/thaumrust_3/hooks/src/glue/blocks/thaumonomicon_recipes.rs

## Comments

### 2026-12-28T15:33:45Z · @domain-builder-pro

[domain-builder-pro] done: The Thaumonomicon draws its crafting table pages and its structure pages, with tooltips and the click to an ingredient's research. Compiled and unit-tested, not played.
Files: mods/thaumrust_3/src/thaumonomicon_recipes.rs, mods/thaumrust_3/hooks/src/glue/blocks/thaumonomicon_recipes.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/screens.md
STATUS: done
FILES: as listed; in lib.rs one line in datapack_sync, in screens.md two lines.
TEST: cargo test on mods/thaumrust_3: pass (791; the thaumonomicon tests again after the last formatting). cargo clippy --all-targets -D warnings on mods/thaumrust_3: pass. The hooks crate compiles; clippy without -D warnings names nothing in this ticket's glue file. With -D warnings the hooks crate fails on other files (unused functions, a collapsible if). make contract-check: 120 problems in the mod, none that names research or the Thaumonomicon. No scenario was played.
HOW: Crafting pages read the loaded minecraft:crafting recipes, so data packs count; datapack_sync now asks for that whole type, which sends every crafting recipe to each client at join and reload. Markers take turns each second, one that a data pack removed is left out, tags and lists in ingredients take turns too. Structure pages draw the ground, the cost, the blocks and the posts; the nearest post covers the blocks, the others are drawn behind them, which replaces the original's depth test. Lava is the first picture of block/lava_still, flat, with the tooltip 'Lava'; if the engine does not know that sprite it is draw.fluid's flat colour.
UNCONFIRMED: that the GUI finds the sprite block/lava_still (from the engine's docs, not from play).
DEFERRED: nothing.
CORE-NEEDS: nothing.

## Resolution

### 2026-12-28T15:33:46Z · @conductor

The Thaumonomicon draws its crafting table pages and its structure pages, with tooltips and the click to an ingredient's research. Compiled and unit-tested, not played.
