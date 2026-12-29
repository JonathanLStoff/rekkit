---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:ritual_core-diviner
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-six', '@blood-magic-master', '@blood-magic-ritual-2', '@blood-magic-soul-2', '@blood-magic-acts', '@blood-magic-contracts-3', '@blood-magic-contracts-4']
---

# blood_magic: Ritual diviner: places the ritual stone and takes LP together or neither

Ritual diviner (ItemRitualDiviner, energy 100 from setEnergyUsed in the constructor, max meta 4). Right-click and placeRitualStoneAtMasterStone (152-215) place a ritual stone at a master stone; rotateRituals on swing cycles rituals; the stored location and current ritual live on the item. The stone and the LP go together or neither: test the LP first, then remove the stone and syphon. The original removes the stone before it tests the LP (an item loss): fixed here. Done: contract-check clean for ritual_diviner; scenarios pass, and a short LP leaves the stone in the hand.

Size: ~180k tokens.
Covers: ritual_diviner
Read first: spec Gap fill: routing ritual tick (RitualEffectItemRouting#performEffect, lines 30-168), Gaia cooldown (AW017, rituals_a) and the ritual diviner
Java: ItemRitualDiviner#func_77648_a, ItemRitualDiviner#placeRitualStoneAtMasterStone, ItemRitualDiviner#rotateRituals, ItemRitualDiviner#onEntitySwing, ItemRitualDiviner#func_77624_a, ItemRitualDiviner#func_77659_a
Files: mods/blood_magic/src/ritual/diviner.rs, mods/blood_magic/hooks/src/glue/ritual_items.rs
