---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: attribute_base is None for a mod's own mob

As the ticket and the golem code say, living.attribute_base gives None for a mod's own mob although set_attribute_base works, so hooks cannot tell whether a write is needed and the giant writes scale and damage each tick. Not reproduced here. attribute_modifiers looks up the same catalog by entity type, so it may be None too; then rage() sees a weapon of 0 and an armed giant's weapon damage would not grow with its anger (EntityGiantBrainyZombie:44).
