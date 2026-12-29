---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-5
labels:
- key:content-recipes-orbs-b
- mod:blood_magic
- role:content-author
- step:5
- ticket
blocked_by: ['@blood-magic-scaffold', '@blood-magic-orb', '@blood-magic-contracts', '@blood-magic-contracts-2', '@blood-magic-contracts-7', '@blood-magic-contracts-8', '@blood-magic-contracts-11', '@blood-magic-contracts-12', '@blood-magic-contracts-3', '@blood-magic-contracts-4']
---

# blood_magic: Orb-aware recipes, levels 3 to 5

Orb-aware recipes for levels 3 (magician: blood runes 1 and 2, master ritual stone, elemental affinity, holding, forge, phantom bridge, magnetism, blood lamp, magician cores), 4 (master: blood rune 3 and 4, haste, whirlwind, suppression, severance, compression, power, cost and potency cores) and 5 (archmage: acceleration rune, energy bazooka, harvest sigil). Same file rules as levels 1 and 2 (ordered after them, separate file). Done: contract-check clean for each output; the orb scenarios at levels 3 and 5 pass.

Size: ~150k tokens.
Covers: blood_rune, elemental_inscription_tool_water, sigil_of_elemental_affinity, sigil_of_magnetism, sigil_of_the_blood_lamp, sigil_of_haste, sigil_of_the_whirlwind, sigil_of_supression, sigil_of_ender_severance, sigil_of_compression, energy_bazooka, harvest_goddess_sigil
Read first: spec Crafting table: orb-aware shaped (ShapedBloodOrbRecipe), Orbs (orbLevel)
Java: AlchemicalWizardry
Files: mods/blood_magic/content/data/recipes/orb_level_3_5.json
