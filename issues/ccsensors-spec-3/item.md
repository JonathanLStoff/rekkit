---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: ccsensors-3-code
---

# ccrustsensors spec 3.2: a remote sensor refuses a blank transmitter card on a click

BlockSensor lines 119 and 128 need damage above 0; the table in 3.2 still says the blank card joins channel 0
