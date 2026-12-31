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

# forustry spec slice: tree_blocks

## Description

Part mode on the slice tree_blocks: files in target/fleet/parts/forestry_slices/tree_blocks.txt, brief in target/fleet/prompts/forestry-slice.md

## Comments

### 2026-12-28T07:24:19Z · @spec-writer

[spec-writer] done: tree_blocks slice: 290 wood blocks, 4 other blocks, 1 village feature; 34 tickets (1840k tokens) in part mode.
Files: planning/mods/forestry.parts/tree_blocks.md, planning/mods/forestry.parts/tree_blocks.features.json, planning/mods/forestry.tickets/tree_blocks.json
Counts: 290 wood blocks (29 woods x log, planks, slab, stairs, fence, each fireproof or not; double slab is a state of the slab), 4 other blocks (leaves, sapling_ge, fruit_pod, arboriculture_chest), 0 items, 1 feature (village_arboriculture), 0 entities, 0 multiblocks; 34 tickets, 1840k tokens (tickets file: planning/mods/forestry.tickets/tree_blocks.json). Other-slice keys depended on: tree_growth-tree-genome, tree_shapes-base. Not run: make fleet-tickets CHECK=1 (the slice brief forbids it without SCHEMA=1). Not read: TileNaturalistChest (chest GUI), fruit provider bodies, WorldGenArboriculture, ItemGrafter, the plugin fuel handler, IconProviderWood, render classes, TileLeaves and TileFruitPod and TileSapling load paths (NBT NBT save read), LeafDecay canSustainLeaves in BlockLog, BlockLog.isWood, BlockForustryLeaves.getPickBlock/hitbox, BlockSapling.getPickBlock/hitbox, TileLeaves.writeToNBTDecorative (read), the pod stage texture. Open: fuel value of wood blocks not found in these classes (plugin fuel handler, another slice); Java stairs never burn (no fire override) although they have a fireproof flag, port choice open; hand-pick caller of pickFruit not read; the grafter item key and the naturalist chest key are unknown (village and chest tickets need them); the wood table EnumWoodType is put in wood.rs, tree_growth may own it.

## Resolution

### 2026-12-28T07:24:20Z · @conductor

tree_blocks slice: 290 wood blocks, 4 other blocks, 1 village feature; 34 tickets (1840k tokens) in part mode.
