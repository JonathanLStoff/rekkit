---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: gravity-gun-2-2
---

# horizon: a declared general entity's registered renderer is never called on a client

The horizon:general_entity spawn fills only remote.general_entities, while general_entity_geometry draws resident_entities.general.rows. The doc of register_entity_renderers says declared types are drawn. gravrust_gun shows its blocks with a block_display until then.
