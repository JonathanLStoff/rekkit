---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: downright-abject-wax
labels:
- mod:forestry
- step:1
closed: 2026-12-28
closed_by: conductor
---

# forestry spec slice: tree_shapes

## Description

Part mode on the slice tree_shapes: files in target/fleet/parts/forestry_slices/tree_shapes.txt, brief in target/fleet/prompts/forestry-slice.md

## Comments

### 2026-12-28T07:36:25Z · @spec-writer

[spec-writer] done: Tree shapes spec written: base rules, 35 species rows in five shape groups, world generation (none found: sapling growth only), 8 tickets.
Files: planning/mods/forestry.parts/tree_shapes.md, planning/mods/forestry.parts/tree_shapes.features.json, planning/mods/forestry.tickets/tree_shapes.json
blocks 0, items 0, features 5 (tree_shapes_columns 8 species, tree_shapes_spheres 6, tree_shapes_branch_rings 8, tree_shapes_supported 7, tree_shapes_branch_heavy 6 = 35 species generators), tickets 8 (tree_shapes-base 120k, -columns 150k, -spheres 150k, -branch_rings_a 70k, -branch_rings_b 80k, -supported 130k, -branch_heavy 140k, -world 60k = 900k). Slice has 47 classes: 35 species generators, 4 bases (WorldGenArboriculture, WorldGenTree, WorldGenTreeVanilla, Direction enum), 8 block-type helpers. Depends on other slices/parts: tree_growth-tree-genome (base comes after it), tree_growth-items-saplings and tree_growth-items-tools (both edit hooks/src/glue/trees.rs; world ticket ordered after them). Unread: GrowthProvider.hasSufficientSaplings, TreekeepingMode subclasses, TileSapling tick chance and method names, BlockUtil material set (named, not enumerated). Natural tree spawn not found: trees come only from sapling growth (TileSapling 49/70) and TreeGenHelper; world ticket is glue only.

## Resolution

### 2026-12-28T07:36:25Z · @conductor

Tree shapes spec written: base rules, 35 species rows in five shape groups, world generation (none found: sapling growth only), 8 tickets.
