---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:spells-blocks-modifier-effect
- mod:blood_magic
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@blood-magic-paradigm', '@blood-magic-spell', '@blood-magic-contracts-5', '@blood-magic-contracts-6']
---

# blood_magic: Spell modifier and effect blocks: registration and models

Blocks: shape, facing and face sprites from the contract; the spell blocks are BlockOrientable (facing is the output side). Register each id in glue/spell.rs with the blood_magic: namespace; one model file per family. Modifier meta 0 default, 1 offensive, 2 defensive, 3 environmental (other gives default). Effect meta 0 Crucible of Fire, 1 Ice Maker, 2 Wind Generator, 3 Earth Former (other gives fire); each use makes a new SpellEffect of that type. Done: make contract-check MOD=blood_magic clean for these eight ids; their L1 and L3 scenarios pass. Hooks check the blood_magic: namespace first. Contract ids follow planning/mods/blood_magic.contract*/.

Size: ~110k tokens.
Covers: default_spell_modifier, offensive_spell_modifier, defensive_spell_modifier, environmental_spell_modifier, crucible_of_fire, ice_maker, wind_generator, earth_former
Read first: spec Chain (tile entities, common/tileEntity TESpell*), Table block meta (common/tileEntity TESpell*Block getters, meta read from the world)
Java: TESpellModifierBlock#getSpellModifier, TESpellEffectBlock#getSpellEffect, TESpellModifierBlock#getResourceLocationForMeta, TESpellEffectBlock#getResourceLocationForMeta
Files: mods/blood_magic/hooks/src/glue/spell.rs, mods/blood_magic/content/assets/blood_magic/models/block/spell_modifier.json, mods/blood_magic/content/assets/blood_magic/models/block/spell_effect.json
