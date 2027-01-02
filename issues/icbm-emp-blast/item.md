---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: EMP blast ignores the tower radius (blasts/emp.rs RADIUS = 50 fixed; blast::start takes no radius)

ZhaPin.dianCiSignal/dianCiWave take banJing as the radius (TDianCiQi.java:114,118); the blast cannot take a radius, so every tower blasts 50 blocks.
