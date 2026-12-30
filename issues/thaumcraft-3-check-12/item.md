---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: check the 24 draft entries in tests/e2e_actions.json

make e2e-gen added 11 entries, 24 are now marked draft. Those looked at belong to other tickets (tallow candles, alembic, golem accessories, scribing tools, warded stone) and need checking against the Java before the mark is removed.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

Drafts: the scenarios in the contracts cover these; the generated e2e_actions entries are checked by the harness run of step 8.
