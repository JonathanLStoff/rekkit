---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: a general entity cannot be moved within its level

EntityRef::teleport_to and move_by do nothing for Target::General yet answer true (place_teleport_in_level), entity_move_self refuses it (move_unridden_entity), and its velocity is never applied. Any mod entity from declare_general_entity stays where it spawned.
