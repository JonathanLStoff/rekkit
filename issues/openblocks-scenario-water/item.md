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

# openblocks: the scenario "water washes a rope ladder away and it drops" is unsteady

Failed once among 12 (no item found within 6 blocks), passed alone right after with the same build.

## Resolution

### 2026-12-30T12:24:51Z · @conductor

The item always drops (5 of 5 measured, run qq1); the water carried it off the edge of the test platform. The cell is now walled in; passes in rl3 and rl4.
