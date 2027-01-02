---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: chunk generation asks for native entity parts off the game thread

vanillagen/structure_mobs.rs (spawn_generated) calls Mob::new on a worker thread, and Mob::new asks entity_parts() before it looks at the mob's type, so any mod with an entity_part can log 'Native entity parts asked off a game thread' for a mob that is only saved into the chunk. It fails the harness and the mod cannot avoid it. Skip the parts for these throwaway mobs, or do not warn for them. From reading the source, not reproduced.
