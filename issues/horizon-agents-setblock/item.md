---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: the agent's setblock gives block_changed_by no old_block_entity

runtime/blockctl.rs put_block removes the block entity before level_set without block_change_cause::stash_cleared, which the command's place_state does. A mod that listens gets None for a block that had data. thaumrust_3 no longer depends on it.
