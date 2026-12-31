---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# openblocks map features: align the death ids with the death part

planning/mods/openblocks.features.json (map-level) lists death_drops, death_store, ob_inventory and grave_rules; the death part uses player_death, player_inventory_store, inventory_command, game_rule_spawn_graves and grave_search. The death tickets now cover both sets so the check is clean; the map file should drop the stale ids or the part should rename to them.

## Resolution

### 2026-12-29T23:08:00Z · @issuectl

The four old ids are removed from the shared list.
