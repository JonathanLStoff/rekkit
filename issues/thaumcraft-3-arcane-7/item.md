---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:be1-bore-state
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-arcane-5', '@thaumcraft-3-aura-8', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Arcane bore: slots, power, turning, base

Both block entities: the two tool slots with their filter, tool stats read from the enchantments, redstone on the bore or its base, six and four way turning with a wand, saving, hopper access that keeps each slot to its tool. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/blocks.md` and `items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): arcane_bore native code must set the wand and hung block states (thaumcraft-3-arcane-26). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~140k tokens.
Covers: arcane_bore, arcane_bore_base
Read first: spec Arcane Bore block entity, Arcane Bore Base block entity
Java: TileArcaneBore:154-191, TileArcaneBore#gettingPower, TileArcaneBore#setOrientation, BlockWoodenDevice:213-247, BlockWoodenDevice:302-363
Files: mods/thaumrust_3/src/arcane_bore.rs, mods/thaumrust_3/src/arcane_bore_base.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_bore.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_bore_base.rs

## Comments

### 2026-12-28T15:41:09Z · @domain-builder

[domain-builder] done: Arcane bore and its base: tool slots with filters for clicks and hoppers, tool stats, power from bore or base, placing on or under a base, wand turning, wand and hung states. Compiled and unit tested; no scenario played yet.
Files: mods/thaumrust_3/src/arcane_bore.rs, mods/thaumrust_3/src/arcane_bore_base.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_bore.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_bore_base.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/blocks.md
TEST: cargo test (mods/thaumrust_3) pass, 816 + 1 tests; cargo clippy --all-targets -D warnings pass; hooks crate cargo check pass, no warning in the bore files; make contract-check OWNER=domain-builder clean. Nothing was run in the game.
DEFERRED: digging, output through the base, tool damage and repair (thaumcraft-3-arcane-8); the panel, nearly-broken mark and property text (thaumcraft-3-arcane-9).
CORE-NEEDS: none.
WHAT IS SAVED: facing and hung are block state, the tools are the container's stacks; nothing else.
FOR THE DIGGING TICKET: BoreEntity::block_entity_tick works out `running` (power + two good tools), keeps it in entity.data[0] (unsaved) and sends it to clients as `running` in the update tag, for the head's rendering. Stats::of(wand enchantments, pickaxe enchantments) gives area, speed, fortune; base_pos(pos, hung) gives the base. A wand turn only changes the state's facing: the digger must see that change and reset its search with the 100 tick pause (setOrientation:531-540). In the original a wand click on the side it already faces resets it too; that case is not signalled.
FOR THE SCREEN TICKET: BoreEntity::screen already gives size, slot places and inventory at (8, 59) with own_background, so until that ticket draws, the window has no panel. It can attach its own block entity part with r.block_entity_type_key (render.md) for screen_draw_v2.
CHOICES: the turning sound is played from the server, so players nearby hear it; the original plays it only for the user, but blocks/items reference says a single player's client hook is not run. Any item of #minecraft:pickaxes counts as a pickaxe. A bore put by command under a base without `hung` gets hung=true. thaumcraft-3-arcane-26 (wand and hung states) is covered here.
ENGINE: can_place_item is not asked for menu clicks, menu_slot_rules is; added to blocks.md.

## Resolution

### 2026-12-28T15:41:09Z · @conductor

Arcane bore and its base: tool slots with filters for clicks and hoppers, tool stats, power from bore or base, placing on or under a base, wand turning, wand and hung states. Compiled and unit tested;
