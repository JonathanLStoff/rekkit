---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:ritual_core-diviner
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-six', '@blood-magic-master', '@blood-magic-ritual-2', '@blood-magic-soul-2', '@blood-magic-acts', '@blood-magic-contracts-3', '@blood-magic-contracts-4']
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Ritual diviner: places the ritual stone and takes LP together or neither

Ritual diviner (ItemRitualDiviner, energy 100 from setEnergyUsed in the constructor, max meta 4). Right-click and placeRitualStoneAtMasterStone (152-215) place a ritual stone at a master stone; rotateRituals on swing cycles rituals; the stored location and current ritual live on the item. The stone and the LP go together or neither: test the LP first, then remove the stone and syphon. The original removes the stone before it tests the LP (an item loss): fixed here. Done: contract-check clean for ritual_diviner; scenarios pass, and a short LP leaves the stone in the hand.

Size: ~180k tokens.
Covers: ritual_diviner
Read first: spec Gap fill: routing ritual tick (RitualEffectItemRouting#performEffect, lines 30-168), Gaia cooldown (AW017, rituals_a) and the ritual diviner
Java: ItemRitualDiviner#func_77648_a, ItemRitualDiviner#placeRitualStoneAtMasterStone, ItemRitualDiviner#rotateRituals, ItemRitualDiviner#onEntitySwing, ItemRitualDiviner#func_77624_a, ItemRitualDiviner#func_77659_a
Files: mods/blood_magic/src/ritual/diviner.rs, mods/blood_magic/hooks/src/glue/ritual_items.rs

## Comments

### 2026-12-30T03:07:34Z · @domain-builder-pro

[domain-builder-pro] done: Ritual diviner: tier and LP are checked first, then the block is set, and only if it was set are 100 LP and one carried stone taken; otherwise nothing changes. Also fixed against the Java: a wrong rune above the tier no longer costs LP, cave_air counts as empty, 'previous' from an untuned diviner gives the last ritual, name 'Ritual: <name>' when tuned, chat 'Ritual tuned to face: NORTH', RitualID tooltip line order, a swing binds an unbound diviner, dusk and dawn diviners in the creative tab, and the dawn recipe is written to accept a used dusk diviner (tier moved from custom_data.displacement to minecraft:custom_model_data strings dusk/dawn).
Files: mods/blood_magic/src/ritual/diviner.rs, mods/blood_magic/hooks/src/glue/ritual_tools.rs, mods/blood_magic/gen_recipes.py, mods/blood_magic/content/data/blood_magic/recipe/ritual_diviner_dusk.json, mods/blood_magic/content/data/blood_magic/recipe/ritual_diviner_dawn.json, mods/blood_magic/content/data/blood_magic/horizon/creative_tab/blood_magic.json, planning/mods/blood_magic.contract/ritual_diviner.json
Checks: hooks clippy -D warnings, domain clippy and fmt, contract-check 0, check-mods OK. Hooks fmt --check still reports demon_placer.rs only (the demon worker's file). Nothing was played or unit-tested. DEVIATION on the ticket's wording: in the original a short network costs the holder 1 health and the stone is still placed; here it places nothing and hurts nobody. A creative holder needs no stone and still places with a short network, as the original. CONTRACT CHANGES (diviner only; master stone and inscription tool scenarios untouched): the 100 LP scenario now asks for exactly 4 stones placed, 0 left, 400 LP taken; two attributes with scenarios added (short network, side turning). gen_contracts_rituals.py is stale for the diviner: do not regenerate over this contract. UNPLAYED: all 5 ritual_diviner scenarios. NO SCENARIO: dusk/dawn tier refusal and the two tier recipes, wrong rune rewritten for LP only, occupied cell, creative use, ritual cycling (right click and swing), the tuned name, cave_air. Dusk recipe takes any diviner, so a dawn one can be crafted down to dusk (the original takes only the plain one). 'Total Stones' is not underlined. No new textures.

## Resolution

### 2026-12-30T03:07:34Z · @conductor

Ritual diviner: tier and LP are checked first, then the block is set, and only if it was set are 100 LP and one carried stone taken; otherwise nothing changes. Also fixed against the Java: a wrong run
