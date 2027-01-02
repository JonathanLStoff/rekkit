---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: a render state modifier for a declared general entity is left out as 'no entity type'

resolve_entity_renderers checks renderers against the general catalog but modifiers only against the entity type rows.
