---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: ccsensors-2-scaffold
---

# ccrustsensors spec 4.3: a blank sensor card used in the air crashes the original

ItemComputerSensorCard#a calls getCardModule().isUsable() without the meta > 0 guard onItemUseFirst has, and the blank card's module is null (sensorCardData(int)), so it throws server-side. The spec says it only does nothing. The port must do nothing, which policy 24 (fix crashes) already asks; only the spec's note is missing.
