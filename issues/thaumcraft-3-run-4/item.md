---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: run the due flux event from level_tick_post

glue::aura::tick returns the event as Ticked.event, but lib.rs drops it until glue/flux_events.rs exists. It must act on it and call glue::aura::pay only if the event worked. The L4 flux scenarios depend on it.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket o2-flux-mobs (its text names this issue).
