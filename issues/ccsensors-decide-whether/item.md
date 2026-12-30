---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: ccsensors-3-code
---

# ccrustsensors: decide whether the sensor icon keeps the original's off-centre shift

SensorRenderer translates z by -0.09375, not -0.5; spec 3.1 only records the 4/3 scale
