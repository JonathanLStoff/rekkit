---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: soul-shards-8
---

# e2e-gen: do not add back entries a review removed

On the reviewed oxidized_shards file, make e2e-gen re-added 2 trigger_items and 67 stage_3_interactions as drafts, many on minecraft:air. The test-smith brief tells the agent to run it before reporting, so each run undoes a review. It needs a way to record rejected entries, or a check-only mode, and should never draft minecraft:air as a target.
