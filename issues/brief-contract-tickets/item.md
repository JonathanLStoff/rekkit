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

# Brief for contract tickets lacks the contract format and the Java source

make fleet-task for thaumcraft-3-golem-12 printed neither the contract format nor ItemGolemCore and the Config recipes, though the role file says it does. They had to be fetched by hand, which cost many turns. java-show also needs DIR=assets/decompiled/Thaumcraft, which the brief does not say.

## Resolution

### 2026-12-28T03:15:22Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
