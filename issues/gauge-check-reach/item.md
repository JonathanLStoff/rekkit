---
created: 2026-12-26
updated: 2026-12-26
type: task
status: open
priority: normal
epic: rekkit-core
labels:
- mod:rekkit_core
- step:8
---

# gui-gauges: read computed gauge calls and every archive of a mod

`scripts/gui_gauges.py` reads literal draw calls from one archive a mod. It lists what it cannot read as `look`. It reads no gauge at all of thermal_rustpansion and applied_energistics (they draw through element classes), and only redpowermechanical of RedPower's archives. Until then those are covered by the live `gauge` proof alone.
