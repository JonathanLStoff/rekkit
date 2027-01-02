---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o1-particles-a
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aspect', '@thaumcraft-3-hud', '@thaumcraft-3-hud-2', '@thaumcraft-3-textures-16', '@tc3-gate-contracts-merged', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Particles: sparkle, wisp and arc

Register the particle types and the calls that make them, with the count by setting and the distance limit. Done: each looks as the original's in game (level 5) and the count has a test. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/render.md` and `entities.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): use the mod's own wisp and sparkle particles for the projectiles (thaumcraft-3-use-3). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~120k tokens.
Covers: particles
Read first: spec Particles
Java: FXSparkle:16-172, FXWisp:17-173, FXWispArcing:15-106, ClientProxy:311-332, ClientProxy:416-452, ClientProxy#particleCount
Files: mods/thaumrust_3/hooks/src/glue/client/particles.rs, mods/thaumrust_3/hooks/src/glue/client/particle_light.rs, mods/thaumrust_3/content/assets/thaumrust_3/particles/

## Comments

### 2026-12-28T06:02:58Z · @hook-engineer

[hook-engineer] done: Sparkle, wisp and arc particles with the original's colours, size, motion and life, the count by setting and the distance limit; the alumentum and frost shard trails use them. Unit tests and both checks pass; not looked at in game, and the engine cannot light them fully (follow-up).
Files: mods/thaumrust_3/hooks/src/glue/client/particles.rs, mods/thaumrust_3/hooks/src/glue/client/particle_light.rs, mods/thaumrust_3/hooks/src/glue/client/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/projectiles.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/content/assets/thaumrust_3/particles/sparkle.json, mods/thaumrust_3/content/assets/thaumrust_3/particles/dark_sparkle.json, mods/thaumrust_3/content/assets/thaumrust_3/particles/wisp.json, mods/thaumrust_3/content/assets/thaumrust_3/particles/dark_wisp.json, mods/thaumrust_3/content/assets/thaumrust_3/particles/arc.json, planning/mods/thaumrust_3.engine/render.md
STATUS: done
HOOKS: register -> glue::client::register -> the particle keys; register_particle_groups -> particles::groups -> a glowing (additive) and a covering group (colour 5 only); register_particle_providers -> particle_light::providers -> the motion; client_tick_post -> projectiles::client_tick -> the trails, made on the client so that they follow its own particle setting.
CALLS for other tickets, all in glue/client/particle_light.rs, client side: sparkle (proxy.sparkle; SPARKLE_SIZE when no size is given), block_sparkle (blockSparkle), colored_wisp (wispFX), wisp (wispFX2, and wispFX3 with `to`), essentia_arc (sourceStreamFX). For the next particle tickets, in particles.rs: count_here, in_sight, draws, below, add, TYPES. block_sparkle, colored_wisp, essentia_arc and Swell::GrowsFirst give unused warnings until their callers exist.
TESTS: count on each setting, distance limit, colours, life, sizes, sprite frames, gravity, arc path, sprites on disk. The covered contract scenarios have no notes that ask for more.
NOT VERIFIED: nothing was played. That the client lists the thrown entities and their velocity for the trails, and how the glow looks, is from the source and firebat.rs only.
DIFFERS: wisps and arcs use the fancy limit of 50 blocks (the engine has no fast graphics setting), but the engine itself stops at 32. Wisps and block sparkles do not collide.
GAPS: the horizon follow-ups below.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass

## Resolution

### 2026-12-28T06:02:58Z · @conductor

Sparkle, wisp and arc particles with the original's colours, size, motion and life, the count by setting and the distance limit; the alumentum and frost shard trails use them. Unit tests and both chec
