---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:og-hilltop-layout
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-nodes', '@thaumcraft-3-nodes-2', '@thaumcraft-3-world-5', '@tc3-gate-contracts-merged']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Hilltop stones: layout

The pure half: the site check and the list of blocks (platform, fill, pillars, vines, spawner, tile, chest) from a seeded random and a "what is here" query. Unit tests: eight pillars of 2 to 4, no corners, refused below y 85. Done: the crate's tests pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~80k tokens.
Covers: hilltop_stones
Read first: spec Hilltop stones
Java: WorldGenHilltopStones#GetValidSpawnBlocks, WorldGenHilltopStones#LocationIsValidSpawn, WorldGenHilltopStones#a, WorldGenHilltopStones#growVines
Files: mods/thaumrust_3/src/worldgen/hilltop.rs

## Comments

### 2026-12-28T03:19:24Z · @domain-builder

[domain-builder] done: Hilltop stones pure half: site check, block layout (platform, fill, pillars, vines, spawner, tile, chest) and the node's place and level, with 12 unit tests.
Files: mods/thaumrust_3/src/worldgen/hilltop.rs
STATUS: done. TEST: cargo test pass (78 + 1), cargo clippy -D warnings clean, contract-check pass. API for the engine side: worldgen::hilltop::layout(&mut XorShift64, |pos| Here, centre, snowy) -> Option<Vec<Placement>> (one entry per position, bottom up; None = site refused); node(&mut rng, centre) -> (pos, level), to call only after layout gave Some. The caller maps blocks to Here: Air (every air kind), Ground (stone, grass block, dirt), Snow (the layer, not the block), TallGrass, Flower (dandelion, poppy), Other. Cling is the side of the vine touching the pillar. Chest: roll dungeon loot once per loot_seeds entry, then put the tool in its slot, over what is there. Details from the Java: a pillar that reaches 4 without its stop roll gets no vines; a strand is at most 5 long; a flower on a site point refuses it; the checked points leave out (-2,2) and (2,-2). DEFERRED: the 1 in 3 chunk roll, the no-unstable-node-within-250 check, the not-flat check and the placing itself (generateSurface, engine side; not in this ticket). CORE-NEEDS: none.

## Resolution

### 2026-12-28T03:19:24Z · @conductor

Hilltop stones pure half: site check, block layout (platform, fill, pillars, vines, spawner, tile, chest) and the node's place and level, with 12 unit tests.
