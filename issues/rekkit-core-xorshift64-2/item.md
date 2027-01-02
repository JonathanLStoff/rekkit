---
created: 2026-12-29
updated: 2026-12-30
type: feature
status: done
priority: normal
epic: rekkit-core-3
labels:
- core
- for:balkons_weaponmod
closed: 2026-12-30
closed_by: conductor
---

# rekkit_core: XorShift64::unit() -> f64 (0 to below 1) and gaussian() -> f64

ferris_weaponry and rustbm each carry their own copy; mods/balkons_weaponmod/src/lib.rs `unit` and flight.rs `gaussian` can then go.

## Resolution

### 2026-12-30T08:23:40Z · @conductor

Already there: XorShift64::unit() -> f64 in 0..1 and gaussian() -> f64 exist in crates/rekkit_core/src/lib.rs (seen 12-30).
