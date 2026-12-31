---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3
labels:
- horizon
- mod:thaumrust_3
---

# horizon: a mod's entity type has no minecraft:scale attribute

# horizon: a mod's entity type has no minecraft:scale attribute

`minecraft:scale` in a mod's `horizon/entity_type/<name>.json` is dropped without a warning, `set_attribute_base("minecraft:scale", ..)` returns false and `/attribute` answers that there is no such attribute (241c96ae1f61). The catalog has no defaults for a mod's type (`mobs/living_attributes.rs`, `write_generic_attribute`). The mod uses `entity_size` instead.
