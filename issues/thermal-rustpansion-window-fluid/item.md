---
created: 2026-12-29
updated: 2026-12-29
type: task
status: open
priority: normal
epic: thermal-expansion
labels:
- mod:thermal_rustpansion
- role:hook-engineer
- follow-up
---

# thermal_rustpansion: crucible and transposer windows draw the real fluid

## Description

From thermal-rustpansion-assets-2: no hook draws the fluid behind the active magma crucible and fluid transposer windows, so the redrawn face textures paint a fixed fluid (molten metal, blue). The original shows the fluid actually being made or moved. Draw the tank's fluid behind the window (block entity data -> face tint or model layer); if the engine cannot tint a face from block entity data, that gap is already in planning/horizon-gaps.md (forestry-p5-bees2).
