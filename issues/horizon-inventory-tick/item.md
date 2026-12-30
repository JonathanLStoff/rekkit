---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# horizon: inventory_tick event does not carry the holding entity

InventoryTickEvent has only stack, slot and selected; SigilOfGrowth.func_77663_a uses the holding player for position, effects and creative/hurt, so the owner stands in for it.
