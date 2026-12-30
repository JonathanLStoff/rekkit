---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-wand-vis
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-8', '@thaumcraft-3-casting', '@thaumcraft-3-casting-2', '@thaumcraft-3-casting-3', '@thaumcraft-3-item-92', '@thaumcraft-3-mobs', '@thaumcraft-3-mobs-2']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Casting wands: vis, discount and spending

Vis on the stack, charging in any slot at each tier's interval, the crafted wand's empty start, the tooltip, and has/spend functions with the worn discount (at most 50%), creative rule, message and sound. Every feature that a wand pays for calls these. Vis comes from the aura system: call its functions, do not copy it. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): call the aura functions from wands, mirrors, crucible, node placement and the other users of vis (thaumcraft-3-call-12). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~110k tokens.
Covers: wand_of_the_apprentice, wand_of_the_adept, wand_of_the_thaumaturge, wands
Read first: spec Casting wands
Java: WandManager:13-88, ItemWandCasting:61-85
Files: mods/thaumrust_3/src/items/wand_vis.rs, mods/thaumrust_3/hooks/src/glue/items/casting_wand.rs

## Comments

### 2026-12-28T05:51:26Z · @domain-builder

[domain-builder] done: The casting wands hold vis, charge from the aura at each tier's interval and show it in the tooltip; the has/spend functions with worn discount, creative rule, message and sound are ready but have no caller yet. No scenario was played.
Files: mods/thaumrust_3/src/items/wand_vis.rs, mods/thaumrust_3/src/items/mod.rs, mods/thaumrust_3/hooks/src/glue/items/casting_wand.rs, planning/mods/thaumrust_3.engine/items.md
TEST: cargo test (domain crate) pass, 348 + 1, 10 of them new; clippy (domain crate, -D warnings) pass; make contract-check OWNER=domain-builder clean; hooks crate compiles and its 116 tests pass. Clippy with -D warnings on the hooks crate fails on dead code only, in many modules; in mine: cost, has_charge, spend, spend_quietly, take, until callers exist. The new tests cover the cap of 50 (a total of 60 makes 100 vis cost 50), rounding, tooltip text, intervals, and the creative rule. The glue itself has no unit test and nothing was played in the game.

API for callers (glue::items::casting_wand): spend(host, player, &ItemPlace, amount), spend_quietly (no sound or message), has_charge, cost, vis, set_vis. Pass the full price; the discount is taken off inside. set_vis suits the test command `thaumrust_3 vis`.

CHOICES: vis is a text entry `vis` in minecraft:custom_data (what bridge::set_custom_data writes); a number is read too. The wand also charges in the off hand, which the original did not have. The interval counts the carrier's own age in ticks, as the Java does. The hand does not re-raise when only the vis changes. The sound plays in the players category.

ENGINE: items.md now has tick_count, position, the re-equip hook, item id, is_creative and the vis functions; acting_player in inventory_tick is settled from the hook's documentation, not from play.

DEFERRED: the Java's 'maximum minus damage' start for a wand without vis: our wands have no damage, so a crafted Apprentice is empty only if its recipe result carries vis 0 (follow_up). Structures, crafting and the other wand actions are other tickets. CORE-NEEDS: none.

## Resolution

### 2026-12-28T05:51:26Z · @conductor

The casting wands hold vis, charge from the aura at each tier's interval and show it in the tooltip; the has/spend functions with worn discount, creative rule, message and sound are ready but have no
