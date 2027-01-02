---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: feed the game's recipes into aspects::derive and use it for look-ups

derive.rs is pure logic and has no caller. Someone has to turn RecipeBook's crucible, arcane and infusion recipes (InfusionForm::ShapelessWithTags as Kind::InfusionWithTags) and the game's crafting recipes (no smelting) into derive::Recipes, implement derive::Game (tags, container item), and look items up through ItemAspects. The derived_aspects scenarios need it.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of the ticket o3-derive-glue.
