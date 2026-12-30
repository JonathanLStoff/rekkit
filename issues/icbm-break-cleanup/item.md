---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: break cleanup for radar_station is not wired (Hooks::break_block in mods/icbm/hooks/src/lib.rs, not owned by this ticket)

Breaking the base must clear the radar cell and the nine rustbm:multiblock_filler cells above it (contract L1 scenario expects 18 air cells in y=1..2 after break). The break_block level hook needs a branch that checks rustbm:radar_station and sets air on those 10 cells; equivalent_rust_2 lib.rs shows the shape.
