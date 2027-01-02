---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# horizon: a declared general entity's renderer is not asked on a connected client

general_entity_geometry draws only resident rows; a remote client keeps these entities in remote.general_entities, so a registered renderer never draws.

## Resolution

### 2026-12-31T03:16:18Z · @conductor

The same gap as horizon-no-renderer; one ticket is enough.
