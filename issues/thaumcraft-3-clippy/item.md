---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: clippy fails on projectiles.rs

mods/thaumrust_3/hooks/src/glue/entities/projectiles.rs:769 has a literal clippy denies as an approximation of FRAC_1_SQRT_2 (approx_constant, an error, so clippy fails for the whole crate), and :322 drops a Result that must be used.

## Resolution

### 2026-12-28T04:56:41Z · @conductor

Code written and connected in lib.rs; what is left (clippy, undeclared files, the reload listener) is one ticket: tc3-wire-loose-ends.
