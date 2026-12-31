---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:imaginary-glasses-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: pencil, crayon and technicolor glasses: contract (writer A)

Write one contract file per name from the Java (ItemImaginationGlasses, ItemCrayonGlasses): helmet slot, armour material GOLD, render index, stack size, durability, creative entries (16 crayon glasses), the Color default 0, and a scenario per attribute in planning/mods/openblocks.features.json. Done: the files exist and make contract-check passes for each name.

Size: ~50k tokens.
Covers: pencil_glasses, crayon_glasses, technicolor_glasses
Read first: spec pencil_glasses, crayon_glasses, technicolor_glasses
Files: planning/mods/openblocks.contract/pencil_glasses.json, planning/mods/openblocks.contract/crayon_glasses.json, planning/mods/openblocks.contract/technicolor_glasses.json

## Comments

### 2026-12-30T01:48:03Z · @test-smith

[test-smith] done: Contract files for pencil_glasses, crayon_glasses and technicolor_glasses written from ItemImaginationGlasses (and its ItemCrayonGlasses subclass); make contract-check reports only 'in the contract, not in the port' for the three names.
Files: planning/mods/openblocks.contract/pencil_glasses.json, planning/mods/openblocks.contract/crayon_glasses.json, planning/mods/openblocks.contract/technicolor_glasses.json
TESTS (contract scenarios): pencil_glasses 6 (armour/registration L1, worn look L3, visibility L3, recipe L4, wear L2 with covers []); crayon_glasses 7 (worn look L3, visibility L3, tooltip/Color tag L1, colour-0 visibility L3, two recipe scenarios L4 (red and pencil), wear L2); technicolor_glasses 5 (registration and worn look L1, visibility L3 with a photo check of visible, no-recipe L4, wear L2). Item fields: GOLD helmet armour 1, toughness 0, durability 77 (ItemArmor: helmet base 11 x GOLD factor 7), max_stack 1 (ItemArmor sets it; vanilla code, not in the decompiled OpenBlocks), worn {minecraft:armor: 1}, sprites are whole icon files (openblocks/textures/items/glasses_*.png). Crayon: creative list is the 16 colours of ColorUtils.getAllColors (OpenModsLib), Color = rgb int, tooltip 'Color: %06X'. The crayon icon is tinted by Color (requiresMultipleRenderPasses; pass colour = Color) and noted in use; a person checks the tint.
UNTESTED: (1) crayon 'one per colour (16 in creative)': no step counts the creative tab's entries; the 16 are in the contract's use text. (2) 'visible' of the visibility table: the 'view' read (normal, solid_only, ghost) shows S and O only; V (drawn) is checked for technicolor by a photo diff, not for the pencil and crayon rows. (3) Chest loot for technicolor_glasses (imaginary_loot, chests/simple_dungeon and chests/abandoned_mineshaft): no bounded roll count can be set, because the vanilla chest weights are not in the outline or the OpenBlocks jar; no scenario written, the attribute part 'chest loot' is not covered. The 'no recipe' scenario covers the recipe part. (4) Pixel thresholds in expect_photo (min_changed 20 or 30) are placeholders for the builder to calibrate; the Java gives no pixel numbers. (5) Two reads assume the port's replies: expect_block 'view' for the per-player view, and ctl inventory for the tooltip 'Color: B3312C' of a held stack. (6) Armour wear: the 4-point hit takes 1 durability (vanilla damageArmor: max(1, damage/4)) is vanilla code, not the OpenBlocks Java. The Java lines used: ItemImaginationGlasses.java 22-141 (ctor line 33, checkBlock by Type 104-140), ItemCrayonGlasses 65-102. Names file not needed: no obfuscated names were used. I did not open or search the contract_b folder.

## Resolution

### 2026-12-30T01:48:03Z · @conductor

Contract files for pencil_glasses, crayon_glasses and technicolor_glasses written from ItemImaginationGlasses (and its ItemCrayonGlasses subclass); make contract-check reports only 'in the contract, n
