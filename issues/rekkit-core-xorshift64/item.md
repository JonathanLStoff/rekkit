---
created: 2026-12-28
updated: 2026-12-30
type: feature
status: done
priority: normal
epic: rekkit-core-3
labels:
- core
- for:oxidized_shards
closed: 2026-12-30
closed_by: conductor
---

# rekkit_core: XorShift64 needs a next_f64 in 0..1

The cage's positions and yaw need Java's nextDouble/nextFloat; core only has next_u64, one_in and chance_percent, so mods/oxidized_shards/src/cage.rs has its own private `unit` helper. Not blocking.

## Resolution

### 2026-12-30T08:23:40Z · @conductor

Already there: XorShift64::unit() -> f64 in 0..1 (crates/rekkit_core/src/lib.rs, seen 12-30) is the asked next_f64.
