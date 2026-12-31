---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:bl-flux-goo
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@markedly-fixed-cactus', '@thaumcraft-3-falling', '@thaumcraft-3-flowers', '@thaumcraft-3-flowers-2', '@thaumcraft-3-flowers-3', '@truly-astonishing-transport']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Flux goo: layers, slowing, falling

Slows what is in it by its layers, ticks 5 ticks after a change, drops a layer through drop_goo of ent-falling-goo, or moves whole where chunks are not loaded. It never spreads sideways, as in the original. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): the flux goo block must call drop_goo on its tick (thaumcraft-3-flux-10); the flux goo block must call drop_goo on its tick (thaumcraft-3-flux-8). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~140k tokens.
Covers: flux_goo
Read first: spec Flux Goo, Falling flux goo
Java: BlockFluxGoo:41-53, BlockFluxGoo:97-182
Files: mods/thaumrust_3/src/flux_goo.rs, mods/thaumrust_3/hooks/src/glue/blocks/flux_goo.rs

## Comments

### 2026-12-28T15:07:04Z · @domain-builder-pro

[domain-builder-pro] done: Flux goo slows what is in it by its layers, softens falls, and drops a layer through drop_goo 5 ticks after a change (whole where chunks are not loaded). Compiled and unit tested; none of its 11 contract scenarios has been played yet.
Files: mods/thaumrust_3/src/flux_goo.rs, mods/thaumrust_3/hooks/src/glue/blocks/flux_goo.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/blocks.md
STATUS: done. TEST: cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml: pass (10 new tests in flux_goo). cargo clippy -q --manifest-path mods/thaumrust_3/Cargo.toml --all-targets -- -D warnings: pass. make contract-check MOD=thaumrust_3 OWNER=domain-builder-pro: matches. Hooks crate: compiles, 11 goo tests pass; clippy -D warnings finds nothing in flux_goo.rs or lib.rs but still fails on other tickets' files (follow_up). NOT TESTED: nothing was run in the game; the glue file has no unit tests of its own. The contract has no `notes` that ask for more tests.

HOW: entity_inside sets the velocity with EntityWrite::SetMovement; on_place, neighbor_changed_and random ticks lead to a queue that level_tick_post works off, as tick_block can make no entity. lib.rs lines: flux_goo::tick, ::stopped, and a new living_fall method calling flux_goo::fall. This answers thaumcraft-3-flux-8 and -10 (the block now calls drop_goo).

CHOICES TO KNOW: (1) The engine tells of the contact after gravity and drag, 1.4.7 slowed before them. For a living entity whose downward speed is at least one tick's gravity, gravity is taken out, the slowing applied and gravity put back, so it sinks at the original's 0.111 a tick in full goo and not a third of it. The part cannot see whether an entity flies, so one flying down faster than 0.078 a tick gets the same treatment. (2) The engine can only clear a fall distance, not scale it, so what goo takes is kept beside it per entity and taken off in living_fall; it is forgotten when the entity is on the ground, in water or gone, and it is not saved. (3) A player's movement is written on the client only. (4) The sideways spread is left out: the original's own check refuses every cell.

DEFERRED: none. The surface look belongs to the render file.
CORE-NEEDS: none.

ENGINE LOOK-UPS (added to blocks.md): swept_entity, EntityWrite, living_fall, u32 against i32 entity ids. The engine tells a part once a tick for a player on the server, after the landing (motion.rs, BlockPass).

## Resolution

### 2026-12-28T15:07:04Z · @conductor

Flux goo slows what is in it by its layers, softens falls, and drops a layer through drop_goo 5 ticks after a change (whole where chunks are not loaded). Compiled and unit tested; none of its 11 contr
