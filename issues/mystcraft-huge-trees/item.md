---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:ore_gen-huge-trees
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-huge-tree', '@mystcraft-contracts-dense', '@mystcraft-contracts-b-5']
---

# mystcraft: Huge trees symbol and trunk, roots, branches

One attempt per populated chunk at 8 to 23 blocks into the chunk on the surface height. Follow the Huge trees section of ore_gen.md: height limit 20 + nextInt(50), ground check (skip water downward; grass or dirt below), crown base max(ground, 128 - H - nextInt(16)), abort below height 25, 2x2 oak trunk, roots (range = trunk height / 4, three random ints each), branch logs to every crown node, write order leaves, trunk, roots, branches, and the generic line rule. Done: level 4 scenario places one tree and finds its log and leaf blocks; a tree at a low ground site is skipped.

Size: ~150k tokens.
Covers: huge_trees
Read first: spec World generation & resources
Java: symbol_HugeTrees#registerLogic, WorldGenMystBigTree#a, WorldGenMystBigTree#validTreeLocation, WorldGenMystBigTree#generateTrunk, WorldGenMystBigTree#generateRoots, WorldGenMystBigTree#generateLeafNodeBases, WorldGenMystBigTree#placeBlockLine
Files: mods/mystcraft/hooks/src/worldgen/huge_trees.rs
