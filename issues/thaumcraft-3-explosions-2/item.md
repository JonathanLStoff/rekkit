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

# thaumrust_3: explosions do not destroy magic and following items (needs a hook in lib.rs)

Point 9 of tc3-shards, the half left. Owns needed: hooks/src/lib.rs and hooks/src/glue/entities/special_items.rs. The API has the hook: add explosion_start to lib.rs (ExplosionStart gives dimension, center, radius; explosion_detonate has the entity list but no radius) and call a new special_items function that must never cancel. For each magic or following item within 2 x radius: distance from the centre to the item, exposure by level.clip from the centre to points of its box, damage by thaumrust_3::items::special_item::blast_damage, taken from Held.health; discard at 0 or less, else save HELD (EntitySpecialItem:109-117). It was not written because an uncalled function is a dead-code warning.

## Resolution

### 2026-12-28T23:28:24Z · @conductor

Settled 2026-12-28: fixed in the code or the contract and replayed, or a duplicate of another open issue.
