---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# horizon: no entity is-wet check (water plus rain) for Frost Bite

Only entity_is_in_water is exposed (horizon/crates/horizon-mod-vocab/src/host/entities.rs:658). If the Java af() is wet including rain, rain does not extinguish Frost Bite in the port.
