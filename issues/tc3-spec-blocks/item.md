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

# thaumrust_3: spec part blocks

## Description

Part mode for target/fleet/parts/thaumrust_3/blocks.txt: outline planning/mods/thaumrust_3.parts/blocks.md, attributes planning/mods/thaumrust_3.parts/blocks.features.json, tickets planning/mods/thaumrust_3.tickets/blocks.json. Scope: Thaumcraft 3 for 1.4.7 only (assets/decompiled/Thaumcraft).

## Comments

### 2026-12-27T22:49:01Z · @spec-writer

[spec-writer] done: Outline, attributes and 45 tickets for the 55 blocks no other part had; every block of the outline is now in a ticket.
Files: planning/mods/thaumrust_3.parts/blocks.md, planning/mods/thaumrust_3.parts/blocks.features.json, planning/mods/thaumrust_3.tickets/blocks.json
SPEC: planning/mods/thaumrust_3.parts/blocks.md (merged into planning/mods/thaumrust_3.md by the check). TICKETS: 45, 5140k tokens (20 contract, 5 texture, 10 content, 10 code), prefix bl-. Depends on be2-owned, og-biome-info, og-tree-shape, og-silverwood-shape, ent-falling-goo. COUNTS: block registrations 24 (GameRegistry.registerBlock lines in CommonProxy), all 24 outlined; outline blocks 100, all 100 covered (45 by be1/be2, 55 by this part: 16 candles, 16 warded stones, warded glass, 6 infused stones, 2 ores, 2 saplings, 2 logs, 2 leaves, 2 flowers, flux goo, amber block and bricks, totem, tile, arcane wood). GUIs in this part none; block entities TileOwned only (warded stones and glass). Recipes were not counted or ticketed here (other part). CHECK: exit 1 with 143 problems, but it prints only the first 80; none of those printed is from blocks.json, they are in block_entities, block_entities2 and entities and on uncovered items. My own count of covers finds no uncovered block. RESTORING: a removed warded block saves id, meta and tile data to a per-dimension queue that WorldTicker empties on the next world tick; only a creative break or the owner's wand sets safeToRemove. OPEN (1): flux goo sideways spread, see follow-up. NOT CONFIRMED: vanilla block ids are read from obfuscated names; which vanilla method BlockFluxGoo#b overrides; whether the engine's block state model hook can see neighbours (bl-flux-goo-look has a fallback). HOOKS: random_tick, neighbor_changed, can_survive, block_animate_tick, explosion_detonate, piston_push_reaction, register_block_state_models. CORE: none.

## Resolution

### 2026-12-27T22:49:01Z · @conductor

Outline, attributes and 45 tickets for the 55 blocks no other part had; every block of the outline is now in a ticket.
