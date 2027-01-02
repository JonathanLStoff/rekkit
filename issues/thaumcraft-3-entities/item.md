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

# thaumrust_3 entities part: contracts for ids shared with items

The check wants tickets writing alumentum.json, flying_carpet.json and iron_golem_guardian.json before the ent-* tickets that cover those ids; the entity contracts are named <id>_entity.json. Either the check accepts that name or those tickets also go after it-contract-resources-a/-b, it-contract-misc-a/-b and it-contract-placers-b-a/-b.

## Resolution

### 2026-12-27T23:07:47Z · @conductor

Settled in the spec's linking pass, or decided in thaumcraft-3-1's notes.
