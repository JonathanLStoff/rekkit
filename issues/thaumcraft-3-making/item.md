---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: making a crucible with a casting wand shows no sparkles

Severity low. Owner: hook-engineer. Port: mods/thaumrust_3/hooks/src/glue/items/casting_wand.rs, Site::make_crucible sets the block and returns; make_book and make_furnace beside it do send sparkles. Java: WandManager:96 (createCrucible) sends block event 1 with parameter 1, and TileCrucible:365-369 answers it on the client with blockSparkle(colour 1, count 5). Fix: after the block is set, net_effects::block_sparkle(host, player entity, pos, 1, net_effects::SPARKLES), with the colour as a constant beside BOOK_SPARKLE and FURNACE_SPARKLE in src/items/wand_structures.rs. That the block passes the event on to its tile is the 1.4.7 container block's default; I saw no override in BlockCrucible.

## Resolution

### 2026-12-28T21:32:49Z · @conductor

In tc3-goo-sparkles.
