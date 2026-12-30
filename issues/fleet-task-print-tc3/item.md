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

# fleet-task: print the contract format in briefs whose contract files are under contract_b

This brief said to work from it alone but held neither the contract format nor the scenario steps, so they had to be read from contract-check SCHEMA=1 and planning/harness.md.

## Resolution

### 2026-12-28T03:15:22Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
