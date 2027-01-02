---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: placement in a banned region drops the item (L7)

Only prime() calls Protection::banned (answered not banned, one call). The placement ban in set_placed_by / on_place is not done.
