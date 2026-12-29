---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:spells-blocks-enhancement
- mod:blood_magic
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@blood-magic-spell-3', '@blood-magic-spell', '@blood-magic-contracts-5', '@blood-magic-contracts-6']
---

# blood_magic: Spell enhancement blocks: 15 blocks, registration and models

Blocks: shape, facing and face sprites from the contract; the spell blocks are BlockOrientable (facing is the output side). Register each id in glue/spell.rs with the blood_magic: namespace; one model file per family. Meta 0-4 power (empowerer tiers unstable, standard, reinforced, imbued, demonic), 5-9 cost (dampener), 10-14 potency (augmentor); any other meta gives cost. Limits 1 to 5 by tier order. Above the limit the block does nothing (doBadStuff is empty). Done: make contract-check MOD=blood_magic clean for the 15 ids; L1 and L3 scenarios (each tier's limit, each kind) pass. Hooks check the blood_magic: namespace first. Contract ids follow planning/mods/blood_magic.contract*/.

Size: ~120k tokens.
Covers: unstable_spell_empowerer, standard_spell_empowerer, reinforced_spell_empowerer, imbued_spell_empowerer, demonic_spell_empowerer, unstable_spell_dampener, standard_spell_dampener, reinforced_spell_dampener, imbued_spell_dampener, demonic_spell_dampener, unstable_spell_augmentor, standard_spell_augmentor, reinforced_spell_augmentor, imbued_spell_augmentor, demonic_spell_augmentor
Read first: spec Chain (tile entities, common/tileEntity TESpell*), Table block meta (common/tileEntity TESpell*Block getters, meta read from the world)
Java: TESpellEnhancementBlock#getSpellEnhancement, TESpellEnhancementBlock#getLimit, TESpellEnhancementBlock#enhancementType, TESpellEnhancementBlock#getResourceLocationForMeta
Files: mods/blood_magic/hooks/src/glue/spell.rs, mods/blood_magic/content/assets/blood_magic/models/block/spell_enhancement.json
