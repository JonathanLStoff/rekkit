---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: thaumcraft-3-4
---

# thaumrust_3: flux_goo must use the state property layers=1..8

The spec says 1 to 8 layers (meta 0-7) but names no property. falling_flux_goo.json sets and reads thaumrust_3:flux_goo[layers=n]; the flux_goo contract, the other writer's scenarios and the builder must use the same name and range.
