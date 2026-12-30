---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: gravity-gun-4
---

# horizon: no collision flags for entities that are not living

entity.horizontal_collision and vertical_collision answer only for living things. A thrown boat or minecart that hits a wall or ceiling therefore stays on the gravity gun's thrown list until it is on the ground, while the original takes it off on any collision (TickHandlerServer#playerTick line 183). The mod's own gravity_gun:block keeps the flag itself; vanilla entities need it from the engine.
