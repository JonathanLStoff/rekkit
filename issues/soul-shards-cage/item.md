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

# soul_shards: cage fill() must read the redstone signal at once

ItemShard sets te.signal when it fills the cage; block_entities-cage-hooks describes the signal as read only on a neighbour's change, so a tier 5 cage filled beside a lit torch would spawn.

## Comments

### 2026-12-28T15:25:48Z · @conductor

Applied to the ticket and part files by soul-shards-spec-5; fleet-tickets CHECK=1 is clean.
