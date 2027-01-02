---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: is_ladder cannot read the properties of the state it is asked about

LoopContext has no block-state reads, so a block that climbs only in some states must prepare a list of states in another hook.
