---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: gravity-gun-3-2
---

# horizon: a declared general entity loses its attachments after a teleport to another level

teleport_general_tree_across leaves the id in the source level's persist.uuids; that level's next prune_entity_attachments finds it not alive there and removes the attachments, which are stored by id for all levels. Seen in target/hand9.log: whole after the command, gone after one tick.
