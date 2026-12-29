---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:spells-cores-a
- mod:blood_magic
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@blood-magic-spell', '@blood-magic-contracts-7', '@blood-magic-contracts-8']
---

# blood_magic: Spell crafting parts A: paradigm cores, plate, cables, braces

Plain crafting items (outline has no Java class for them; the spec has no section: find each registration in ModItems (ranges of 97-464) and the item's use in the spell chain, or report it as a follow_up). Model: one shared model file per group, one texture per item. Recipes are the content lane's. Paradigm cores (projectile, self, melee, tool) pick the paradigm the crystal carries; paradigm plate and the input and output cables carry the chain; braces, empty core, quartz rod and magicales cable are the build materials. Done: make contract-check MOD=blood_magic clean for these 14 items; L1 and L3 scenarios pass. Hooks check the blood_magic: namespace first. Contract ids follow planning/mods/blood_magic.contract*/.

Size: ~110k tokens.
Covers: projectile_core, self_core, melee_core, tool_core, paradigm_plate, input_spell_cable, output_spell_cable, empty_core, wooden_brace, stone_brace, obsidian_brace, living_brace, quartz_rod, magicales_cable
Read first: spec Complex spells (common/spell/complex, api/spell), Cores and plates
Files: mods/blood_magic/src/spell/core.rs, mods/blood_magic/hooks/src/glue/spell_items.rs, mods/blood_magic/content/assets/blood_magic/models/item/spell_core.json
