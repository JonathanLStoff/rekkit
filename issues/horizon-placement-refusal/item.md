---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# horizon: placement refusal hook for block placement

rustbm Java canBePlacedAt refuses a platform or frame placed without room (launchers.md lines 19-23). horizon-mod-api has on_place only, which runs after the block is placed, so a platform on taken cells can only wait. Needed for point 4.
