---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: alchemy recipe registry builds recipe::Recipe::new

recipes.rs must register every registerRecipe call from alchemy.json alchemy_recipes using Recipe::new(output, amount_needed, tier, inputs), so find() has data to match.
