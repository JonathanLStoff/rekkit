---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: flux events must call wisp::spawn_wisp

glue/flux_events.rs (not this ticket's file) does nothing for Action::Wisp(_) (lines 195 and 368), so no wisp appears from flux. glue::entities::mobs::wisp::spawn_wisp(host, level, aspect, at) is ready and has no caller.

## Resolution

### 2026-12-28T16:02:42Z · @conductor

In the ticket o2-flux-mobs.
