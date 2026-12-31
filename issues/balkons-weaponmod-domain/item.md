---
created: 2026-12-30
updated: 2026-12-30
type: feature
status: open
priority: normal
epic: balkons-weaponmod-3-2
---

# ferris_weaponry domain: a function for the smoke point of lit dynamite in the hand

Wanted in src/draw.rs: pub fn hand_smoke(eye: V3, (yaw, pitch): (f64, f64)) -> V3 = eye + look(yaw + 23, pitch), without the 0.1 drop that weapons::ahead has. Meanwhile items/dynamite.rs has the 23 degrees and the sum itself (smoke, TIP_ANGLE).
