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

# openblocks builder_guide contract: 'its cubes always' does not test the cubes

It passed with no cube drawn. It needs two pictures of an unpowered builder guide some ticks apart, compared inside the block's region.

## Resolution

### 2026-12-30T13:29:27Z · @conductor

New scenario from below: the cubes move between two pictures; passes in gu6 and gu7, both pictures looked at.
