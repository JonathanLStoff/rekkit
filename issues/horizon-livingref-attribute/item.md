---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: LivingRef::attribute_base returns None for a mod's own mob

Logged in the game for thaumrust_3:straw_golem and stone_golem (template minecraft:zombie, attributes declared in the entity type file): minecraft:max_health, movement_speed and armor all read None on the server, though /attribute get answers and set_attribute_base works for max_health. The cause inside Horizon was not traced; native_target_attribute reads through the attribute catalog by the mob's type id.
