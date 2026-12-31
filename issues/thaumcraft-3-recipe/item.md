---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o1-recipe-load
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-arcane-22', '@thaumcraft-3-arcane-23', '@thaumcraft-3-arcane-24', '@thaumcraft-3-crucible-7', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Recipe types: loading and look-up

Read thaumrust_3:arcane, thaumrust_3:infusion and thaumrust_3:crucible recipe JSON into those forms (research, cost, aspects, shaped or shapeless, components), in a fixed order; find a recipe by its result, a result's research, and the recipe a research key names for the book. Write the JSON shape at the top of book.rs: the it-recipes tickets follow it. Done: one recipe of each kind loads and is found in a test. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `screens.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~110k tokens.
Covers: arcane_crafting, infusion_crafting, crucible_alchemy
Read first: spec Arcane and infusion recipe matching, Crucible recipe matching
Java: ThaumcraftApi:255-287
Files: mods/thaumrust_3/src/recipes/book.rs, mods/thaumrust_3/hooks/src/glue/recipe_types.rs

## Comments

### 2026-12-28T05:33:24Z · @hook-engineer

[hook-engineer] done: Arcane, infusion and crucible recipe JSON is read into a RecipeBook in a fixed order, with look-ups by grid, result, result's research and page key. The types are registered, synced to clients and cached in the hooks crate. Unit-tested only: not yet run in the game.
Files: mods/thaumrust_3/src/recipes/book.rs, mods/thaumrust_3/hooks/src/glue/recipe_types.rs, mods/thaumrust_3/hooks/src/glue/mod.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/world.md
STATUS: done
HOOKS: register -> glue::recipe_types::register -> declares the 3 recipe types with raw JSON serializers; tags_updated -> data_changed -> drops the cached books; datapack_sync -> sync -> sends the 3 types to the clients; recipes_received -> received -> drops the client's book.
GAPS: none in horizon.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; 8 new tests in recipes::book pass, 116 hooks tests pass; no clippy errors, but server_book, client_book, cached and load warn as unused until a caller exists.

For the it-recipes tickets: the JSON shape is at the top of book.rs, and a test loads its three examples. `order` is required (the line number in Config#initRecipes will do); arcane and infusion share one order. `recipe_key` only where the original gives a second key. Use a tag ingredient (`#ns:tag`) where the original takes any damage of what are now separate items (logs, candles). Limit: an item named in a recipe beside a tag that contains it counts only as itself, not as the tag.
For callers: server_book(host) / client_book(host) give Arc<RecipeBook>; find_arcane, find_infusion, crucible_recipes, grid_recipe_of, crucible_recipe_of, research_of, reference_of, grid_recipe_for, crucible_recipe_for; book::grid_item turns a rekkit_core ItemStack into a GridItem; GameFacts(host).in_tag answers in_tag.
A bad recipe file is logged and left out. No recipe files exist yet, so loading through the engine was not exercised.

## Resolution

### 2026-12-28T05:33:24Z · @conductor

Arcane, infusion and crucible recipe JSON is read into a RecipeBook in a fixed order, with look-ups by grid, result, result's research and page key. The types are registered, synced to clients and cac
