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

# soul_shards: correct the cage signal in block_entities

block_entities.md says the signal is only read on a neighbour's change; ItemShard line 65 reads it on filling too. cage-logic's fill(mob, special, tier) needs the signal as well, and cage-hooks' fill must read it.

## Comments

### 2026-12-28T15:25:51Z · @conductor

Applied to the ticket and part files by soul-shards-spec-5; fleet-tickets CHECK=1 is clean.
