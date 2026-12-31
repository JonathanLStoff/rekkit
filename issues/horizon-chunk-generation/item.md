---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: chunk generation warns 'Native entity parts asked off a game thread' for every mod with an entity part

vanillagen/structure_mobs.rs builds a temporary mob on a worker thread only to save it as NBT, through Mob::new, whose part_goals::attach calls entity_parts() and logs the warning, even for vanilla types with no part. It should build that mob without mod parts (Mob::remote_with_random does), or look at the type before warning. Until then the harness needs a person to decide whether this line may be allowed: the mod cannot prevent it.
