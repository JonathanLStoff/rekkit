---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: tooling-test-writers
---

# e2e dry run does not check contract_b files

make e2e-mod DRY_RUN=1 plans only the .contract folder, so a second writer's malformed step is not found until after the merge.
