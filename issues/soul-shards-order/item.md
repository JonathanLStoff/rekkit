---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards
closed: 2026-12-28
closed_by: conductor
---

# soul_shards: order the block entity tickets after the scaffold and the blocks' content

block_entities-forge-logic, -forge-recipes, -cage-rules and -cage-logic need the scaffold; -forge-hooks, -cage-hooks and -crystal-look also need the three blocks' content. Those tickets do not exist yet, so 'after' does not name them.

## Comments

### 2026-12-28T15:25:56Z · @conductor

Applied to the ticket and part files by soul-shards-spec-5; fleet-tickets CHECK=1 is clean.
