---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: gravity-gun-3-2
---

# horizon: entity render-state modifiers are left out for entity types a mod declares

The game logs 'an entity render-state modifier is registered for gravrust_gun:block, which is no entity type; it is left out': only types in entity-types.json are resolved. The gun now reads the entities each client tick instead, so a new one is not drawn until the next tick.
