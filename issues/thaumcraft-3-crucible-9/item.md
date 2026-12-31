---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:o3-crucible-wand
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-crucible-5', '@thaumcraft-3-crucible-8', '@thaumcraft-3-known-3', '@thaumcraft-3-recipe', '@thaumcraft-3-research-18', '@thaumcraft-3-research-19', '@thaumcraft-3-research-21', '@thaumcraft-3-research-8', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Crucible crafting: result and experiment

One function for the casting wand to call on a crucible, once the vis is paid: choose, check the research, find or make the notes in the player's pack (paper and a use of the scribing tools), progress them, the messages, throw the item out, spill the rest. it-wand-service pays and calls it. Done: the crucible scenarios of research_progress pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Recipes come from the loaded book: `recipe_types::server_book` (server) and `client_book` (client), never a table of your own. Which metals exist is answered by `glue::smelting_bonus::metal_found`: use it for the transmutation recipes and entries. A recipe's result can be a '#tag': resolve it (issues/thaumcraft-3-crucible-16/item.md). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~120k tokens.
Covers: research_progress
Read first: spec Crucible crafting with the wand, Research notes progress
Java: ResearchManager:14-64, ResearchManager:233-262, ThaumcraftCraftingManager:138-156
Files: mods/thaumrust_3/hooks/src/glue/crucible_wand.rs

## Comments

### 2026-12-28T16:01:45Z · @hook-engineer

[hook-engineer] done: glue::crucible_wand: vis_cost(game, pos) and perform(game, pos, player) do the whole crucible craft (choice, research, notes, messages, result, spill). Compiled and unit-tested; not played, because the wand does not call it yet.
Files: mods/thaumrust_3/hooks/src/glue/crucible_wand.rs, planning/mods/thaumrust_3.engine/world.md
STATUS: done
HOOKS: none of its own, so no line in lib.rs: a function for the casting wand. The wand asks vis_cost (full price of all rounds; 0 when it only spills; None without a crucible), pays, then calls perform. glue/mod.rs already declares the module. '#tag' results give the tag's first item.
GAPS: no horizon gaps.
CHECK: make check-mods MOD=thaumrust_3 pass. make agent-gate MOD=thaumrust_3 FAIL at its first step, cargo fmt, only on src/render/arcane_bore.rs and src/research_table/mod.rs (not mine), so its later steps did not run. Run by hand instead: hooks crate fmt clean, hooks tests 309 passed (5 new), clippy no errors; its warnings for crucible_wand.rs that I saw are 'never used', until the wand calls it. Domain crate tests: 889 passed, 1 failed (render::arcane_bore, not mine).
Tests: the new ones cover known, refused and unrecorded crafts, notes growing to 100%, and the item's chance equal to the total progress. The chance formula and its rounding were already tested in src/research/notes.rs. The calls that need a running game (pack, chat, throwing out, spilling, tag results) have no unit test. None of the crucible scenarios was played.

## Resolution

### 2026-12-28T16:01:45Z · @conductor

glue::crucible_wand: vis_cost(game, pos) and perform(game, pos, player) do the whole crucible craft (choice, research, notes, messages, result, spill). Compiled and unit-tested; not played, because th
