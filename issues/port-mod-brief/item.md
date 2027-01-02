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

# port-mod brief: fleet-task leaves out the contract format for a test-writer ticket on features

The role file says the brief has the contract format; this one had neither it nor the Java of the recipes, containers and GUI, which cost many extra reads.

## Resolution

### 2026-12-28T03:15:23Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
