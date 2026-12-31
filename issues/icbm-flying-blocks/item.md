---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: the flying block's impact check uses |speed| > 2 in the spec but the Java tests the speed without abs (EFeiBlock#g); confirm which the scenarios want

impact_damage follows the Java (w > 2.0 with no abs); the spec text says |motionX| > 2. A scenario with a negative speed decides which one is right.
