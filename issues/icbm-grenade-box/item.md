---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: grenade box push-out not modelled

EShouLiuDan.java:154 pushOutOfBlocks(x, mid y, z) keeps the 0.25 box out of blocks; grenade.rs approximates with one ray per axis from the centre. Check the contract's L3 bounce scenario in the glue.
