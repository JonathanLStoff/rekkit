---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-1
labels:
- contract
- mod:thaumrust_3
- spec-writer
- step:1
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: match the original: the outline (spec-writer)

Differs from the original (contract), for spec-writer:
- thaumrust_3:frost_shard: an item of the port with no contract entry (or no original)
- thaumrust_3:golem_dart: an item of the port with no contract entry (or no original)

Recheck: make contract-check MOD=thaumrust_3

## Resolution

### 2026-12-28T04:40:30Z · @conductor

The two port-only items (pictures of thrown types) are in the outline; the three structures the contracts already describe are out of its multiblocks list.
