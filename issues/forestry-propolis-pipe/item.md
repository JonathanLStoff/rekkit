---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: downright-abject-wax
---

# forestry: propolis pipe type filters

PipeLogicPropolis.matchType is never called in PipeItemsPropolis.filterPossibleMovements; the BEE, PURE and typed filters have no effect unless a caller outside this slice uses them.
