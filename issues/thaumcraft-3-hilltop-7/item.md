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

# thaumrust_3: hilltop loot test reads the wrong pool

hilltop.rs:437 takes pools[1] as the tool pool, but in hilltop_stones.json that is thaumrust_3:inject/dungeon (rolls 2) and the tools (rolls 1) are pools[2]. Use pools[2] if the inject pool is intended; cargo test --locked fails until then.

## Resolution

### 2026-12-28T17:55:35Z · @conductor

In the ticket tc3-crystal-sound.
