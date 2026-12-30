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

# tooling: fleet-task brief leaves out the contract format for contract_b tickets

The brief should carry the contract format for a ticket that writes one; this one had none, and it also missed an outline attribute of the alembic ('can only be placed beside a crucible').

## Resolution

### 2026-12-28T03:15:23Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
