---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:ent-golem-render
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-dart', '@thaumcraft-3-golem-10', '@thaumcraft-3-golem-9', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Golem models and textures

One renderer for the eight golems: plain and advanced model, texture by kind (golem_wood, golem_clay, golem_stone, golem_straw, golem_iron and the tallow one), walk, arm swing and damage look. Done: each golem is drawn with its own texture, not the zombie's. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/entities.md` and `render.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): show the golem's healing flash (thaumcraft-3-show). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~170k tokens.
Covers: wood_golem, clay_golem, advanced_clay_golem, stone_golem, advanced_stone_golem, straw_golem, tallow_golem, iron_golem_guardian
Read first: spec Engine support, Golem base entity
Java: ModelGolem#ModelGolem, ModelGolem#a, ModelGolemAdvanced#ModelGolemAdvanced, RenderGolemBase#RenderGolemBase, RenderGolemBase#render
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/render.rs

## Comments

### 2026-12-28T18:24:04Z · @hook-engineer

[hook-engineer] partial: All eight golems have a renderer (plain and advanced model, own texture, core pieces, marker, accessories, walk, sway, carried item, hit tint, healing flash), compiled and wired. The damage cracks probably do not show yet, nothing calls the attack arm swing, and check-mods and agent-gate were not run.
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/render.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs, mods/thaumrust_3/hooks/src/lib.rs
STATUS: partial (stopped by the context limit of 200k).
HOOKS: entity_part general_entity_tick (second part on each golem) -> render::tell -> publishes core, accessories, colour, carried stack and motion start times in the synced attachment golem_look; register_entity_renderers -> render::renderers -> draws the golem; register_entity_render_state_modifiers -> render::render_states -> passes look and health share to the renderer; client_tick_post -> render::client_tick -> makes ten faded crack textures; entity_leave_level -> render::left -> forgets the golem.
CHECK: make check-mods MOD=thaumrust_3: NOT RUN. make agent-gate MOD=thaumrust_3: NOT RUN. Run and passing: clippy --all-targets on the hooks crate without warnings (before a last rustfmt of render.rs), and the 14 unit tests of render.rs. Nothing was played or seen in the game.

LEFT, in order:
1. Cracks. The engine cannot fade a model_part, so make_cracks reads the pixels of thaumrust_3:entity/golem_damage with texture_sprites + sprite_pixels and makes ten dynamic textures. I found at the very end that texture_sprites looks in the block sprite arrays (horizon-client-render/src/block_sprites.rs:119: only textures that models and the game's own drawing name), while model_part looks in the GUI atlas (native_block_entity_draw.rs:1975). So it most likely answers None: the log then says 'hurt golems show no cracks: no texture ..' and hurt golems show only the red tint of a hit. Not confirmed in the game. A possible way: bring the sheet over a second time under textures/block and name it in a model, so that it is in the arrays, then use that name in DAMAGE. The sheet is 256x256 and comes from the original jar by asset-map.json; git does not track it.
2. Arm swing on a strike, harvest or shot: render::start(host, entity, Motion::Act | Motion::LeftArm) is ready and tested, but nobody calls it (see the follow_up). The walking swing of the arms works from the walk animation.
3. Engine reference, not yet corrected. render.md: texture_sprites / sprite_pixels read the block arrays, not the GUI atlas that quad and model_part use; textured_quad takes a ModelPart's faces with vertices [1, 2, 3, 0]; NbtString::to_string() returns a Result; LivingRenderState has no attack swing, so a mob's swing must be synced by the mod.
4. Run both make checks.

CHOICES to know: the healing flash is started from a health rise of at most 1 between two ticks, as body.rs does not tell; another source that heals 1 or less would flash too. On a golem with a colour the original resets the GL colour after the marker, so there its tint and faded cracks reach only the head; here the whole golem is tinted. Carried chests and other special-model blocks are held as flat items, and a filled jar does not get its own offset (-1.8 in the original). The tooltip of the guardian's placer, which the contract notes name, already has a unit test in src/golems/state.rs.

### 2026-12-28T18:27:37Z · @hook-engineer

[hook-engineer] done: One renderer draws the eight golems with their own model, texture, core pieces, accessories, marker, load, walk, damage cracks and healing flash; compiled and unit-tested, not yet seen in the game. The arm swing on a strike, harvest or shot still needs one call in each of three files of other tickets.
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/render.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/render.md, planning/mods/thaumrust_3.engine/entities.md
STATUS: done. HOOKS: register_entity_renderers -> render::renderers -> models and pose; register_entity_render_state_modifiers -> render::render_states -> brings the synced look and health to the renderer; general_entity_tick (entity part Shown) -> tell -> core, accessories, colour, load, healing flash (issue thaumcraft-3-show); register_runtime_sprites -> render::sprites -> golem_damage.png again as a block sprite, so its pixels can be read; client_tick_post -> render::client_tick -> the cracks at ten strengths (the original fades them continuously; model_part cannot fade); entity_leave_level -> render::left. The cracks used to look up entity/golem_damage, which texture_sprites does not know, so none could show; fixed from the engine's source, not confirmed in play. The crack faces lie 0.1 texel above the golem's to avoid flicker. GAPS: no horizon follow_up. CHECK: make check-mods MOD=thaumrust_3 pass, make agent-gate MOD=thaumrust_3 pass, cargo clippy --all-targets on the hooks crate without warnings, cargo fmt clean, 502 tests pass (15 in render.rs). NOT PLAYED: nothing here was looked at in the game: placement of the load and accessories, cracks, healing flash. No scenario of the contract compares a golem's looks. render.md (22,900 characters) and entities.md (19,600) are over the 16,000 the ticket names; I added three entries and cut none of the others' text.

## Resolution

### 2026-12-28T18:27:37Z · @conductor

One renderer draws the eight golems with their own model, texture, core pieces, accessories, marker, load, walk, damage cracks and healing flash; compiled and unit-tested, not yet seen in the game. Th
