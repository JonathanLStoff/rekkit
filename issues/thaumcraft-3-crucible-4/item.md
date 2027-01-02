---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-crucible-heat
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-crucible-3', '@thaumcraft-3-aspects', '@thaumcraft-3-particles-2', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Crucible: water, heat and boiling

The block entity: filling by bucket and by pipes from any side, heat from lava or fire below, bellows, cooling, the full flag, saving, and the synced state its renderer needs. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/blocks.md` and `render.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~130k tokens.
Covers: crucible
Read first: spec Crucible block entity
Java: TileCrucible:80-131, TileCrucible#getBellows, TileCrucible:397-418, BlockCrucible:174-196
Files: mods/thaumrust_3/src/crucible.rs, mods/thaumrust_3/hooks/src/glue/blocks/crucible.rs

## Comments

### 2026-12-28T06:11:02Z · @domain-builder

[domain-builder] done: The crucible fills by bucket and by pipes from any side, heats over lava or fire (faster with bellows), cools, saves and syncs. Unit tests, domain clippy and contract-check pass; no scenario was played.
Files: mods/thaumrust_3/src/crucible.rs, mods/thaumrust_3/hooks/src/glue/blocks/crucible.rs, planning/mods/thaumrust_3.engine/blocks.md
STATUS: done
TEST: cargo test domain crate: pass (357). cargo test hooks crate: pass (158). cargo clippy domain crate, -D warnings: clean. make contract-check OWNER=domain-builder: matches. cargo clippy hooks crate with -D warnings fails on functions nothing calls yet, almost all in other tickets' files; two are mine, crucible::get and crucible::set_aspect, which wait for the command holder (first follow_up). NOT PLAYED: no scenario was run in the game, so the engine side (tank, bucket, sync) is compiled and unit-tested only.

FOR THE NEXT TICKETS: glue::blocks::crucible::edit(game, pos, f) changes a crucible from outside its own tick, saves and syncs. Inside the tick, change the `crucible` value in block_entity_tick instead. save() fills the tank with 1000 mB of water while the crucible is full; the spill must therefore also empty the `fluids` tank (machine::set_tanks) when it makes the crucible dry, or the next tick fills it again. The clients get the whole nbt (state: heat, full, water_mb, aspects); a sync is pushed when the water changes and when boiling begins or stops, not on each step of heat.

CHOICES: heat follows the Java where the spec says 'up to 200': the last step may pass 200 (201 with one bellows, 207 with four). Bellows are counted on each heating tick instead of being cached on neighbour changes; any bellows on a side counts whichever way it looks, as in TileCrucible#getBellows, so the `facing` hint in thaumcraft-3-crucible-13 does not apply. Soul fire counts as fire. Nitor does not heat (its material is not fire). A bucket in the off hand works too, and a creative player's bucket is emptied as in the Java. The fill sound is played by the server, so players nearby hear it; the original plays it on the client only.

DEFERRED: melting, damage, leak and spill (thaumcraft-3-crucible-5); surface, froth and bubbles (thaumcraft-3-crucible-6). Of the 'other water containers' only the bucket: the others in Utils#getWaterContainer are the wax capsule, refractory capsule and can, looked up through ItemInterface.

CORE-NEEDS: none

## Resolution

### 2026-12-28T06:11:02Z · @conductor

The crucible fills by bucket and by pipes from any side, heats over lava or fire (faster with bellows), cools, saves and syncs. Unit tests, domain clippy and contract-check pass; no scenario was playe
