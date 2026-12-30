---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: rekkit-core-3
labels:
- core
- for:oxidized_shards
---

# rekkit_core: XorShift64 needs a next_f64 in 0..1

The cage's positions and yaw need Java's nextDouble/nextFloat; core only has next_u64, one_in and chance_percent, so mods/oxidized_shards/src/cage.rs has its own private `unit` helper. Not blocking.
