---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: tooling-test-writers
---

# Dry run does not validate contract_b files

make e2e-mod DRY_RUN=1 gave 76096 steps with and without the six new files, so a malformed step in contract_b is not found until the merge.
