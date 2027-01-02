---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o1-node-sparks
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-9', '@thaumcraft-3-hud', '@thaumcraft-3-hud-2', '@thaumcraft-3-known', '@thaumcraft-3-thaumium-6', '@thaumcraft-3-wand-2', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Fluxed nodes spark

With goggles worn, throw the type 5 bolt from fluxed nodes, using the bolt drawing of it-wand-render. Done: seen in game (level 5). Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `render.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~50k tokens.
Covers: hud
Read first: spec Goggles HUD
Java: GUITicker:87-131
Files: mods/thaumrust_3/hooks/src/glue/client/node_sparks.rs

## Comments

### 2026-12-28T17:17:44Z · @hook-engineer

[hook-engineer] done: Fluxed aura nodes throw the original's type 5 bolts (black core, violet glow) while the Goggles of Revealing are worn. Compiled, unit tested and wired; not yet seen in the game.
Files: mods/thaumrust_3/hooks/src/glue/client/node_sparks.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/render.md
STATUS: done
HOOKS: client_tick_post -> node_sparks::client_tick -> with goggles on, each of the first 10 fluxed nodes of the dimension throws a bolt with chance flux/1000 a tick, up to 5 blocks along each axis from its drawn place; ages the bolts. register_render_pipelines, client_setup, client_resources_reloaded -> two translucent pipelines (bolt_glow, bolt_core). submit_custom_geometry -> draws the bolts after the nodes.
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test node_sparks 6 passed; clippy reports nothing in node_sparks.rs (8 warnings in the hooks crate, all in other files).
NOT DONE: the ticket's 'seen in game (level 5)' is open. The two hud contract scenarios (a node with 1000 flux throws bolts to its sides...; fluxed node throws bolts [b]) were not played; they are for step 8.
DETAILS: the shape comes from tc::render::lightning::Bolt (speed 5, multiplier 2). Bolt always ends 2 to 4 ticks of age after arriving, the original's here at 5 to 14, so the age and fading are counted in node_sparks.rs. Glow is additive only and type 5 is translucent, hence its own pipelines.
DIFFERENCES: which 10 nodes spark is by key order (the original: hash map order). At most 1024 quads a pass, because the engine allows 4096 a view for all mods: with many bolts the faintest branches go first, and beyond about 7 bolts at once the newest may not be drawn. Nothing moves while the game is paused. The hud contract has no notes that ask for further unit tests.

### 2026-12-28T17:19:49Z · @hook-engineer

[hook-engineer] done: Addition to the report collected at 12:17 (fluxed node bolts: unchanged, done, not yet seen in the game): the stop gate found a failing test that belongs to another ticket.
Files: mods/thaumrust_3/hooks/src/glue/client/node_sparks.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/render.md
STATUS: done
HOOKS, GAPS: as in the first report.
CHECK: make check-mods and make agent-gate passed before the first report. The stop gate's cargo test of mods/thaumrust_3 then failed 1 of 1004, twice in a row: arcane_pressure_plate::tests::the_sprite_follows_the_setting. Not caused by this ticket's files; left alone, see the follow_up.

### 2026-12-28T17:19:50Z · @conductor

Report filed, status not changed to done: issuectl close thaumcraft-3-fluxed: Error: validation: issue thaumcraft-3-fluxed already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-28T17:17:44Z · @conductor

Fluxed aura nodes throw the original's type 5 bolts (black core, violet glow) while the Goggles of Revealing are worn. Compiled, unit tested and wired; not yet seen in the game.
