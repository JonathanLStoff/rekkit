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

# contract-check: 8 problems in devnull and target (test-smith scope, not this bead's files) were printed on the run; the owner of those files should look at them

the owner scope reports scenarios that cannot fail; this bead did not write or open those files

## Resolution

### 2026-12-30T00:42:37Z · @conductor

They belong to devnull and target, whose tickets are handled by the settle round.
