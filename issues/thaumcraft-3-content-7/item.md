---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: content-gen lists tin_nugget, silver_nugget and lead_nugget without item data JSON

It asks for data/thaumrust_3/horizon/item/{tin,silver,lead}_nugget.json. Either write them or, if another mod's nuggets are used through c: tags, drop them from the contract.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
