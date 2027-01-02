---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: a declared general entity can be neither teleported nor turned

EntityRef teleport_to returns true and does nothing (place_teleport_in_level: Target::General => {}), entity_set_rotation and entity_set_no_physics return false for it. The hang glider has to be pushed, and respawned to turn.
