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

# harness: `screen` times out after 60 s in runs without drawing

Seen with this station (decs2), and earlier in other agents' runs with a plain chest and the projector: the game still answers `quit` at once. Such a scenario ends the whole run.

## Resolution

### 2026-12-30T09:25:26Z · @conductor

Same as harness-screen-hangs: written on the steps page, and try.py says which scenarios were not played.
