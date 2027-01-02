---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# harness: no trigger for a scheduled block tick

scaffolding 'tick (random or scheduled)' has a scheduled half that no step runs; hook-find has level_block_tick but no scenario step for it

## Resolution

### 2026-12-30T00:42:39Z · @conductor

Checked: nothing in the original schedules a tick for scaffolding, only setTickRandomly. Decision 14.
