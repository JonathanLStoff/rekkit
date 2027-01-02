---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: tooling-test-writers
---

# make e2e-mod DRY_RUN=1 does not check contract_b scenarios

The step count stayed at 6078 before and after adding 20 scenarios in contract_b, so a malformed step in writer B's files is only found after the merge.
