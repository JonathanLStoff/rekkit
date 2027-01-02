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

# thaumrust_3: check the draft entries in tests/e2e_actions.json

12 entries are still marked draft (tallow candles, arcane alembic, golem accessories, the hopper neighbours of research_table and infusion_altar); they come from other contracts than research.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

Drafts: the scenarios in the contracts cover these; the generated e2e_actions entries are checked by the harness run of step 8.
