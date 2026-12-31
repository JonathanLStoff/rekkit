---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# fleet-task: include the contract format in test-writer briefs

This brief left out the contract format and the harness step list although the ticket writes contract files, and expect_photo is not in planning/harness.md's step table.

## Resolution

### 2026-12-28T03:15:22Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
