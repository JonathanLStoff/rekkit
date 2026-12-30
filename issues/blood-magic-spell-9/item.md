---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:spells-cores-b
- mod:blood_magic
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@blood-magic-spell-8', '@blood-magic-contracts-7', '@blood-magic-contracts-8']
---

# blood_magic: Spell crafting parts B: element cores, modifier cores, runic plates

Plain crafting items (outline has no Java class for them; the spec has no section: find each registration in ModItems (ranges of 97-464) and the item's use in the spell chain, or report it as a follow_up). Model: one shared model file per group, one texture per item. Recipes are the content lane's. Element cores (fire, icy, gusty, earthen) name the element the effect block adds; modifier and enhancement cores (unattuned, offensive, defensive, environmental, power, reduction, potency) name the modifier or counts; runic plates (cracked, imbued, soul, runic) are the chain's plates. The spec's recipe counts are in content. Done: make contract-check MOD=blood_magic clean for these 15 items; L1 and L3 scenarios pass. Hooks check the blood_magic: namespace first. Contract ids follow planning/mods/blood_magic.contract*/.

Size: ~110k tokens.
Covers: fire_core, icy_core, gusty_core, earthen_core, unattuned_core, offensive_core, defensive_core, environmental_core, power_core, reduction_core, potency_core, cracked_runic_plate, runic_plate, imbued_runic_plate, soul_runic_plate
Read first: spec Complex spells (common/spell/complex, api/spell), Cores and plates
Files: mods/blood_magic/src/spell/core_element.rs, mods/blood_magic/hooks/src/glue/spell_items.rs, mods/blood_magic/content/assets/blood_magic/models/item/spell_core_element.json
