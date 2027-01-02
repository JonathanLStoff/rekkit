---
created: 2026-12-30
updated: 2026-12-30
type: feature
status: done
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# Read run cc3h: older crane scenarios on the build with the drawing

Regression check after the change of magnet.rs and carried.rs; the run ended, its result was not read.

## Resolution

### 2026-12-31T03:54:33Z · @conductor

Read: 47 of 77 were played, 9 failed; 3 were the egg's (not in that build). The crane's four failed because of the tests (line left long, a wild pig measured); corrected in 56da0e608. Every older crane scenario passed in cc3h, cy3, cy4, cy5, cy6 or cy7.
