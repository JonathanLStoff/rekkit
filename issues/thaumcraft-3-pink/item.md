---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: pink, cyan, gray, light gray and purple candle entries in e2e_actions.json are still marked draft

Their stage_3 entries in mods/thaumrust_3/tests/e2e_actions.json still have draft: true and target a bottom slab, where a candle cannot stand (BlockCandle#b_:41-43). They belong to another candle ticket, so I left them.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

Drafts: the scenarios in the contracts cover these; the generated e2e_actions entries are checked by the harness run of step 8.
