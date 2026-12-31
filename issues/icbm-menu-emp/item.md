---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-5-extract
---

# rustbm: menu/emp_tower.json slot count fails check-mods (1-256 required)

make check-mods MOD=rustbm fails on data/icbm/horizon/menu/emp_tower.json; the menu directory is outside content-author ownership.
