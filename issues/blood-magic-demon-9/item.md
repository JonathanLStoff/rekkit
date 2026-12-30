---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# blood_magic: demon mobs' live attributes

check-mods warns that demon mobs (at least the grunts, shade, elementals, small_earth_golem, winged_fire_demon) have no live attributes unless the hooks call declare_entity_attributes; the contracts now check speed as well as health.
