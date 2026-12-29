---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# horizon: fluid density and viscosity are not declared in data/<id>/horizon/fluid

LifeEssence.java sets density 2000 and viscosity 2000 in its constructor; the fluid schema (WorldFluid, FluidLook in horizon-mod-package content.rs) has only tick_delay, drop_off, slope_find_distance, light_level, tint, sprite. Their flow and fill speed cannot be matched.
