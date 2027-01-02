---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: thaumcraft-3-4
---

# No scenario for markers beside a furnace, a jar or water

TileMarker#getAdjacentContainers:72-88 accepts class anr (to be confirmed as the furnace) only above or below the marker, and #getAdjacentJars and #getAdjacentWater mark jars and water for the tallow golem. The outline has only the container attribute, so the marker subsystem or the golem tickets should test these.
