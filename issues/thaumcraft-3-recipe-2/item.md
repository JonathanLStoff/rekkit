---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: recipe tickets must name their files as research/book.rs does

The book finds a recipe by id, and recipe_ids in mods/thaumrust_3/src/research/book.rs fixes those ids. Most are the ticket's folder and the result item. The ones a recipe ticket would not guess: crafting/scribing_tools_from_glass_bottle and _from_glass_phial; crafting/research_notes; arcane/blocks/arcane_wood_block_from_planks and _from_greatwood_log; infusion/golems/<golem>_<basic|speed|intelligence|perception|strength> (tallow has no intelligence, straw no strength; the advanced ones have no suffix); infusion/blocks/arcane_door. Affects it-recipes-*, o3-recipes-blocks-a, o3-recipes-blocks-b and o3-recipes-bore.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-recipes-rest.
