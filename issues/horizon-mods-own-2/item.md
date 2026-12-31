---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: ccsensors-3-code
---

# horizon: a mod's own screen that pauses single player, for ccrustsensors

Needed for: spec 2.11.1, the SensorNet screen pauses the game in single player. Missing: mod_screen_open never pauses, and no host method found by hook-find asks for it. Proposed: a pauses flag on mod_screen_open; the list must still be answered while paused. Workaround: the game runs on behind the screen.
