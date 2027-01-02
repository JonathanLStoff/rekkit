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

# Fleet brief shows a contract B writer the other copy's scenario titles

make fleet-task for a contract_b ticket prints '20 scenario(s) already in the contract for these' with every title from thaumrust_3.contract/, which weakens the two writers' independence. It also leaves out the contract format, which had to be fetched with make contract-check SCHEMA=1.

## Resolution

### 2026-12-28T03:15:22Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
