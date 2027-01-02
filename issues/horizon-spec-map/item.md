---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: downright-abject-wax
---

# horizon or spec map: map_trees.md farm line refs are stale

map_trees.md cites forustry/farming/gadgets/TileFarmPlain.java:43-867 and TileControl.java:12-84; NEW has farming/tiles/TileFarmPlain.java:6-21 and TileFarmControl.java:12-41, and EnumFarmBlockTexture at farming/render/EnumFarmBlockTexture.java:15-108 (line refs there are right). Correct the map before the other farm slices use it.
