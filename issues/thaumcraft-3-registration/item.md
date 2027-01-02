---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:lk-register
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-entity', '@thaumcraft-3-mob', '@thaumcraft-3-item-91', '@thaumcraft-3-item-92', '@markedly-fixed-cactus', '@truly-astonishing-transport', '@thaumcraft-3-aspect', '@thaumcraft-3-aura-5', '@thaumcraft-3-research-20', '@thaumcraft-3-world-4', '@thaumcraft-3-world-5', '@thaumcraft-3-site', '@thaumcraft-3-config', '@tc3-gate-engine']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Registration: the mod calls every glue module

`Thaumcraft3Hooks` in hooks/src/lib.rs registers nothing, so nothing the glue modules offer reaches the game, and some 130 tickets will connect their code there, three at a time. Give the file its structure: (1) `register` calls the `register` function of every module declared in glue/mod.rs, with the registrar and context they need (blocks, items, entities and their submodules through their parents); (2) for the hooks of the whole mod (entity_tick_pre, projectile_impact, dispense_item, level_tick_post, chunk load and save, login, death, mob spawn, render_hand, HUD, commands, messages, entity renderers, block_entity_submit and the like) a method that calls one line per glue module, in an order that never matters, a hook that can cancel stopping at the first that does; write the methods for the code that exists now (projectiles.rs: its report is target/fleet/inbox/done/thaumcraft-3-alumentum-2-*.json, `notes`), and at the top of the file a comment of at most 25 lines with one example that says how a ticket adds a hook or a line, including the flags such as hears_projectile_impacts or entity_tick_listened; (3) read the config at start: `glue::config::current(host.config_files())` from the earliest server and client hook that has a Host. Add a unit test that fails when a glue module with a `register` function is not called. Done: the hooks crate builds without a 'never used' warning for a register function or for what projectiles.rs offers, its tests, clippy and check-mods pass. Engine reference: `planning/mods/thaumrust_3.engine/world.md` and `entities.md`. When to report done: your own files are complete and their checks pass; scenarios are played in step 8. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~60k tokens.
Read first: spec Engine support
Files: mods/thaumrust_3/hooks/src/lib.rs

## Comments

### 2026-12-28T04:54:37Z · @hook-engineer

[hook-engineer] done: lib.rs calls every glue module's register, wires the projectile hooks, reads the config at start and has a test for uncalled register functions. Tests, check-mods and agent-gate pass. Clippy on the crate still fails on one error in projectiles.rs, and two of its functions stay unused until their item tickets call them; both are follow_ups.
Files: mods/thaumrust_3/hooks/src/lib.rs
STATUS: done for lib.rs; two of the ticket's Done points are not met because of files I do not own (see CHECK).
HOOKS: register -> blocks, items, entities, worldgen (the only modules of glue/mod.rs with a register). register_configs -> glue::config::current. entity_tick_listened + entity_tick_pre -> projectiles::tick. hears_projectile_impacts + projectile_impact -> projectiles::impact. ItemPart::dispense_item on thaumrust_3:alumentum (part Dispenses in lib.rs) -> projectiles::dispense_alumentum. register_entity_renderers -> projectiles::renderers. register_entity_render_state_modifiers -> projectiles::render_states.
DIFFERENT FROM THE TICKET: (1) dispense_item is not a method of Hooks, only of an item part, so it is a small part in lib.rs. (2) The config is read in register_configs, not client_setup: client_setup runs in the Setup phase, where the engine refuses config_files (horizon-mod-vocab/src/world/phase.rs access_allowed); register_configs runs in Config on both sides, before it. Read from the engine source, not seen in game. (3) No methods for hooks that nothing uses yet (login, chunks, HUD, commands..); the comment at the top shows how to add one.
TEST: tests::every_register_function_is_called walks src/glue and checks each parent's code; confirmed that it fails when the items line is removed.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test 17 passed; rustfmt clean for lib.rs. cargo clippy --all-targets FAILS: error approx_constant at projectiles.rs:769, and a warning at :322. No finding in lib.rs. No 'never used' warning for any register function; still unused: throw_alumentum and shoot_frost_shard with their helpers HAND_SPEED, throw_pitch, shard_speed. I did not call them from lib.rs because their callers are the item tickets' files. No scenario played.

## Resolution

### 2026-12-28T04:54:37Z · @conductor

lib.rs calls every glue module's register, wires the projectile hooks, reads the config at start and has a test for uncalled register functions. Tests, check-mods and agent-gate pass. Clippy on the cr
