---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: tooling-test-writers
---

# tooling: make contract-check cannot check a writer's contract_b files

The ticket asks that the files follow contract-check, but the check reads only <id>.contract/, so writer B's files get no schema, level or covers check before the merge.
