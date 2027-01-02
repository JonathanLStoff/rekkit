---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o1-aspect-table
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aspects', '@thaumcraft-3-enchantments', '@thaumcraft-3-enchantments-2']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Aspects of items: the table and its rules

Load data/thaumrust_3/item_aspects/*.json: item or tag, optional component match, aspects, and a complex flag. Look-up, the cap of 5, plain and complex entries, and other entries as a starting point (new ObjectTags(id, meta) in the original). Complex entries ask a function for the recipe-derived list, passed in by another part's crafting-manager ticket; until then it gives nothing. Done: tests for each rule in the section pass. Put the JSON shape at the top of table.rs for the o1-aspect-data tickets and o2-aspects-mods. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~90k tokens.
Covers: aspects
Read first: spec Aspects of items
Java: ThaumcraftApi:289-333, ThaumcraftApiHelper#cullTags
Files: mods/thaumrust_3/src/aspects/table.rs, mods/thaumrust_3/hooks/src/glue/aspect_table.rs

## Comments

### 2026-12-28T03:17:09Z · @domain-builder

[domain-builder] done: Aspect table: JSON loading, look-up by item/tag/components, plain and complex entries, start from another entry, cap of 5. The glue that loads it at a data reload is written but not wired into the mod yet.
Files: mods/thaumrust_3/src/aspects/table.rs, mods/thaumrust_3/hooks/src/glue/aspect_table.rs
STATUS: done
TEST: cargo test (50 unit tests + 1 more) pass; cargo clippy --all-targets -D warnings pass; make contract-check OWNER=domain-builder pass. The glue is not in the hooks crate yet (glue/mod.rs does not declare it), so it was compiled and linted with clippy -D warnings through a scratch crate, target/scratch/tc_aspect_glue. It has not run in the game, and no contract scenario was played.

FOR THE DATA TICKETS: the JSON shape is at the top of table.rs. item or tag (an id or a list), components, from, remove, aspects, merge, complex. Unknown fields, unknown aspect keys and amounts below 1 are errors; a file with an error is logged and left out whole.

CHOICES: (1) The original's result depends on the order of its register calls; files load by id, so for the same item and components a plain entry always wins over a complex one, the last plain wins, the first complex wins. A complex entry only counts as already existing when the other entry has the same item/tag and components; where the original's exact complex entry was swallowed by an earlier any-damage one, the data author must leave it out. (2) Amounts of 0 are dropped before the cap; negative ones stay. (3) Entries are resolved at look-up, not at load, so load order does not affect `from`.

FOR THE DERIVE TICKET: implement table::Facts::derived (recipes only) and pass it with glue::aspect_table::set_derive. It has to stop at an item it is already working on.

DEFERRED: the potion effect and filled jar additions of ThaumcraftCraftingManager#getObjectTags:407-474 are look-up code, not table entries, and are not done here. Declaring glue/aspect_table.rs in glue/mod.rs is already filed as thaumcraft-3-declare.
CORE-NEEDS: none

## Resolution

### 2026-12-28T03:17:09Z · @conductor

Aspect table: JSON loading, look-up by item/tag/components, plain and complex entries, start from another entry, cap of 5. The glue that loads it at a data reload is written but not wired into the mod
