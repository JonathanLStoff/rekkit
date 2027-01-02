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

# openblocks maps: clippy complains about src/maps/projector.rs:101

deref on an immutable reference, seen in the last clippy run.

## Resolution

### 2026-12-30T23:29:50Z · @conductor

The agent's last clippy run of the domain crate and the hooks was clean.
