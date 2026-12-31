---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: radar and frame cell lists are not saved in the same way

Platform and frame save their cells in NBT 'cells'; the radar does not, so filler.rs recomputes the radar's 3x3 layer. If the radar's cells ever change, filler.rs and radar.rs must change together; a saved key in radar.rs would remove the duplicate.
