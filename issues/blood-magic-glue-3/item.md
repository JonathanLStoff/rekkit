---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: glue must build bound_orb for the comparator from the altar slot 0 orb

comparator::level takes (tier, &Binding) read from slot 0; the engine glue that reads the altar inventory and calls level and RS_POWER_OUTPUT is not in this bead.
