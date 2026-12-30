---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: declare the live attributes of all 24 mobs

check-mods warns for every entity_type file and hooks/src has no declare_entity_attributes call: the mobs have no live attributes and log an error each tick
