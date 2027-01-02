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

# thaumrust_3: show the golem's healing flash

EntityGolemBase#c:136 sends entity event 5 and #a(byte):497 sets healing = 5 for the renderer on each heal; body.rs heals without telling the client.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket ent-golem-render (its text names this issue).
