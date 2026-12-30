---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: rekkit-core-3
labels:
- core
- for:balkons_weaponmod
---

# rekkit_core: XorShift64::unit() -> f64 (0 to below 1) and gaussian() -> f64

balkons_weaponmod and icbm each carry their own copy; mods/balkons_weaponmod/src/lib.rs `unit` and flight.rs `gaussian` can then go.
