---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:altar-slates
- mod:blood_magic
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@blood-magic-bloodstone', '@blood-magic-altar-6', '@blood-magic-contracts', '@blood-magic-contracts-2']
---

# blood_magic: Slates: blank, reinforced, imbued, demonic, ethereal

hooks/src/glue/altar.rs (after the bloodstone ticket): the slate items. Made on the altar: blank_slate from stone (tier 1, 1000 LP), reinforced_slate from blank (tier 2, 2000 LP), imbued_slate from reinforced (tier 3, 5000 LP), demonic_slate from imbued (tier 4, 15000 LP). ethereal_slate: read its class. Done: contract-check is clean for the five ids and their scenarios at their levels pass.

Size: ~90k tokens.
Covers: blank_slate, reinforced_slate, imbued_slate, demonic_slate, ethereal_slate
Read first: spec ALTAR RECIPES (`AlchemicalWizardry#initAltarRecipes`, registry `api/altarRecipeRegistry/AltarRecipeRegistry.java`)
Files: mods/blood_magic/hooks/src/glue/altar.rs
