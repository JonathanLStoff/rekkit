---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
labels: [tooling]
closed: 2026-12-28
closed_by: conductor
---

# test-gaps: a mod without blocks can never pass

scripts/qa/test_gaps.py exits 2 with "no contract to read" for a mod without blocks (gravity_gun: 25 contracts, two items, no blocks), because it looks only at the blocks list. Its help says 2 is never a pass, so step 2 of an item-only mod can never pass this check. Proposed: when the outline (features.json) lists no blocks either, say "no blocks: nothing to prove" and exit 0; when the outline lists blocks and the contract has none, keep exit 2.

## Resolution

### 2026-12-28T17:11:19Z · @conductor

Fixed on chore/port-tooling: a mod whose outline lists no blocks passes; without an outline or a contract it still exits 2.
