---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: tile scan costs 81 block-entity queries every powered tick

The engine refuses boxes over 64 chunks, so the 1001-block square is cut into 112-block boxes. Spec scans every tick; if the server lags, scan every 20 ticks or cache the tile list (shortcut noted in radar.rs).
