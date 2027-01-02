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

# soul_shards: remove #[expect(dead_code)] from settings::between_tiers when shard.rs calls it

Nothing calls between_tiers() until items-shard-hooks. Once shard.rs does, the expectation is unfulfilled and clippy -D warnings fails until that line in settings.rs is removed; items-shard-hooks needs leave to edit it.

## Comments

### 2026-12-28T16:57:28Z · @conductor

Added to the ticket items-shard-hooks, with leave to edit settings.rs.
