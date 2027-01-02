---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: gravity-gun-3-2
---

# horizon: /execute in <level> run tp says it teleported a declared general entity but does not move it

teleport_general_tree_across takes self.dim for the entity's level, but execute in has already put the destination in place, so it returns Ok(false); the fallback place_teleport_in_level is a no-op for Target::General. It should look the entity up in the level that holds it (in_target_level), as teleport_lone_across does. teleport_command_target skips the teleport_command hook for the same reason. A /tp within one level does not move a declared entity either.
