---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: ccsensors-3-code
---

# horizon: per-slot stack limit on ModContainer for ccrustsensors

Needed for: spec 2.2.1, limit 1 each slot. Missing: a slot limit asked by hoppers, pipes and /item (Container.getMaxStackSize). Proposed: ModContainer { max_stack: Option<u32> }. Workaround: can_place_item refuses a filled slot and the tick throws out the excess.
