---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:ent-wisp
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aspects', '@thaumcraft-3-entity-4', '@thaumcraft-3-messages-3', '@thaumcraft-3-mob', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Wisp: flight, zap, aspect drop, look

Remove the template's goals and move it by waypoints; the zap with its odds and a bolt drawn as lines; the aspect saved and synced, setting colour, aggression, fire immunity and drop; renderer and particles. Offer spawn_wisp(aspect, position). Done: the wisp's scenarios pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/entities.md` and `render.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): phials and wisp essence must store their aspect as custom_data {aspect: "<key>"} (thaumcraft-3-phials-5); renderers and skins for the four mobs (thaumcraft-3-renderers); wisp behaviour on the phantom template (thaumcraft-3-wisp-2). Also left for it by others (detail in issues/<name>/item.md): call the effect senders from the wand, trade wand, Axe of the Stream and wisp (thaumcraft-3-call-17); draw the wisp's bolt from net_effects::take_zaps (thaumcraft-3-draw-5); a killed wisp calls particle_block::burst (thaumcraft-3-killed). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~180k tokens.
Covers: wisp
Read first: spec Engine support, Wisp entity
Java: EntityWisp#bn, EntityWisp#isCourseTraversable, EntityWisp#a, RenderWisp#renderEntityAt
Files: mods/thaumrust_3/hooks/src/glue/entities/mobs/wisp.rs

## Comments

### 2026-12-28T15:32:58Z · @hook-engineer

[hook-engineer] partial: The wisp's server code, look and bolt are written and type-check, but lib.rs is not wired and no check was run: the context budget ended first.
Files: mods/thaumrust_3/hooks/src/glue/entities/mobs/wisp.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/wisp_look.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/mod.rs, mods/thaumrust_3/hooks/src/glue/client/glow.rs, mods/thaumrust_3/hooks/src/glue/client/lightning.rs, mods/thaumrust_3/hooks/src/glue/client/mod.rs, mods/thaumrust_3/src/render/lightning.rs, mods/thaumrust_3/src/render/mod.rs, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/wisp.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/wisp_core.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/bolt_glow.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/bolt_core.png
STATUS: partial.

LEFT, in order:
1. Wire hooks/src/lib.rs, which is untouched. The exact lines are in target/fleet/progress/thaumcraft-3-wisp.md. This comes first: wisp::register is already reached, so think() runs, but joined() does not, and think() then writes Type 57 over a summoned wisp's own Type.
2. Run the hooks crate's unit tests. The crate type-checked, but the output was cut off before the test lines, so whether the tests in wisp.rs, wisp_look.rs and glow.rs pass is not known.
3. Add asset-map.json entries for the four new textures: wisp.png from thaumcraft/resources/wisp.png, bolt_glow.png from p_large.png, bolt_core.png from p_small.png, wisp_core.png a crop (x 0-256, y 96-160) of particles.png.
4. Run fmt, clippy, make check-mods and make agent-gate.
5. Add the engine facts below to planning/mods/thaumrust_3.engine/entities.md.

TESTED: only the 5 unit tests of src/render/lightning.rs, which pass. Nothing was played.

HOOKS (written, none reached from lib.rs yet except general_entity_tick): entity_join_level -> wisp::joined removes the template's goals and reads Type; general_entity_tick -> think flies, picks a target and zaps; living_incoming_damage -> notes the attacker; entity_invulnerability_check -> fire immunity of a fire wisp; living_drops -> essence with custom_data {aspect}; entity_leave_level -> forgets it; client side: glow, trail, bursts, bolt, and hiding the phantom's wing dust and flap sound. spawn_wisp(host, level, aspect, at) is offered in wisp.rs.

ENGINE FACTS (from the source, not from play): the phantom template's move_control (mobs/phantom.rs:341) steers and turns it every tick even without goals, so its AI is paused with set_ai_paused; travel without gravity should go on. Its client makes mycelium particles (mobs/ambient.rs:96) and entity.phantom.flap. It burns by day only if its own type id is in #minecraft:burn_in_daylight, and ours is not.

DIFFERENCES from the Java: the waypoint's block is found with floor, not a cast to int; a new waypoint is used in the same tick; bolts are limited to 1024 quads a pass; the joint between two bolt segments is limited in length.

GAPS: none in Horizon found.
CHECK: make check-mods MOD=thaumrust_3 not run; make agent-gate not run.

### 2026-12-28T15:36:06Z · @hook-engineer

[hook-engineer] done: The wisp flies by waypoints, zaps with the original's odds, keeps, syncs and drops its own aspect, and is drawn with its glow, core, trail, burst and bolt; all wired into lib.rs. Unit tests, check-mods and the gate pass; nothing was played in the game.
Files: mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/wisp.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/wisp_look.rs, mods/thaumrust_3/hooks/src/glue/client/mod.rs, mods/thaumrust_3/hooks/src/glue/client/glow.rs, mods/thaumrust_3/hooks/src/glue/client/lightning.rs, mods/thaumrust_3/src/render/mod.rs, mods/thaumrust_3/src/render/lightning.rs, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/wisp.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/wisp_core.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/bolt_glow.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/bolt_core.png, mods/thaumrust_3/asset-map.json, planning/mods/thaumrust_3.engine/entities.md, planning/mods/thaumrust_3.engine/render.md
STATUS: done
HOOKS: entity_join_level -> wisp::joined -> removes the phantom's goals, reads Type. entity_part general_entity_tick -> think -> flight, targeting, zap, no fire on a fire wisp. living_incoming_damage -> wisp::hurt -> notes the attacker. entity_invulnerability_check -> wisp::shrugs_off -> fire does nothing to a fire wisp. living_drops -> wisp::drops -> essence with custom_data {aspect}. entity_leave_level -> wisp::gone. client_tick_post -> wisp_look (trail, bursts) and lightning (starts bolts from net_effects::take_zaps). register_render_pipelines, client_setup, client_resources_reloaded, submit_custom_geometry -> glow, core and bolts. register_entity_renderers -> hides the phantom model. client_particle_added, play_sound -> drop the phantom's wing dust and flap near a wisp.
GAPS: none in horizon.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; hooks crate 290 unit tests pass. Clippy on the hooks crate: the only warning in the wisp and bolt files is the unused spawn_wisp (first follow_up).
NOT VERIFIED IN GAME: the 13 contract scenarios and the look (glow, bolt, hidden phantom model, dust and flap) were not played. Watch in step 8: leaving on Peaceful is left to the phantom template, with its AI step paused; the wisp has no code of its own for it.
The bolt is drawn as textured additive quads (p_large, p_small as FXLightningBolt), not as plain lines.
wisp_core.png is a cut-out of particles.png (0,96 256x64), listed under copies in asset-map.json with a note, because slices are square.
render.md is now 19,113 characters, over the 16,000 the ticket allows; it was over before my 400 or so.
Covered of the items left for this ticket: wisp essence custom_data, wisp behaviour, wisp renderer, bolt from take_zaps, burst of a killed wisp, essence of its own aspect, the two sheets in the block atlas. Not covered: phials, the other mobs' renderers, and the effect senders of the wand, trade wand and Axe of the Stream.

## Resolution

### 2026-12-28T15:36:06Z · @conductor

The wisp flies by waypoints, zaps with the original's odds, keeps, syncs and drops its own aspect, and is drawn with its glow, core, trail, burst and bolt; all wired into lib.rs. Unit tests, check-mod
