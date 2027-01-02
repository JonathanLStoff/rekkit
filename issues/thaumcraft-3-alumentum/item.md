---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: alumentum, flying_carpet and iron_golem_guardian are both item and entity ids

Coverage is by id, so the entity tickets may hide a missing item ticket. Entity contracts are named <id>_entity.json to keep the item's file; confirm contract-check and contract-compare accept that.

## Resolution

### 2026-12-27T23:07:46Z · @conductor

Settled in the spec's linking pass, or decided in thaumcraft-3-1's notes.
