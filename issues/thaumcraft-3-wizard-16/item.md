---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: the wizard never restocks his trades

He has no work block (hooks/src/glue/worldgen/villager.rs:42-53) and the engine restocks only at a villager's own job site, so each offer is sold out for good after 7 uses. The original relies on the vanilla 1.4.7 villager, which refills from memory only: confirm that before choosing how.

## Resolution

### 2026-12-29T08:22:55Z · @conductor

Taken up in a tc3-fix-* or tc3-recheck-* ticket.
