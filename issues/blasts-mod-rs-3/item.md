---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: icbm-3-code
closed: 2026-12-28
---

# blasts/mod.rs: no Act for a flying block with motion and gravity from EFeiBlock

Red matter lifts 20 percent of removed blocks into EFeiBlock entities (spin 50 times rand each, at pos + 0.5). Lift needs motion and gravity; the EFeiBlock values are not in the brief. Give the values, then emit Lift for those blocks.
