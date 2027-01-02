---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-wand-render
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-attack', '@thaumcraft-3-attack-2', '@thaumcraft-3-wand-4', '@thaumcraft-3-wands', '@thaumcraft-3-world', '@thaumcraft-3-world-2', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Wand streams: fire, bolts and the digging beam

Client side, for every player seen using one: scorch particles, a branching bolt drawn as lines or quads (WorldDrawContext; its beam call is only vertical), and the green digging beam with crack stages on the block. Done: a drawn-mode screenshot of each shows it from the hand to the target, and the wands' scenarios still pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/render.md` and `items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~170k tokens.
Covers: wand_of_fire, wand_of_lightning, wand_of_excavation
Read first: spec Engine support, Wand of Fire, Wand of Lightning, Wand of Excavation
Java: UtilsFX#shootFire, ItemWandLightning:29-49, ItemWandLightning:83-125, ItemWandExcavation:110-112
Files: mods/thaumrust_3/hooks/src/glue/items/wand_draw.rs

## Comments

### 2026-12-28T17:09:51Z · @hook-engineer

[hook-engineer] partial: wand_draw.rs is written in full (scorch, bolts, beam, cracks, unit tests) but does not compile yet: one known error on line 48, which breaks the hooks crate build for everyone until fixed. It is not wired into lib.rs, and no test, clippy, check or screenshot was run. Stopped by the token budget.
Files: mods/thaumrust_3/hooks/src/glue/items/wand_draw.rs
STATUS: partial

FIRST, URGENT: wand_draw.rs line 48, `scene().hear(*word);` must be `scene().hear(word);` (E0614, the only error `cargo check --tests` gave; fixing it may show later ones, such as borrow errors).

LEFT, in order:
1. Fix line 48 and compile.
2. Add to hooks/src/lib.rs: client_tick_post `glue::items::wand_draw::client_tick(host);`; client_setup and client_resources_reloaded `glue::items::wand_draw::resources_loaded(host);`; register_render_pipelines `glue::items::wand_draw::pipelines(event);`; submit_custom_geometry `glue::items::wand_draw::draw(host, event);`; server_stopped `glue::items::wand_draw::stopped();`. `register` is already called from items/mod.rs.
3. Run the unit tests, clippy, `make check-mods MOD=thaumrust_3`, `make agent-gate MOD=thaumrust_3`.
4. The unit tests the wand_of_excavation contract notes ask for: the rumble and its interval, the count kept per player, the wear of a pull that ran its 50 ticks. I did not check whether src/items/excavation.rs and charged_wand.rs already have them.
5. Add to planning/mods/thaumrust_3.engine (none added yet): `level.set_break_progress(S, breaker: i32, pos, stage) -> bool` (0..9 shows, others remove); `level.set_client_break_progress(C, ..)` is this client's view only; `level.ray_trace_entities(S, from, to, margin, exclude) -> Option<Vec<EntityRayHit>>` is server only, nearest first, and skips a box the ray starts in; `level.clip` works on both sides; `PipelineTexture::Sprite` is the only variant, block and item atlas only.
6. Drawn-mode screenshots of each wand.

HOOKS (as written, none run):
- ItemPart Held, a second part on each of the three wands: on_use_tick and on_stop_using (server) send a `thaumrust_3:wand_stream` payload each held tick to players within 64 blocks (user, wand, lightning target); on a client `used_item_hand` answers for the local player only. For excavation it also keeps the crack sum and calls set_break_progress. That two parts on one item both run is assumed from the engine's list of attached parts, not tested.
- client_tick: each stream makes 3 scorches a tick, a bolt every second tick with 5 sparkles at its end, or the beam, from the client's own view of the player.
- draw: pipelines through Glow (bolt_glow, bolt_core, beam2, wisp_core) and two for the scorches.

DIFFERENCES FROM THE ORIGINAL, known:
- Scorches show additive orange embers (wisp_core) instead of the flame and lava sprites until the atlas follow_up is done.
- Bolts live as long as tc::render::lightning::Bolt lets them (2 to 4 ticks after arrival; the original's 3 to 8). Its width is a constant, so wand_draw widens the strips to 0.125 itself.
- Cracks are taken off on letting go; the original leaves them to fade.
- The bolt's target is picked again here, by ray_trace_entities and only among living things, because `pointed` in attack_wands.rs is private; at the edges it can differ from what is hurt. The crack sum also repeats what world_wands.rs keeps private.

GAPS: none in horizon that block this.

CHECK: make check-mods MOD=thaumrust_3 not run; make agent-gate not run.

### 2026-12-28T17:13:48Z · @hook-engineer

[hook-engineer] done: The three wands' looks are written and wired: scorches, branching bolt, green digging beam with crack stages, told to every player near. Compiled and unit tested only: nothing was played and there are no screenshots. The digging beam should stay invisible until beam2.png is in, and the fire shows orange embers until the flame sprites are in the block atlas (both already ticketed).
Files: mods/thaumrust_3/hooks/src/glue/items/wand_draw.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/items.md
STATUS: done by the ticket's rule (own files complete, own tests, clippy and checks pass); its 'drawn-mode screenshot of each' is NOT met and is a follow_up.
HOOKS: item part on_use_tick / on_stop_using (server) -> wand_draw::Held -> sends thaumrust_3:wand_stream to players near and sets the crack stages; client_tick_post -> wand_draw::client_tick -> moves scorches, bolts, beams; register_render_pipelines, client_setup, client_resources_reloaded, submit_custom_geometry -> pipelines, resources_loaded, draw; server_stopped -> stopped.
GAPS: no horizon follow_ups.
WAITING ON CONTENT, already ticketed, not filed again: textures/block/beam2.png (thaumcraft-3-beam2, tc3-art-2), which the digging beam samples too, not only the bore; assets/minecraft/atlases/blocks.json with the flame and lava sprites (thaumcraft-3-add-16). Both are absent today.
TESTS: 10 unit tests in wand_draw pass (message round trip, two players apart, a forgotten stream, cracks, scorch flight and wall, bolt width, beam). The contract's unit tests for the excavation wand (rumble interval, count per player, wear of a full pull charged at the next) already exist in src/items/excavation.rs; I did not rerun that crate's tests by hand. The brief shows no notes for the fire and lightning wands.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; clippy has nothing on wand_draw.rs. cargo test of the whole hooks crate FAILS on files of other tickets: hilltop in both runs, golems/gather in the first of two only.
UNCONFIRMED: that a player does not get cracks sent under their own entity id (the code uses another id to be safe).

## Resolution

### 2026-12-28T17:13:48Z · @conductor

The three wands' looks are written and wired: scorches, branching bolt, green digging beam with crack stages, told to every player near. Compiled and unit tested only: nothing was played and there are
