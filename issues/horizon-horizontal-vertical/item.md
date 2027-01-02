---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: gravity-gun-3-2
---

# horizon: horizontal and vertical collision of entities that are not living

entity_horizontal_collision and entity_vertical_collision are documented for living entities only. A thrown minecart, boat or item that hits a wall or ceiling therefore stays on the thrown list until it is on the ground, and takes its landing damage then, from its later speed. In the original (TickHandlerServer:183) any collision ends the flight.
