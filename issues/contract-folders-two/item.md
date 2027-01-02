---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# contract folders: two devnull contract files exist (contract and contract_b); the check merges both, and one placeholder scenario is reported for the other

one item should have one contract owner per file to avoid double-counted scenarios

## Resolution

### 2026-12-30T00:42:39Z · @conductor

That is the design: two writers, one folder each, compared and merged in this step.
