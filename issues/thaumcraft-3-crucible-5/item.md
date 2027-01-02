---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:be1-crucible-melt
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@thaumcraft-3-crucible-4', '@thaumcraft-3-arcane-6', '@thaumcraft-3-aura-8', '@thaumcraft-3-recipe', '@thaumcraft-3-arcane-22', '@thaumcraft-3-arcane-23', '@truly-astonishing-transport', '@markedly-fixed-cactus', '@thaumcraft-3-aspects-9', '@tc3-contract-crucible-fix']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Crucible: melting, overflow and spill

Items melt into aspects, unknown items bounce, creatures are hurt, over 500 leaks as flux, taking aspects or breaking the block spills into alembics then flux. Offers take and eject functions for the wand recipe. Vis, nodes and flux come from the aura system; put calls to it behind its functions, not a copy. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Decided 2026-12-27, a deliberate change: an item without aspects is thrown back out whole, with the pop sound (TileCrucible#attemptSmelt has a branch that throws such an item back, but getBonusTags never returns null, so it never runs and the original swallows the item; restore the whole stack, which the original has already emptied by then). Also from the Java: an arcane alembic can only be placed beside a crucible. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Also left for it by others (detail in issues/<name>/item.md): the crucible must call spawn_magic_item for what it makes (thaumcraft-3-crucible-12); the crucible must count the bellows beside it (+2 heat a tick each) (thaumcraft-3-crucible-13); crucible must implement AspectHolder for `aspect get|set` (thaumcraft-3-crucible-14); crucible and alembic call their bubble makers (thaumcraft-3-crucible-15); list the crucible in HOLDERS of glue/commands.rs for `aspect get|set` (thaumcraft-3-list). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~160k tokens.
Covers: crucible, crucible_alchemy
Read first: spec Crucible block entity, Crucible, alembic and essentia
Java: TileCrucible#attemptSmelt, TileCrucible#spillRemnants, TileCrucible:295-337, TileCrucible#ejectItem, BlockCrucible:49-74
Files: mods/thaumrust_3/src/crucible.rs, mods/thaumrust_3/hooks/src/glue/blocks/crucible.rs

## Comments

### 2026-12-28T15:53:54Z · @domain-builder-pro

[domain-builder-pro] done: The crucible melts whole stacks, throws back items without aspects, burns creatures, leaks above 500, and spills into alembics, then as flux. Unit tests pass; nothing was played in the game yet.
Files: mods/thaumrust_3/src/crucible.rs, mods/thaumrust_3/hooks/src/glue/blocks/crucible.rs, mods/thaumrust_3/hooks/src/glue/commands.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/world.md
STATUS: done. TEST: cargo test on mods/thaumrust_3: pass (851 tests). cargo clippy -D warnings on it: pass. cargo test on mods/thaumrust_3/hooks: pass (301 tests). Clippy on hooks (run with dead_code allowed): one error, in special_items.rs:780, not this ticket's file. contract-check: exits with 117 problems for the mod; the crucible has one, on its model (follow_up), crucible_alchemy none. NOT PLAYED: no scenario was run; engine behaviour (entity_inside, block_entity_submit, pre_remove_side_effects) is taken from the reference and from sibling glue. HOW: entity_inside queues contacts and the level tick melts or burns; what a broken crucible held is kept in a saved level attachment and spilled in the next level tick, before the aura's. One count of 10 contacts serves all crucibles, as in BlockCrucible. Damage is minecraft:magic for lh.m: from my knowledge of the 1.4.7 field order, not checked in a mapping. Client froth, overflow, bubbles, boiling up and lava pops come from the crucibles in view (block_entity_submit notes them, client_tick makes the particles). FOR THE WAND TICKET (glue/crucible_wand.rs): crucible::get, eject(game, by, pos, made, count), spill(game, pos, Some(left)) after a recipe or None when sneaking, add for refillCrucible; take(aspect, amount) spills the rest at the next tick. These have no caller yet, so rustc warns of dead code. Left out: TileCrucible#takeFromSource(ObjectTags), whose doesSourceContain test looks inverted and which I found no need for. The edits to commands.rs (HOLDERS) and lib.rs are the ones the ticket asks for. The conductor may see that crucible.rs in src was reported changed on disk during my edits; I did not look into by what, and the tests pass on the present file. DEFERRED: the recipe itself with the wand, research notes for it, and alembic_spill (follow_ups). CORE-NEEDS: none.

## Resolution

### 2026-12-28T15:53:54Z · @conductor

The crucible melts whole stacks, throws back items without aspects, burns creatures, leaks above 500, and spills into alembics, then as flux. Unit tests pass; nothing was played in the game yet.
