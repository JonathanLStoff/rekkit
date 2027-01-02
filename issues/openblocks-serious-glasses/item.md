---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:imaginary-serious-eraser-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: serious glasses and epic eraser: contract (writer A)

Write one contract file per name from the Java (ItemImaginationGlasses BASTARD, ItemEpicEraser): helmet slot, stack size 1, max damage 15, glint, creative entries, and a scenario per attribute in planning/mods/openblocks.features.json. Done: the files exist and make contract-check passes for each name.

Size: ~50k tokens.
Covers: serious_glasses, epic_eraser
Read first: spec serious_glasses, epic_eraser
Files: planning/mods/openblocks.contract/serious_glasses.json, planning/mods/openblocks.contract/epic_eraser.json

## Comments

### 2026-12-30T01:49:18Z · @test-smith

[test-smith] done: Contract files for serious_glasses (Type BASTARD of ItemImaginationGlasses) and epic_eraser (ItemEpicEraser with EpicEraserRecipe) written from the Java; make contract-check reports only 'in the contract, not in the port' for both.
Files: planning/mods/openblocks.contract/serious_glasses.json, planning/mods/openblocks.contract/epic_eraser.json
TESTS (contract scenarios): serious_glasses 4 (armour and worn look L1, visibility L3 (every block normal), no recipe L4, wear L2 with covers []); epic_eraser 5 (held damage 14 of max 15 L1, craft remainder cap at 13/14 L3, lapis+slime+white wool recipe with a red wool negative L4, lore removal and two-eraser negative L4 (area [6, 8]), remainder at damage 1 L2 with covers []). Fields: serious GOLD helmet armour 1, toughness 0, durability 77, max_stack 1 (the same ItemArmor ctor as the pencil); epic eraser max_stack 1 (func_77625_d(1)), durability 15 (func_77656_e(15)), hasEffect true (glint), hasContainerItem damage < 14.
UNTESTED: (1) epic eraser glint: a person looks at it, no step reads the glint. (2) serious 'no config gate (soSerious does not gate it)' and 'creative tab': no step reads a config gate or a creative tab; the no-recipe part is tested, the loot part is not (no chest-loot count is set here, as for technicolor). (3) The epic eraser's max damage text is read through the held inventory reply (ctl inventory with "damage" 14), which assumes the port's reply names the damage. (4) The Lore on the test paper is the NBT the EpicEraserRecipe reads (display.Lore) written as custom_data={display:{Lore:['lore']}}; the port must keep that display tag, and the scenario fails if it does not (a check that the port reads display.Lore, not a fault of the Java). (5) The expect_photo min_changed 20 is a placeholder for the builder to calibrate: the Java gives no pixel numbers.
NAMES: func_77630_h in ItemEpicEraser (returns false for any stack) is not in planning/mods/openblocks.names.md; I did not guess its meaning and no scenario depends on it. Java used: ItemEpicEraser.java 9-33, EpicEraserRecipe.java 11-96, ItemImaginationGlasses.java 22-141 (BASTARD in Type, line 123-127).
OTHER: planning/mods/openblocks.contract/crayon_glasses.json (my bead-1 file) changed on disk while I worked on this bead; I did not revert it and did not read what changed. make contract-check still names only 'in the contract, not in the port' for it. I did not open or search the contract_b folder.

## Resolution

### 2026-12-30T01:49:19Z · @conductor

Contract files for serious_glasses (Type BASTARD of ItemImaginationGlasses) and epic_eraser (ItemEpicEraser with EpicEraserRecipe) written from the Java; make contract-check reports only 'in the contr
