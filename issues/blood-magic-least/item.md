---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# blood_magic: at least 20 of the 24 mobs (list cut at 20 lines) warned by check-mods: r.declare_entity_attributes never called

Java declares only max_health and movement_speed; values equal the entity_type files: speed 0.3, except bile 0.2, golem 0.4, ice 0.4; health = untamed values above. Attack damage is a constant in attackEntityAsMob, not an attribute: grunts 20, guardian grunts 25
