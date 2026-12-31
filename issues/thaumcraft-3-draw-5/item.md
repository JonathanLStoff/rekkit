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

# thaumrust_3: draw the wisp's bolt from net_effects::take_zaps

The zap message arrives and its end points are queued, but nothing draws them, so a wisp's zap is invisible. The bolt drawing (wand-2, wisp tickets) must call glue::net_effects::take_zaps() once a client tick and draw a type 0 bolt for each Zap { from, to } (ClientProxy#bolt: speed 4, multiplier 0.4).

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of the ticket ent-wisp.
