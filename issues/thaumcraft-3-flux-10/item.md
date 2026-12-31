---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the flux goo block must call drop_goo on its tick

glue/blocks/flux_goo.rs has only an empty register. The block has to tick 5 ticks after it is set or changes and call falling_goo::drop_goo over a cell that can_fall_into allows (BlockFluxGoo#tryToFall:138-159). All but one of the falling goo scenarios need it.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket bl-flux-goo (its text names this issue).
