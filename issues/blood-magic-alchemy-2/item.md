---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:alchemy-recipe-table
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-alchemy', '@blood-magic-potion', '@blood-magic-binding', '@blood-magic-reagents', '@blood-magic-scaffold', '@blood-magic-contracts-9', '@blood-magic-contracts-10']
---

# blood_magic: Alchemy recipe table: the 79 registerRecipe calls

Const table of every AlchemicalWizardry registerRecipe call in load (the four Java ranges given; the spec states 79 calls and gives only the counts for the spell plates and crystal: cracked_runic_plate 2, imbued_runic_plate 1, soul_runic_plate 1, complex_spell_crystal 1). Each row: inputs (item, meta, 32767 any), tier, LP, result (item, count), in Java order. Every item must be in features.json or the content lane; a missing one goes to follow_up. Done: the table holds all 79 rows (count against the Java), the alchemy_recipes L3 scenarios per tier pass. Done: make contract-check MOD=blood_magic clean for the covered ids; their L3 scenarios pass. Hooks check the blood_magic: namespace first. Also covers strengthened_catalyst, concentrated_catalyst.

Size: ~130k tokens.
Covers: alchemy_recipes, strengthened_catalyst, concentrated_catalyst
Read first: spec Blood Magic alchemy part (spec-writer pass, partial)
Java: AlchemicalWizardry:1150-1350, AlchemicalWizardry:1351-1550, AlchemicalWizardry:1551-1750, AlchemicalWizardry:1751-1978
Files: mods/blood_magic/src/alchemy/recipes.rs
