---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: achingly-humdrum-wall
---

# rustbm: explosive fragment explodes at the last stuck cell

ESuiPian.explode uses xTile/yTile/zTile; a fragment that hits a mob before sticking explodes at -1,-1,-1. Confirm the original's behaviour and keep or fix.
