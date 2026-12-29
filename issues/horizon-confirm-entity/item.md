---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# horizon: confirm entity fire and water accessors for Frost Bite

The port reads fire_ticks and extinguish_fire from the mod API to stand in for af() and B(). Whether these match isBurning and extinguish in the engine has not been proven in game.
