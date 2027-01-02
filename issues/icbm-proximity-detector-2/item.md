---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:contraption-detector-screen
- mod:icbm
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@icbm-proximity-detector']
---

# rustbm: Proximity detector screen (GUI id 4)

The screen for the detector: the seven text fields at their positions and lengths, the mode button (cycles All, Players, Mobs), the open and close packets, the field-to-tile update per key with its own try for each group, the 0..30 clamp, the status and power lines, and the refresh of unfocused fields each client tick. Done: contract-check is clean for proximity_detector's screen; its level 4 scenarios pass.

Size: ~100k tokens.
Covers: proximity_detector
Read first: spec Contraption: Proximity detector screen
Java: GYinGanQi#A_, GYinGanQi#a, GYinGanQi#drawForegroundLayer, GYinGanQi#c
Files: mods/icbm/hooks/src/glue/detector.rs
