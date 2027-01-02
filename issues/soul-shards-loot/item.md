---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: soul-shards-3-2
closed: 2026-12-28
closed_by: conductor
---

# soul_shards: loot tables of the five spawned entity types

Skip if another ticket already has it. The spec ('Spawned mobs on Horizon', Loot) says a content type's own table is empty if the file is missing, so the drop scenarios will fail. Needed: soul_shards:entities/spawned_blaze as vanilla's without killed_by_player, and four tables with one minecraft:loot_table entry for the template's table. This ticket's file list has none and content-gen wrote none.

## Comments

### 2026-12-28T16:57:25Z · @conductor

Covered by the filed ticket entities-loot.
