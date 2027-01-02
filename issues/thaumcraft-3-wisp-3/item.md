---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: wisp drops wispy essence of its own aspect (native code)

No loot table exists for the wisp. EntityWisp#a:219-225 drops 1 + nextInt(looting + 1) / 2 essence with the wisp's type as its aspect, rerolling an unknown type. The aspect is state of the living wisp, and src has no wisp entity code yet, so a static table would give essence without the right aspect and fail the contract's 'of their own aspect' scenarios.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

In the ticket ent-wisp.
