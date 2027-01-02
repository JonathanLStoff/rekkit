---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
- needs-split
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: ores and plants in flat worlds as the original has them

ThaumcraftWorldGenerator#generateSurface (its Java: make java-show) decides per world type; the biome modifiers cannot:
- Cinnabar and amber ore are generated in flat worlds too, even with their features off: generate them natively there, without doubling the ore where the biome modifier applies.
- Cinderpearl patches keep out of flat worlds (line 128); so does every other plant the original keeps out there.
Pure rule and tests in src/worldgen, the wiring in hooks/src/glue/worldgen.
Done: cargo test --locked passes in both crates, with a test for a flat and a normal world.

## Comments

### 2026-12-28T17:52:49Z · @hook-engineer

[hook-engineer] partial: Flat worlds now get cinnabar, amber and infused stone natively, features on or off. The placement thaumrust_3:not_flat is registered but no placed feature uses it yet: until four JSON files name it, cinderpearl still grows, and the ores are doubled, in flat worlds with features on.
Files: mods/thaumrust_3/src/worldgen/flat.rs, mods/thaumrust_3/src/worldgen/mod.rs, mods/thaumrust_3/hooks/src/glue/worldgen/flat.rs, mods/thaumrust_3/hooks/src/glue/worldgen/mod.rs, mods/thaumrust_3/hooks/src/glue/worldgen/greatwood.rs, mods/thaumrust_3/hooks/src/glue/worldgen/queue.rs, mods/thaumrust_3/hooks/src/glue/worldgen/regen.rs
STATUS: partial (the rest is content/data, which the content-author owns).
HOOKS: level_tick_post -> worldgen::queue::tick -> regen::new_chunk: a new chunk of a flat world gets the ore steps last, with the code regeneration already used. register -> worldgen::flat::register -> placement modifier type thaumrust_3:not_flat, which drops every position in a flat world.
Infused stone is included beyond the ticket's two ores: generateSurface:202-214 has no flat check either, so it was missing in the same way.
The tree roll already left flat worlds out. In generateSurface only trees, cinderpearl (128) and structures (143) are kept out.
Depths are the same absolute y as in normal worlds (cinnabar 0-50, infused 0-59, amber 5-29 under the surface), so a flat world without stone there gets none.
Flat chunks whose sites were done before this change get no ores.
Not played in the game: only unit tests, for a flat and a normal world, in both crates.
GAPS: no horizon gaps.
CHECK: cargo test --locked pass in both crates; make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass.

### 2026-12-28T17:54:32Z · @hook-engineer

[hook-engineer] partial: The Rust side is finished and rechecked, but the ticket is not met in the game: until four placed_feature JSON files name thaumrust_3:not_flat, a flat world with features on still grows cinderpearl and gets its ores twice.
Files: mods/thaumrust_3/src/worldgen/flat.rs, mods/thaumrust_3/src/worldgen/mod.rs, mods/thaumrust_3/hooks/src/glue/worldgen/flat.rs, mods/thaumrust_3/hooks/src/glue/worldgen/mod.rs, mods/thaumrust_3/hooks/src/glue/worldgen/greatwood.rs, mods/thaumrust_3/hooks/src/glue/worldgen/queue.rs, mods/thaumrust_3/hooks/src/glue/worldgen/regen.rs
STATUS: partial. All the code was written by the earlier agent; this run changed no mod file. It confirmed that no JSON under mods/thaumrust_3 names not_flat yet, and re-ran the checks.
HOOKS: level_tick_post -> worldgen::queue::tick -> regen::new_chunk: a new chunk of a flat world gets cinnabar, amber and infused stone natively, features on or off. register -> worldgen::flat::register -> placement modifier type thaumrust_3:not_flat, which drops every position in a flat world.
The native ores place the features by the ids thaumrust_3:ore_cinnabar, ore_amber and ore_infused_stone, which are also the names of the placed features. From the code around it (magical_flower_patches exists only as the feature a placed feature refers to) place_feature takes the configured feature, so not_flat in the placed features should not stop the native ores; this was not checked in the engine.
Infused stone goes beyond the ticket's two ores (earlier agent: generateSurface:202-214 has no flat check either). The Java was not reread in this run.
Depths are the same absolute y as in normal worlds, so a flat world without stone there gets none. Flat chunks whose sites were done before this change get no ores.
Not played in the game: only unit tests, for a flat and a normal world, in both crates.
GAPS: no horizon gaps.
CHECK: cargo test --locked pass in both crates; make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass.

### 2026-12-28T17:54:32Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-28T17:55:52Z · @conductor

Rust side done. The placed features, amber's conductor property and the look in the game went to tc3-content-loose-5 and step 8.
