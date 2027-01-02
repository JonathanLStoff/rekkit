---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-5
closed: 2026-12-28
closed_by: conductor
---

# soul_crystal: scenario 'piston does not move the soul crystal [b]' is a placeholder

make check-mods MOD=soul_shards COMPLETE=1 fails on it (test-smith): nothing it reads can change when the block works, so it proves nothing.

## Resolution

### 2026-12-28T17:41:30Z · @conductor

Covered: the new test-smith ticket for the piston scenario; block_entities-crystal-look and blocks-crystal-item draw the crystal.
