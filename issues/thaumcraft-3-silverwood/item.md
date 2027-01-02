---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:og-silverwood-shape
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-tree', '@thaumcraft-3-trees', '@thaumcraft-3-trees-2']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Silverwood tree shape

Silverwood's numbers and three tiers on the shared tree shape; where its methods differ from greatwood's, a parameter of the shape, not a copy. Unit tests as for greatwood. Done: the crate's tests pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~90k tokens.
Covers: silverwood_tree
Read first: spec Silverwood tree
Java: WorldGenSilverwoodTrees:341-382, WorldGenSilverwoodTrees#layerSize, WorldGenSilverwoodTrees#genTreeLayer, WorldGenSilverwoodTrees#validTreeLocation
Files: mods/thaumrust_3/src/worldgen/silverwood.rs

## Comments

### 2026-12-28T14:26:44Z · @domain-builder

[domain-builder] done: Silverwood's numbers on the shared tree shape, and its world generation: pure node one above the base and a shimmerleaf patch. Tests, clippy and contract-check pass.
Files: mods/thaumrust_3/src/worldgen/silverwood.rs
STATUS: done. TEST: cargo test pass (663), clippy -D warnings pass, contract-check pass. The Java methods of WorldGenSilverwoodTrees match what tree_shape.rs already does; only the numbers differ, so tree_shape.rs needed no new parameter. A sapling uses grow(&SILVERWOOD, ..); world generation uses generate_silverwood(rng, base, here, flower_ground). flower_patch is public, for other WorldGenCustomFlowers patches (cinderpearl). The contract's unit-test notes: node height is tested here; the chance per chunk and the biome flag were already tested in tree_shape.rs (the_trees_of_a_chunk). DEFERRED: none in the domain; contract scenarios were not played. CORE-NEEDS: none.

## Resolution

### 2026-12-28T14:26:44Z · @conductor

Silverwood's numbers on the shared tree shape, and its world generation: pure node one above the base and a shimmerleaf patch. Tests, clippy and contract-check pass.
