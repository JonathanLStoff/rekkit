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

# soul_shards: agent-gate fails clippy on unused code in spawned_mobs.rs

BLAZE, SKELETON, WITHER_SKELETON, MARK, CAGE_MADE, encode_mark, decode_mark, kind_for, counts_as, spawn and is_cage_made are never used outside tests, so clippy -D warnings refuses the crate for every soul_shards ticket. Either the soul cage work calls them, or until then they get #[expect(dead_code, reason = ...)] as between_tiers has in settings.rs. Not silenced here: it is another ticket's code.

## Comments

### 2026-12-28T17:21:18Z · @conductor

Covered by soul-shards-format (now) and soul-shards-take-2 (step 4).
