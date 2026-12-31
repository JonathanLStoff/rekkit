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

# thaumrust_3: no recipe files for the three casting wands yet

No recipe/**/wand_of_the_*.json exists under content/data, and this ticket does not list any. src/research/book.rs names thaumrust_3:crafting/wand_of_the_apprentice, infusion/wands/wand_of_the_adept and infusion/wands/wand_of_the_thaumaturge, and the scenarios that craft an Apprentice wand need the first, with a result that starts at 0 vis (custom_data vis:0). Drop this if a recipe ticket already covers them.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-recipes-rest.
