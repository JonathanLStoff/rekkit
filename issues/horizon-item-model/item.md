---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: item model condition minecraft:component does not support the custom_data predicate

component_predicate::matches returns None for every predicate except enchantments and stored_enchantments, so a model cannot test custom_data.core directly and the port needs the extra custom_model_data.
