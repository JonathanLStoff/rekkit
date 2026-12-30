---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:spells-cores-b
- mod:blood_magic
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@blood-magic-spell-8', '@blood-magic-contracts-7', '@blood-magic-contracts-8']
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Spell crafting parts B: element cores, modifier cores, runic plates

Plain crafting items (outline has no Java class for them; the spec has no section: find each registration in ModItems (ranges of 97-464) and the item's use in the spell chain, or report it as a follow_up). Model: one shared model file per group, one texture per item. Recipes are the content lane's. Element cores (fire, icy, gusty, earthen) name the element the effect block adds; modifier and enhancement cores (unattuned, offensive, defensive, environmental, power, reduction, potency) name the modifier or counts; runic plates (cracked, imbued, soul, runic) are the chain's plates. The spec's recipe counts are in content. Done: make contract-check MOD=blood_magic clean for these 15 items; L1 and L3 scenarios pass. Hooks check the blood_magic: namespace first. Contract ids follow planning/mods/blood_magic.contract*/.

Size: ~110k tokens.
Covers: fire_core, icy_core, gusty_core, earthen_core, unattuned_core, offensive_core, defensive_core, environmental_core, power_core, reduction_core, potency_core, cracked_runic_plate, runic_plate, imbued_runic_plate, soul_runic_plate
Read first: spec Complex spells (common/spell/complex, api/spell), Cores and plates
Files: mods/blood_magic/src/spell/core_element.rs, mods/blood_magic/hooks/src/glue/spell_items.rs, mods/blood_magic/content/assets/blood_magic/models/item/spell_core_element.json

## Comments

### 2026-12-29T23:41:43Z · @hook-engineer

[hook-engineer] done: All 15 parts verified against ItemComponents and AlchemicalWizardry.java: right metas, names, max stack 64, no right-click behaviour, each its own distinct 16x16 sprite and model; 11 orb-shaped core recipes, 4 alchemy plate recipes and the 21 recipes that consume the parts match the Java. No Rust changed. One bug found outside this ticket's files: the runic plate does not work as the Soul Harden flask ingredient (follow_up 1).
Files: planning/mods/blood_magic.contract/runic_plate.json
contract-check: 0 problems; check-mods: OK (existing warnings only). agent-gate, cargo, clippy and the game were not run (no Rust touched; lead's instruction). spell_core_element.json was not made: each part already has its own model over item/generated, so nothing would use it. spell/core_element.rs is still an empty placeholder: removing it needs an edit to spell/mod.rs, not in this brief. Scenarios still to play (30): stack holds 64, the one past it goes to a second stack [fire_core]; fire_core: L2: sprite baseItemFlameCore [w]; stack holds 64, the one past it goes to a second stack [icy_core]; icy_core: L2: sprite baseItemIcyCore [w]; stack holds 64, the one past it goes to a second stack [gusty_core]; gusty_core: L2: sprite baseItemGustCore [w]; stack holds 64, the one past it goes to a second stack [earthen_core]; earthen_core: L2: sprite baseItemEarthenCore [w]; stack holds 64, the one past it goes to a second stack [unattuned_core]; unattuned_core: L2: sprite baseItemDefaultCore [w]; stack holds 64, the one past it goes to a second stack [offensive_core]; offensive_core: L2: sprite baseItemOffensiveCore [w]; stack holds 64, the one past it goes to a second stack [defensive_core]; defensive_core: L2: sprite baseItemDefensiveCore [w]; stack holds 64, the one past it goes to a second stack [environmental_core]; environmental_core: L2: sprite baseItemEnvironmentalCore [w]; stack holds 64, the one past it goes to a second stack [power_core]; power_core: L2: sprite baseItemPowerCore [w]; stack holds 64, the one past it goes to a second stack [reduction_core]; reduction_core: L2: sprite baseItemCostCore [w]; stack holds 64, the one past it goes to a second stack [potency_core]; potency_core: L2: sprite baseItemPotencyCore [w]; stack holds 64, the one past it goes to a second stack [cracked_runic_plate]; cracked_runic_plate: L2: sprite baseItemCrackedRunicPlate [w]; stack holds 64, the one past it goes to a second stack [runic_plate]; runic_plate: L2: sprite baseItemRunicPlate [w]; stack holds 64, the one past it goes to a second stack [imbued_runic_plate]; imbued_runic_plate: L2: sprite baseItemScribedRunicPlate [w]; stack holds 64, the one past it goes to a second stack [soul_runic_plate]; soul_runic_plate: L2: sprite baseItemSoulRunicPlate [w]

## Resolution

### 2026-12-29T23:41:43Z · @conductor

All 15 parts verified against ItemComponents and AlchemicalWizardry.java: right metas, names, max stack 64, no right-click behaviour, each its own distinct 16x16 sprite and model; 11 orb-shaped core r
