---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: detector::tick zeroes all joules at each check (detector.rs line 165), while the spec says 8 W per check

Only a question of the Java: if the original takes 8 J per check, the mod drains everything. Needs the Java for the detector's energy use (TileEntityProximityDetector) before changing it.
