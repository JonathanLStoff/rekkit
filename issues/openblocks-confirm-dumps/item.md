---
created: 2026-12-30
updated: 2026-12-30
type: feature
status: done
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks: confirm that dumps above 2048 are deleted

The original keeps every file. The limit is my own decision, so that the maps keep room for their files; it deletes saved inventories, so a person should confirm or change it (KEPT in src/death/store.rs).

## Resolution

### 2026-12-30T18:18:11Z · @conductor

User's decision of 2026-12-30: keep the newest 2048, delete older ones. Written into the outline.
