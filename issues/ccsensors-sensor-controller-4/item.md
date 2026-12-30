---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: ccsensors-2-scaffold
---

# ccrustsensors: sensor_controller contract looks for ccSensors/console at the root

Its scenario 'lends the computer its programs, help and sensors APIs, read only (4)' asks fs.exists("ccSensors/console"), which is false while ComputerCraft lends only under rom/. The file is not this ticket's.
