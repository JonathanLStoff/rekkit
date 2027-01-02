---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:og-tree-shape
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@thaumcraft-3-saplings-3', '@thaumcraft-3-trees', '@thaumcraft-3-trees-2', '@thaumcraft-3-world-5']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Tree shape: the big-tree algorithm, greatwood

A pure function from a seed, the tree's numbers and a "what is here" query to a list of logs (with axis) and leaves, one tier at a time, so greatwood and silverwood, saplings and world generation share it. With greatwood's numbers and its two tiers. Unit tests: 2x2 trunk, height in range, blocked and short columns, same seed same tree. Done: the crate's tests pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~160k tokens.
Covers: greatwood_tree
Read first: spec Greatwood tree
Java: WorldGenGreatwoodTrees#generateLeafNodeList, WorldGenGreatwoodTrees#genTreeLayer, WorldGenGreatwoodTrees#layerSize, WorldGenGreatwoodTrees#placeBlockLine, WorldGenGreatwoodTrees#generateTrunk, WorldGenGreatwoodTrees#generateLeafNodeBases, WorldGenGreatwoodTrees#validTreeLocation
Files: mods/thaumrust_3/src/worldgen/tree_shape.rs

## Comments

### 2026-12-28T14:23:19Z · @domain-builder-pro

[domain-builder-pro] done: The shared big-tree algorithm and greatwood's numbers, spiders and chunk odds are in worldgen/tree_shape.rs as pure functions; the crate's tests and clippy pass.
Files: mods/thaumrust_3/src/worldgen/tree_shape.rs
STATUS: done
TEST: cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml: pass (637 unit tests); cargo clippy -q --manifest-path mods/thaumrust_3/Cargo.toml --all-targets -- -D warnings: pass. No scenario was played.
API: grow(&TreeShape, seed, base, here) -> Option<Tree {logs with axis, leaves}> runs every tier; GREATWOOD holds its numbers; generate_greatwood(rng, base, here) adds the 1 in 8 spiders (spawner, chest, webs; the chest's loot is the caller's); chunk_tree(rng, flat, biome) is the 1/100 then 1/20 roll with the silverwood biome flag. The caller maps the world to Here: a sapling that grows must be Free, greatwood and silverwood leaves are both Leaves (one block id in the original), grass and dirt are Soil.
SILVERWOOD: its ticket only needs a TreeShape {trunk 1, height 5, branch_slope -0.3, tiers [1.0; 3]}; a test here grows that shape. Its Java has the same least 6 free blocks, and rolls one height limit for all three tiers (WorldGenSilverwoodTrees#a:348-350), where the spec's 'per tier' could be read as three rolls.
AS IN THE JAVA: logs replace whatever is in their way (a block 6 up is overwritten by the 7-high trunk), and a branch that starts through another trunk column can turn that trunk log to X or Z, so a check on the trunk must not ask for axis y on every log.
Random numbers come from rekkit_core XorShift64, so a seed does not give the tree Java's Random would.
DEFERRED: none in this file.
CORE-NEEDS: none.

## Resolution

### 2026-12-28T14:23:19Z · @conductor

The shared big-tree algorithm and greatwood's numbers, spiders and chunk odds are in worldgen/tree_shape.rs as pure functions; the crate's tests and clippy pass.
