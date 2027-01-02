---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# pad_at needs the cruise launcher's set target

pad_at takes &Game, so it cannot read the cruise block entity. Planned fix: per-dimension target list written by cruise_tick.
