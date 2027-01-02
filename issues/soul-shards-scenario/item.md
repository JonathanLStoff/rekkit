---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-3-2
closed: 2026-12-28
closed_by: conductor
---

# soul_shards: scenario 'piston does not move the soul crystal [b]' is a placeholder

contract-check, for the test-smith: nothing the scenario reads can change when the block works, so it proves nothing.

## Resolution

### 2026-12-28T17:54:09Z · @conductor

Fixed by soul-shards-piston: the scenario now proves the crystal blocks a powered piston; contract-check is clean.
