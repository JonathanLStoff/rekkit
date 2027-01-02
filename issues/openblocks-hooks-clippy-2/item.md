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

# openblocks: hooks clippy red in maps/projector_screen.rs lines 162 and 170

useless conversion to i32 with -D warnings; belongs to the maps group, seen while its agent was working.

## Comments

### 2026-12-30T23:55:03Z · @conductor

Sent to the projector agent, whose file it is; close when its clippy run is clean.

## Resolution

### 2026-12-31T00:39:35Z · @conductor

Fixed by the projector agent; the sprinkler agent's clippy run afterwards was clean on both crates.
