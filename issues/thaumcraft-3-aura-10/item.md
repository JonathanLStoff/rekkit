---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o2-aura-render
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-9', '@thaumcraft-3-goggles', '@thaumcraft-3-textures-19', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Aura nodes seen through the goggles

Draw the nodes as textured quads facing the player while the Goggles of Revealing are worn: layers, turning, pulsing, sizes, blending, the 10 node and 64 block limits and the trailing position as the spec says. Turning and pulsing follow game time. Done: a client screenshot beside a normal, a dark and a locked node shows them with the goggles and nothing without. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Also left for it by others (detail in issues/<name>/item.md): draw the aura transfer between two nodes on the client (thaumcraft-3-draw-2). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~140k tokens.
Covers: aura_nodes
Read first: spec Aura node sync and drawing, Engine support
Java: RenderEventHandler#renderAuraNodes, UtilsFX#renderFacingQuad
Files: mods/thaumrust_3/hooks/src/glue/aura_render.rs

## Comments

### 2026-12-28T16:38:18Z · @hook-engineer

[hook-engineer] done: Aura nodes and the vis transfer sparkle are coded, unit tested and wired up, but NOT seen in the game: six textures are missing from the block atlas (follow_up 1), so until they are added only the dark node's vortex layer can show. No screenshot was taken.
Files: mods/thaumrust_3/hooks/src/glue/aura_render.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/hooks/src/glue/net.rs, planning/mods/thaumrust_3.engine/render.md
STATUS: done (code); the ticket's screenshot is still open, see follow_ups.
HOOKS: register_render_pipelines, client_setup, client_resources_reloaded -> aura_render::pipelines / resources_loaded -> eight optional pipelines, vortex blended normally, the rest additive, depth tested, no depth written. submit_custom_geometry -> aura_render::draw -> goggles only: at most 10 nodes within 64 blocks, layers in the original's order, turning and pulsing by game time, trailing position. client_tick_post -> aura_render::client_tick -> moves the transfer sparkles. net::receive arm for Message::AuraTransfer -> aura_render::transfer -> starts one (FXSparkle with leyLineEffect), goggles only.
CHOICES: node textures lie a quarter turn round, as UtilsFX#renderFacingQuad's uv has them. The ten nodes are the first by key (the original: hash map order). The turning axis runs from the camera, so it differs from the original in third person. Nodes under 2 blocks apart show no transfer: the original divides by zero there. The sparkles are quads of our own, not engine particles, so the 32 block limit and the particle setting do not apply.
TESTS: 11 unit tests in aura_render.rs (layers by kind, blending, speeds, sizes, both limits, trailing, facing and turning, transfer). The covered scenarios are server side and were not played.
GAPS: no horizon follow_ups.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass.

## Resolution

### 2026-12-28T16:38:18Z · @conductor

Aura nodes and the vis transfer sparkle are coded, unit tested and wired up, but NOT seen in the game: six textures are missing from the block atlas (follow_up 1), so until they are added only the dar
