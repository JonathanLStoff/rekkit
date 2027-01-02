---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# ritual_harvest outline: there is no cap of 100 blocks per run

RitualEffectHarvest:49-57 harvests every ripe crop in range; only the LP charge is capped at 100 blocks. Outline attribute 'harvests up to 100 blocks per run' is wrong; the scenario demands the Java.
