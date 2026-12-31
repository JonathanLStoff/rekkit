---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-alembic
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-crucible-3', '@thaumcraft-3-aura-8', '@thaumcraft-3-aspects', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Arcane alembic: holds an aspect

One aspect up to 16 with the add, take and query functions other parts call (phials, golems, the crucible), flux when broken, saving and sync. Vis, nodes and flux come from the aura system; put calls to it behind its functions, not a copy. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Decided 2026-12-27, a deliberate change: an item without aspects is thrown back out whole, with the pop sound (TileCrucible#attemptSmelt has a branch that throws such an item back, but getBonusTags never returns null, so it never runs and the original swallows the item; restore the whole stack, which the original has already emptied by then). Also from the Java: an arcane alembic can only be placed beside a crucible. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~90k tokens.
Covers: arcane_alembic
Read first: spec Arcane Alembic block entity, Aspects
Java: TileAlembic#addToSource, TileAlembic#takeFromSource, TileAlembic:59-82, BlockCrucible:161-172
Files: mods/thaumrust_3/src/alembic.rs, mods/thaumrust_3/hooks/src/glue/blocks/alembic.rs

## Comments

### 2026-12-28T05:11:53Z · @domain-builder

[domain-builder] done: Arcane alembic: holds one aspect up to 16, add/take/get/set for other parts, saved and synced, flux when broken, placed only beside a crucible and turned to it. Unit tests, clippy (domain crate) and contract-check pass; no scenario was played.
Files: mods/thaumrust_3/src/alembic.rs, mods/thaumrust_3/hooks/src/glue/blocks/alembic.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/world.md
STATUS: done
TEST: cargo test (domain and hooks crates) pass; cargo clippy --all-targets -D warnings on the domain crate pass; make contract-check OWNER=domain-builder clean. Not played in the game: placing, the flux on breaking and the chunk reload are proven only by unit tests of the rules and of the saved spill queue.
FOR CALLERS (glue::blocks::alembic): add(game, pos, aspect, amount) -> rest (all of it where no alembic stands); take(game, pos, aspect, amount) -> bool, all or nothing; get(game, pos) -> Option<Alembic> (amount, has, contents, aspects); set(game, pos, aspect, amount) -> bool for the `aspect set` command. Until crucible-5, the phial, the golems, casting-6 and lk-test-commands call them, the hooks crate warns that get, add, take, set and edit are unused; not silenced.
FLUX: pre_remove_side_effects may not change the world and gives no dimension, so the contents go into a saved level attachment (alembic_spills) and alembic::tick spills them in the level tick before the aura's (one line in lib.rs).
PLACING: as BlockCrucibleItem:25-91. On a crucible's side, or in place of a replaceable block beside a crucible; with several crucibles beside it the first of north, south, west, east. The spec's 'only beside a crucible' leaves out the replaceable block.
DIFFERS: TileAlembic#getSourceTags lists the last aspect with 0 when empty; aspects() is empty then.
NOT HERE: the ticket's decision on items without aspects belongs to the crucible's melting (thaumcraft-3-crucible-5).
DEFERRED: none of this ticket's own. The scenarios need the crucible's spill, the phial and the `aspect` command from their own tickets.
CORE-NEEDS: none

## Resolution

### 2026-12-28T05:11:53Z · @conductor

Arcane alembic: holds one aspect up to 16, add/take/get/set for other parts, saved and synced, flux when broken, placed only beside a crucible and turned to it. Unit tests, clippy (domain crate) and c
