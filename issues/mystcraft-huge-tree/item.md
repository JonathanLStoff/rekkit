---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:ore_gen-huge-tree-crown
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-crystal-formations', '@mystcraft-contracts-dense', '@mystcraft-contracts-b-5']
---

# mystcraft: Huge tree crown (leaf nodes and leaf discs)

Crown of the huge tree, as written in the Huge trees section of ore_gen.md: layer radius from height limit H (layers from 0.75 H to H - 3), 4 random branch nodes per layer at 0.2 x f x (3 + u), node list with attach height, and oak leaf discs (4 x 4 minus corners at y and y+2, 6 x 6 minus corners at y+1). Use exact square root. Done: a generated crown has 12 leaves per radius-2 disk and 32 per radius-3 disk at the node positions.

Size: ~120k tokens.
Read first: spec World generation & resources
Java: WorldGenMystBigTree#generateLeafNodeList, WorldGenMystBigTree#layerSize, WorldGenMystBigTree#genTreeLayer, WorldGenMystBigTree#generateLeaves, WorldGenMystBigTree#generateLeafNode
Files: mods/mystcraft/hooks/src/worldgen/huge_tree_crown.rs
