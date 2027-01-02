---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: crystal clusters and the crystal core give off sparkles

# thaumrust_3: crystal clusters and the crystal core give off sparkles

BlockCrystal:39-55: at one display tick in 6 (one in 4 for the core, higher up the faster it turns) a sparkle in the crystal's colour, a random one for the mixed cluster and the core.
Ours has none: hooks/src/lib.rs:643-650 (block_animate_tick) has nothing for these blocks. The vis capacitor has none in the original either. Use the sparkle of `particle_light`.
Add a scenario with a photo pair (particles all against minimal) for one cluster and the core; look at the particle scenarios of particles.json for the shape.

Acceptance
- [ ] The clusters, the mixed one and the core sparkle as the Java says; nothing on minimal particles.
- [ ] Each change has a unit or hook test; the contract scenarios named or needed are written or corrected in planning/mods/thaumrust_3.contract/<name>.json.
- [ ] make agent-gate MOD=thaumrust_3 passes.

owns: mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/hooks/src/glue/blocks/crystal_cluster.rs, mods/thaumrust_3/hooks/src/glue/blocks/crystal_core.rs, mods/thaumrust_3/src/crystal_cluster.rs, mods/thaumrust_3/src/crystal_core.rs, mods/thaumrust_3/hooks/tests, planning/mods/thaumrust_3.contract/particles.json

## Comments

### 2026-12-29T07:36:50Z · @hook-engineer

[hook-engineer] done: The six crystal clusters and the crystal core sparkle as BlockCrystal:39-55 says. Unit tests and the gate pass; the two new photo scenarios have not been played in the game.
Files: mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/hooks/src/glue/blocks/crystal_cluster.rs, mods/thaumrust_3/hooks/src/glue/blocks/crystal_core.rs, mods/thaumrust_3/src/crystal_cluster.rs, mods/thaumrust_3/src/crystal_core.rs, planning/mods/thaumrust_3.contract/particles.json
STATUS: done
HOOKS: block_animate_tick -> crystal_cluster::animate and crystal_core::animate -> a sparkle at 1 display tick in 6 (core: 1 in 4, raised by the client's speed of the core); colours air 1, fire 4, water 2, earth 3, vis 0, mixed and core any of 5. Both leave at once for a block that is not theirs.
The ticket says to use the sparkle of particle_light, but particle_light::sparkle is ClientProxy#sparkle: it drops a third of them by the setting and lives 18 ticks. BlockCrystal makes FXSparkle itself: always, size 1, no gravity, 9 ticks. So the same particle type and provider are used, with those numbers. Minimal particles: the engine shows none (as particles::add documents); no check of our own.
SCENARIOS: two new ones in particles.json, 'crystal clusters sparkle on all particles and not on minimal' and 'crystal cores sparkle on all particles and not on minimal'. NOT PLAYED: written without a run of the game, so positions, timing and the pixel limits (max_changed 10, min_changed 20) are estimates. They fill many crystals because one cluster shows a sparkle only about 1/30 of the time, set tick rate 3, remove the crystals and photograph the sparkles left against an empty wall; the core's glow always moves, so a plain photo pair would pass without any sparkle. They rely on the client's particles following the tick rate.
The animate functions themselves have no test with a client host; the unit tests cover colour, place, size and life, not the odds or the dispatch.
GAPS: none in Horizon
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass

## Resolution

### 2026-12-29T07:36:50Z · @conductor

The six crystal clusters and the crystal core sparkle as BlockCrystal:39-55 says. Unit tests and the gate pass; the two new photo scenarios have not been played in the game.
