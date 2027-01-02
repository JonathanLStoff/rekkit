---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: open-blocks
---

# Vanilla 1.7.10 NoiseGeneratorPerlin and world-seed element get(6) for the glider thermal

The thermal's noise is the vanilla perlin, which is not in the decompiled jar; the port uses its own two-octave noise until the vanilla algorithm and seed source are read. Affects which thermals appear, not a crash.
