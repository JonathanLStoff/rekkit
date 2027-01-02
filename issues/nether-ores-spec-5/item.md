---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: nether-ores-8
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores spec: hook table says server_tick works the hazards queue

planning/mods/rusty_nether_ores.md line 481 lists player_destroyed_block, block_changed, server_tick for hazards; it should add level_tick_post (works the queue) and level_unload (drops it), with server_tick only clearing the break notes.

## Resolution

### 2026-12-28T01:49:38Z · @conductor

Hook table corrected in the part file and merged.
