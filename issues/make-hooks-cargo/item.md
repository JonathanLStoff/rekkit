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

# make hooks-cargo CMD=fmt formats the copy, not the mod's files

It reported success, but mods/soul_shards/hooks/src was unchanged and agent-gate then failed on formatting; running rustfmt on the file itself fixed it.

## Resolution

### 2026-12-28T18:59:28Z · @conductor

Fixed on chore/port-tooling (b68382a4).
