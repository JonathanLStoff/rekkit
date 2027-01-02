---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:og-hilltop
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-8', '@thaumcraft-3-burial-2', '@thaumcraft-3-cinnabar-3', '@thaumcraft-3-entity-4', '@thaumcraft-3-first', '@thaumcraft-3-flowers-3', '@thaumcraft-3-hilltop', '@thaumcraft-3-nodes', '@thaumcraft-3-nodes-2', '@thaumcraft-3-obsidian', '@thaumcraft-3-site', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Hilltop stones in the world

The queue's step for chunks that did not roll a mound: 1 in 3, no unstable node within 250, not on flat worlds; then the unstable node of 400-599, 5 above. The chest's loot table: the vanilla dungeon table twice, 1 in 10 one of the five elemental tools. The spawner makes wisps. Also a feature placing it, for /place. Done: the hilltop scenarios pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `entities.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~120k tokens.
Covers: hilltop_stones
Read first: spec Hilltop stones
Java: ThaumcraftWorldGenerator:143-165, WorldGenHilltopStones:77-114
Files: mods/thaumrust_3/hooks/src/glue/worldgen/hilltop.rs, mods/thaumrust_3/content/data/thaumrust_3/worldgen/feature/hilltop_stones.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/chests/hilltop_stones.json

## Comments

### 2026-12-28T14:50:15Z · @hook-engineer

[hook-engineer] done: Hilltop stones are built by the new-chunk queue (1 in 3, no unstable node within 250) and by /place feature, with wisp spawner, loot chest and an unstable node of 400-599 five above. Compiled and unit-tested, not played in the game.
Files: mods/thaumrust_3/hooks/src/glue/worldgen/hilltop.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/content/data/thaumrust_3/worldgen/feature/hilltop_stones.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/chests/hilltop_stones.json, planning/mods/thaumrust_3.engine/worldgen.md
STATUS: done. HOOKS: queue.rs -> hilltop::step -> roll, unstable node check, stones and node; register_feature_type hilltop_stones -> checks the site and queues it; level_tick_post -> hilltop::tick -> builds what the feature queued, node included; server_stopped -> hilltop::stopped -> clears the queue. GAPS: none that block. CHECK: make check-mods MOD=thaumrust_3 pass. All 256 hooks tests pass (8 new), and the 12 of tc::worldgen::hilltop. Clippy names nothing in hilltop.rs. make agent-gate MOD=thaumrust_3 FAILS at its first step, cargo fmt on the core crate, only on src/worldgen/silverwood.rs and src/worldgen/tree_shape.rs, which are not this ticket's; it stopped there, so its later steps did not run. No scenario was played. Unproven until step 8: that 'execute if items' on the unopened chest (scenario [b] 1) unpacks its LootTable; that stacked totems get the right look in the world (reasoned from the totem's on_place). Choices: granite, diorite, andesite, podzol and coarse dirt count as ground and fern as tall grass, as in mound.rs; the engine offers no biome top block that I found, so top_block() lists the biomes without grass and another mod's biome gets grass; snowy is a list of biomes, from the reading of c() as enable-snow. The tool comes from the loot table as the ticket asks, so it takes a free slot and does not overwrite one as the original could; the layout's own tool roll and second loot seed are not used.

## Resolution

### 2026-12-28T14:50:15Z · @conductor

Hilltop stones are built by the new-chunk queue (1 in 3, no unstable node within 250) and by /place feature, with wisp spawner, loot chest and an unstable node of 400-599 five above. Compiled and unit
