---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: ritual diviner places stones without a may_change check

place_stone in hooks/src/glue/ritual_tools.rs (use_on and inventory_tick) sets blocks without sigil::may_change, so it can build in protected areas; outside this bead.
