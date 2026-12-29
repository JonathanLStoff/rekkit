---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: gravity-gun
labels:
- horizon
- mod:gravrust_gun
---

# horizon: collision flags missing on boats and minecarts

entity_horizontal_collision and entity_vertical_collision return None for entities that are not living, so a thrown boat or minecart that hits a wall or ceiling stays on gravrust_gun's thrown list until it touches the ground, and may hurt whoever it meets on the way down. The original leaves the list on any collision (TickHandlerServer line 183). Our own block entity tracks its collisions itself.
