---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: use one register signature across the glue roots

glue/entities uses register(r, ctx) while glue/blocks uses register(r) like the other mods. Both compile; pick one before the later tickets fill the modules, if a block module turns out to need the RegistrationContext.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.
