---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o1-particles-b
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-hud', '@thaumcraft-3-hud-2', '@thaumcraft-3-particles', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Particles: bubble, burst, smoke and runes

As the first ticket, for these four, with the froth kinds and the crucible and alembic helpers. Done: each looks as the original's in game (level 5). Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/render.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~120k tokens.
Covers: particles
Read first: spec Particles
Java: FXBubble:10-113, FXBurst:7-59, FXSmokeSpiral:11-72, FXBlockRunes:12-90, ClientProxy:335-413, ClientProxy#blockRunes
Files: mods/thaumrust_3/hooks/src/glue/client/particles.rs, mods/thaumrust_3/hooks/src/glue/client/particle_block.rs, mods/thaumrust_3/content/assets/thaumrust_3/particles/

## Comments

### 2026-12-28T06:07:26Z · @hook-engineer

[hook-engineer] done: Bubble, burst, smoke spiral and runes with the froth, crucible and alembic helpers: compiled, unit tested and wired; not yet played in game, and no block, item or entity calls the makers yet.
Files: mods/thaumrust_3/hooks/src/glue/client/particle_block.rs, mods/thaumrust_3/hooks/src/glue/client/particles.rs, mods/thaumrust_3/hooks/src/glue/client/particle_light.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/content/assets/thaumrust_3/particles/bubble.json, mods/thaumrust_3/content/assets/thaumrust_3/particles/burst.json, mods/thaumrust_3/content/assets/thaumrust_3/particles/smoke_spiral.json, mods/thaumrust_3/content/assets/thaumrust_3/shaders/pipeline/runes.wgsl, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/runes.png, planning/mods/thaumrust_3.engine/render.md
STATUS: done
HOOKS: register_particle_providers and register_particle_groups -> particles.rs -> bubble and burst (additive), smoke_spiral (translucent). register_render_pipelines, client_setup, client_resources_reloaded, client_tick_post, submit_custom_geometry -> particle_block.rs -> runes: quads fixed before a side of the block, additive, full bright.
MAKERS (glue::client::particle_block): crucible_boil, alembic_spill, crucible_bubble, crucible_froth, crucible_froth_down, burst, smoke_spiral, block_runes.
OUTSIDE MY FILES: pack, unpack and no_black_red in particle_light.rs are now pub. textures/block/runes.png is new: a 4x4 sheet of particle/rune_0..15, because a pipeline takes only block or item atlas sprites.
DIFFERENCES FROM THE ORIGINAL: bubbles do not collide with blocks; bubble and burst are lit by the world where the original is full bright; the engine shows none of the three particles beyond 32 blocks or on minimal. At most 1024 runes at once.
NOT CHECKED: nothing was seen in game. Whether the pipeline builds and the sheet is in the atlas is only known once a client starts (a failure logs 'no pipeline thaumrust_3:runes').
GAPS: the horizon follow_up.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; 21 client particle tests pass.

## Resolution

### 2026-12-28T06:07:26Z · @conductor

Bubble, burst, smoke spiral and runes with the froth, crucible and alembic helpers: compiled, unit tested and wired; not yet played in game, and no block, item or entity calls the makers yet.
