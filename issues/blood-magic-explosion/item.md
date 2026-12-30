---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: explosion_resistance of the other blocks is the raw setResistance value

In 1.7.10 the effective resistance is raw * 0.6 and the engine takes the effective value. The 61 blocks still at 5.0 should be 3.0, demon_portal 10000 -> 6000, incense_crucible 1.5 -> check: setResistance(1.5) is called after setHardness(2) and wins, so 0.9.
