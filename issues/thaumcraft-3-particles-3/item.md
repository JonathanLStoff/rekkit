---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o1-particles-bore
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-hud', '@thaumcraft-3-hud-2', '@thaumcraft-3-particles-2', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Particles: bore digging

Crumbs with the dug block's texture and tint, and sparkles, that fly to the bore and vanish there. Done: seen in game (level 5). Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/render.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~80k tokens.
Covers: particles
Read first: spec Particles
Java: FXBoreParticles:14-127, FXBoreSparkle:12-113, ClientProxy#boreDigFx
Files: mods/thaumrust_3/hooks/src/glue/client/particles.rs, mods/thaumrust_3/hooks/src/glue/client/particle_bore.rs, mods/thaumrust_3/content/assets/thaumrust_3/particles/

## Comments

### 2026-12-28T06:14:26Z · @hook-engineer

[hook-engineer] done: The bore's crumbs (dug block's texture, tint, light) and green sparkles fly to the bore and vanish there; unit-tested and wired into lib.rs, but nothing calls bore_dig yet, so not seen in game.
Files: mods/thaumrust_3/hooks/src/glue/client/particle_bore.rs, mods/thaumrust_3/hooks/src/glue/client/particles.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/content/assets/thaumrust_3/particles/bore_sparkle.json, mods/thaumrust_3/content/assets/thaumrust_3/shaders/pipeline/crumbs.wgsl, planning/mods/thaumrust_3.engine/render.md
STATUS: done. HOOKS: register_particle_providers/groups -> particles.rs -> bore_sparkle type; register_render_pipelines, client_setup, client_resources_reloaded, client_tick_post, submit_custom_geometry -> particle_bore.rs -> crumbs kept by the mod, moved each tick and drawn with a pipeline whose buffer holds their texels. ENTRY POINT: particle_bore::bore_dig(host, pos, state, mouth), once per dug block on the client; it applies the particle setting itself (20 / 10 / 0), mouth is the cell before the bore's head. NOT VERIFIED: the shader crumbs.wgsl has never been compiled by the engine and nothing was seen in game. DIFFERENCES FROM THE ORIGINAL: a crumb's 4x4 texels start on a whole texel; crumbs collide as a point, not a 0.2 box, and are not pushed out of blocks; sparkles are engine particles, so they are lit by the world, end at 32 blocks, lose a third on decreased and pass through blocks; the first crumb of each block type unpacks the engine's textures (sprite_pixels), a possible hitch. The covered contract has no `notes` field. CHECK: make check-mods MOD=thaumrust_3 pass. make agent-gate MOD=thaumrust_3 FAILS at its first step, cargo fmt on src/items/connected_logs.rs (not this ticket's file), so its later steps did not run. Hook tests pass; clippy reports only never-used warnings in the particle files, which last until callers exist.

## Resolution

### 2026-12-28T06:14:27Z · @conductor

The bore's crumbs (dug block's texture, tint, light) and green sparkles fly to the bore and vanish there; unit-tested and wired into lib.rs, but nothing calls bore_dig yet, so not seen in game.
