---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: gravity-gun
---

# horizon: a declared general entity does not travel through portals

The portal sweeps skip GeneralRow (no portal_size), so entity_travel_to_dimension is never asked and entity_set_portal_cooldown returns false. A gravrust_gun:block therefore passes through a portal or lands beside it instead of travelling. Read in the code at 241c96ae1f.
