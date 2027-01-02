---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: gravity-gun-3-2
closed: 2026-12-28
closed_by: conductor
---

# gravity_gun: item_model_property hook must answer gravity_gun:custom_model and gravity_gun:fancy_model

A search of the .rs files under mods/gravity_gun finds neither property name. The item definitions now depend on both; spec 'Held gun model choice' has the hook item_model_property answer them from the settings (custom_model false when customModel is 0; fancy_model false only when forceCustomModel is 1). Until it does, the held models are not chosen by the settings. Skip if a ticket already covers it.

## Resolution

### 2026-12-28T17:30:19Z · @conductor

Covered by the ticket for items-model-choice.
