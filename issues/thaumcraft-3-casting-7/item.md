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

# thaumrust_3: the casting wand must call glue::crucible_wand on a crucible (it-wand-service)

Nothing calls vis_cost and perform yet: until then no crucible scenario of research_progress can pass, and clippy reports the module as never used. Pay vis_cost with casting_wand::spend, then call perform. At cost 0 perform still has to be called: it spills the crucible.

## Resolution

### 2026-12-28T16:02:42Z · @conductor

In the ticket it-wand-service.
