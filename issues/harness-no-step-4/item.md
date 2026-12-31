---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# harness: no step places a block against a chosen face (four directions) and no way to check the orientation state of the rope

the four-direction placement attribute needs a scenario per side; the state name for FOUR_DIRECTIONS is not read by any step

## Resolution

### 2026-12-30T00:42:38Z · @conductor

Exists: look, then use with a "face" (used by buildrust's contract), and expect_block reads the facing.
