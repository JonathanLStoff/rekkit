---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-3-2
closed: 2026-12-28
closed_by: conductor
---

# soul_shards: unused code in spawned_mobs.rs fails clippy -D warnings

kind_for, counts_as, spawn, is_cage_made and others in mods/soul_shards/hooks/src/spawned_mobs.rs have no caller yet: 11 dead-code warnings. Either the code that uses them has to land or they need `#[expect(dead_code, reason = ...)]` as in settings.rs.

## Comments

### 2026-12-28T17:21:19Z · @conductor

Covered by soul-shards-format (now) and soul-shards-take-2 (step 4).
