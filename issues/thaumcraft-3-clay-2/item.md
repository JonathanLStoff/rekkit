---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: clay and stone golems wait for the next look after a walk ends

Their goals pass at_once = false to errand::GoTo, which keeps what supply.rs and provide.rs did before: after arriving they wait up to 5 ticks for the next look and may turn home meanwhile. The tallow golem looks at once. Not changed, as the ticket allows no behaviour changes; passing true in supply.rs and provide.rs go() would do it. Check against the original's Java first, which I did not read for this.

## Resolution

### 2026-12-28T20:24:19Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the hooks tests pass; clay and stone golems in tc3-golem-loose-2.
