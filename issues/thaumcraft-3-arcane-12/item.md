---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:be1-worktable
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@thaumcraft-3-hungry', '@thaumcraft-3-textures-3', '@thaumcraft-3-recipe', '@thaumcraft-3-casting-4', '@thaumcraft-3-arcane-22', '@thaumcraft-3-arcane-23', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Arcane worktable: crafting and screen

Grid, wand and output kept in the block, vanilla then arcane results, vis with the player's discount taken from the wand, the screen with charge, cost, dim result and warnings, saving. Needs the arcane recipe type and wand charge. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/screens.md` and `items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Recipes come from the loaded book: `recipe_types::server_book` (server) and `client_book` (client), never a table of your own. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing. SPLIT: this ticket is ONLY THE CRAFTING: src/arcane_worktable.rs, glue/blocks/arcane_worktable.rs, the menu file, the lines in lib.rs, so that the menu opens with its slots, crafts, pays and gives back what is left. The drawing of the screen (both arcane_worktable_screen files) is the ticket tc3-worktable-screen. The design with every call is finished in target/fleet/progress/thaumcraft-3-arcane-12.md: write the files from its last block first, then compile.

Size: ~170k tokens.
Covers: arcane_worktable, arcane_crafting
Read first: spec Arcane Worktable block entity, Arcane crafting
Java: ContainerArcaneWorkbench:12-117, GuiArcaneWorkbench:27-92
Files: mods/thaumrust_3/src/arcane_worktable.rs, mods/thaumrust_3/src/arcane_worktable_screen.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_worktable.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_worktable_screen.rs

## Comments

### 2026-12-28T06:57:21Z · @domain-builder-pro

[domain-builder-pro] partial: No code written: the 200k context limit was reached while reading. The four source files are still empty stubs. The design, the engine calls to use and one contract conflict are written down for the next agent.
STATUS: partial
FILES: none changed (only target/fleet/progress/thaumcraft-3-arcane-12.md)
TEST: not run, there is nothing to test yet
DEFERRED: the whole ticket. The progress file lists the five steps left, in order, and the engine calls for each. Those notes come from reading, not from compiled code.
CORE-NEEDS: none found

Decision needed before the scenarios can pass: slot numbers. In the engine menu slot 300+k is slot k of the block entity (storage.rs container_slot_mut), and I found no way to remap it. The contract uses menu order for the screen (300 output, 301 wand, 302-310 grid) and the Java tile's order in its commands (container.0-8 grid, 9 output, 10 wand). Both cannot hold. My plan is menu order, as gui.slots, click_slot and expect_slot all use it.

Worth adding to planning/mods/thaumrust_3.engine/screens.md (read in the engine's source, not compiled; I had not added it when the limit came): (1) menu slot 300+k is always the block entity's items[k]. (2) MenuPart::menu_slot_pickup(&self, host: &dyn Host, event) sets may_pickup = false to refuse a take; asked on both sides, the server's answer stands. (3) Hooks::menu_slot_take is told after the block's and the player's inventories are written back, so it may refill the result; it is not told for a menu_quick_move that the mod handled. (4) menu_quick_move is asked once per click, so repeated crafting needs its own loop.

### 2026-12-28T07:02:09Z · @domain-builder-pro

[domain-builder-pro] partial: No code written. Design finished down to calls and slot orders and saved in the progress file; stopped at the 200k context limit while reading engine calls.
STATUS: partial
FILES: none (only target/fleet/progress/thaumcraft-3-arcane-12.md)
TEST: none run; nothing to compile
DEFERRED: the whole ticket. Left, in order: src/arcane_worktable.rs, src/arcane_worktable_screen.rs, content/data/thaumrust_3/horizon/menu/arcane_worktable.json (slots 11, results [0]), glue/blocks/arcane_worktable.rs, glue/blocks/arcane_worktable_screen.rs, the lines in hooks/src/lib.rs (mod_container_viewers, menu_slot_take, menu_closed), cargo test, clippy, make contract-check.
This is the second agent to end at the context limit without code: the engine reading alone fills it. The next one should write from the last block of the progress file and read only what the compiler names. Splitting off the screen (arcane_worktable_screen, both files) would help.
Not verified: every call in the design; the current type of MenuQuickMoveEvent.stack (seen in rustpower_2's SDK copy and screens.md); the way round for shift-click; the font shadow rule (from memory).
planning/mods/thaumrust_3.engine/screens.md was not updated with the shift-click trap; the next agent should add it once it is confirmed.
The two contracts have no `notes` entries, by a search for that key.
CORE-NEEDS: none

### 2026-12-28T07:02:09Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-28T07:09:22Z · @domain-builder-pro

[domain-builder-pro] done: Arcane worktable crafting is written and wired: menu with its 11 slots, vanilla then arcane results, vis taken from the wand, shift-click, wand charging, drops, and a wand on a table making the worktable. Unit tests and clippy pass; no scenario was played in the game, and most of the worktable's scenarios cannot pass until their container.N numbers are corrected (first follow_up).
Files: mods/thaumrust_3/src/arcane_worktable.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_worktable.rs, mods/thaumrust_3/content/data/thaumrust_3/horizon/menu/arcane_worktable.json, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/screens.md
STATUS: done (the crafting half; the drawing is tc3-worktable-screen).
TEST: cargo test mods/thaumrust_3: 468 + 1 pass (9 new). cargo clippy --all-targets -D warnings: pass. cargo test hooks: 188 pass (2 new). Hooks clippy: no warning in arcane_worktable.rs or lib.rs. make contract-check: 165 problems in the mod, none for arcane_worktable or arcane_crafting.
NOT TESTED: nothing was run in the game. The unit tests cover the rules (slots, choice of result, payment, routes, charge interval, viewers); the engine half (pickup refusal, take, shift-click by the tick, drops, saving, wand on a table) is only compiled and read against the engine source.
HOW IT WORKS: slot order is the menu's: 0 output, 1 wand, 2-10 grid. The result is worked out in block_entity_tick for the last player who opened it. menu_slot_pickup refuses a result the slots no longer make, or one that is not this player's. menu_slot_take uses up the grid and pays. A shift-click is only noted in menu_quick_move and done in the next tick, because the engine writes the clicked stack back over its slot and a stack cannot be empty (native_quick_move.rs settle).
DELIBERATE DIFFERENCES: shift-click on the output crafts only while the whole result fits, so nothing is lost; the uncrafted result never drops (spec correction).
lib.rs: lines in server_stopped, mod_container_viewers and menu_closed, and a new menu_slot_take.
FOR tc3-worktable-screen: BlockEntityPart for Worktable already has screen() with the layout and a screen_draw_v2 that draws only the panel picture; add the texts and the dim result. arcane_worktable_screen.rs (both) are untouched stubs.
Engine notes added to screens.md: the menu_quick_move trap, menu_slot_pickup, menu_slot_take, menu_still_valid, slot numbering, the owner's profile.
The contracts of both entries have no `notes` field, so no unit tests were asked for there.
DEFERRED: drawing (other ticket).
CORE-NEEDS: none.

## Resolution

### 2026-12-28T07:09:22Z · @conductor

Arcane worktable crafting is written and wired: menu with its 11 slots, vanilla then arcane results, vis taken from the wand, shift-click, wand charging, drops, and a wand on a table making the workta
