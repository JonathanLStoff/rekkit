---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:1
- mod:thaumrust_3
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: spec part ore_gen

## Description

Part mode for target/fleet/parts/thaumrust_3/ore_gen.txt: outline planning/mods/thaumrust_3.parts/ore_gen.md, attributes planning/mods/thaumrust_3.parts/ore_gen.features.json, tickets planning/mods/thaumrust_3.tickets/ore_gen.json. Scope: Thaumcraft 3 for 1.4.7 only (assets/decompiled/Thaumcraft).

## Comments

### 2026-12-27T22:43:17Z · @spec-writer

[spec-writer] done: Ores, trees, flowers, nodes, hilltop stones and mound outlined; 24 tickets, 2,480k. The mound's block list is unread and its template ticket is blocked on a converter.
Files: planning/mods/thaumrust_3.parts/ore_gen.md, planning/mods/thaumrust_3.parts/ore_gen.features.json, planning/mods/thaumrust_3.tickets/ore_gen.json
SPEC: planning/mods/thaumrust_3.parts/ore_gen.md
TICKETS: 24 tickets, 2480k tokens; depends on ent-types-mobs (entities). The ore, log, leaf, flower and obsidian totem and tile blocks (blocks part) and the aura system and config (other part) have no tickets yet: og-ores-single, og-ores-infused, og-cinderpearl, og-greatwood, og-silverwood, og-queue, og-nodes, og-hilltop, og-mound-template and og-mound need after keys for them.
COUNTS (registered, outlined): world generators 1/1; ore kinds 7/7 (cinnabar, amber, five infused); trees 2/2; flower patches 2/2; sites 2/2 (hilltop, mound: its blocks not listed); node sources 5/5; vanilla biomes 23/23.
HOOKS: register_feature_type, chunk_load, level tick, attachments, biome_modifier data.
NOT CONFIRMED: WorldGenMound:76-2514; ThaumcraftWorldGenerator#generate, #worldGeneration and #generateFlowers (dimension choice and regeneration seed); the tree classes' inner methods; the finder adp. Obfuscated block and item names (amq.*, up.bH) were matched from id order and context, not from a mapping file: a contract author should confirm a doubtful one.
For the blocks part: saplings should grow through og-tree-shape and og-silverwood-shape. For the other part: biome aura data is covered by og-biome-info; the world regeneration switches are not covered here.
CORRECTION to section 4: shimmerleaf generates only with a silverwood tree, which also makes a pure node of 200-399.
OPEN: 4 (follow_ups).

## Resolution

### 2026-12-27T22:43:17Z · @conductor

Ores, trees, flowers, nodes, hilltop stones and mound outlined; 24 tickets, 2,480k. The mound's block list is unread and its template ticket is blocked on a converter.
