---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: gravity-gun-3-2
---

# horizon: teleport_to_level of a declared entity loses its attachments

teleport_general_tree_across (entities/general.rs) does not move the id's persist.uuids entry; the source level's prune_entity_attachments then removes entity_attachments for that id. Read from code, not reproduced.
