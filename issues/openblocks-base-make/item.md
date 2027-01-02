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

# openblocks base: make tomfoolery.weAreSeriousPeople Live, so that scenarios can test the brick key

src/base/config.rs has it as Restart with the default true, so in a test game the key never does anything and brick_key and brick_manager cannot have a passing scenario. Four other keys are Live for the same reason.

## Resolution

### 2026-12-30T22:05:47Z · @conductor

weAreSeriousPeople is a Live setting in base/config.rs.
