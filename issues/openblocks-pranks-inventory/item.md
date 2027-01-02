---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:enchant-prank-items
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-luck-rolls', '@openblocks-enchantment-data']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Pranks in the inventory: inventory-shuffle, useless-tool, disarm, bane

src/enchant/pranks/items.rs (pure): inventory-shuffle, a random permutation of the 36 main slots (hotbar 0 to 8, backpack 9 to 35), armour and offhand untouched; false when the target has an open container that is not its own. useless-tool: one of 36 items chosen uniformly (16 tools, 20 armour pieces), one enchantment from those possible at power 30 at a random level 1 to its maximum (nextInt(level) + 1), damage set to the maximum. disarm: five rolls (the four armour slots and the held item), each non-empty one 50% (nextFloat not above 0.5) loses one item thrown from the player. bane: the first main slot (0 to 35) whose stack has max size 1 and that can NOT be enchanted, is not enchanted, is not a filled bucket, saddle or potion, and is not damaged, gets bane of arthropods level 5; false when none. hooks/src/enchant/pranks/items.rs: the slot writes with the client update (player_set_inventory_slot, player_update_inventory_slot), the drop (player_drop_stack), the thrown item (entity_spawn_at_location at the feet), the enchantment write on the stack and the engine's read of the enchantments possible at power 30 (find both with make hook-find; a missing one is a follow_up 'horizon: ...').  The prank's pure part is in its src file, its engine calls in its hooks file; the key, cost, weight, luck range, safe and silent flags are in src/enchant/choice.rs (enchant-luck-rolls): do not change them. The module lines of the enchant group's files are declared by the scaffold, not listed here. Done: cargo test passes for items.rs (a permutation, the 36 choices, the 0.5 edge, the bane's first-slot rule); hook tests for the slot write and the throw pass; the level-3 scenarios of the four pranks pass.

Size: ~120k tokens.
Covers: flim_flam_inventory_shuffle, flim_flam_useless_tool, flim_flam_disarm, flim_flam_bane
Read first: spec Prank: inventory-shuffle (InventoryShuffleFlimFlam), Prank: useless-tool (UselessToolFlimFlam), Prank: disarm (ItemDropFlimFlam), Prank: bane (BaneFlimFlam)
Java: InventoryShuffleFlimFlam, UselessToolFlimFlam, ItemDropFlimFlam, BaneFlimFlam
Files: mods/openblocks/src/enchant/pranks/items.rs, mods/openblocks/hooks/src/enchant/pranks/items.rs

## Comments

### 2026-12-31T01:16:23Z · @domain-builder

[domain-builder] done: inventory-shuffle, useless-tool, disarm and bane, nothing lost or doubled
Files: mods/openblocks/src/enchant/pranks/items.rs, mods/openblocks/hooks/src/enchant/pranks/items.rs, planning/mods/openblocks.contract/zz_luck.json
Build native-050b304-39cbccc7292b; since then only one unit test was removed from hooks/src/enchant/commands.rs. Scenarios in planning/mods/openblocks.contract/zz_luck.json. Passed: "a shuffle of 36 full slots" (bbl2), "a shuffle of one stack", "disarming throws", "there is nothing to take", "the bane goes on" (bbl1), "a useless tool" (bbl2, five tools), "no shuffle while a chest is open" (bbl3, again bbl6 with a tighter picture; both pictures of bbl3 looked at). The even choice among 36 tools is not measured. Highest power of an enchantment is read from its data file, since the engine only tells the lowest.

## Resolution

### 2026-12-31T01:16:23Z · @conductor

inventory-shuffle, useless-tool, disarm and bane, nothing lost or doubled
