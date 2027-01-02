---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: gravity-gun-2-2
---

# horizon: level_entities_in on a client leaves out declared general entities

client_entities_in walks the resident lists, which hold no row for an entity that came by horizon:general_entity; the doc promises the entities the server tracks to the client.
