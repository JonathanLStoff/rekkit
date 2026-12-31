---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: ccsensors-3-code
---

# ccrustsensors: menu file of the remote sensor

content/data/ccsensors/horizon/menu/remote_sensor.json must hold {"slots": 2, "data_slots": 0}, as every other port with a block menu has; without it the screen scenarios cannot pass. The controller needs its own with 1 slot.
