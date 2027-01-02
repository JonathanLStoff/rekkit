---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: gravity-gun-3-2
---

# horizon: teleport_to on a declared entity does nothing and returns true

place_teleport_in_level has an empty arm for Target::General (horizon-client/src/game/administration/commands/mod.rs), while entity_teleport_to returns true. /tp of such an entity probably does nothing either.
