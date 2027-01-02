---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:machines-autoenchantmenttable
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@openblocks-autoenchantmenttable-data', '@openblocks-autoenchantmenttable-level', '@openblocks-machines-side', '@openblocks-xpjuice-fluid']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: autoenchantmenttable: block and block entity

Block BlockAutoEnchantmentTable and its entity: 0.75 tall, render BOTH (block model and book), not opaque; 2 slots (input takes only unenchanted items, output take only); the target level (synced int, default 1, clamped by machines-autoenchantmenttable-level); the tank of TANK_CAPACITY at level 30; server tick: fill 80 mB per tick from the XP faces, the flags for input and output, then one enchant per attempt when slot 1 is empty: drain xp_required exactly, roll with item_resource_enchant_randomly (hook), move the enchanted copy to slot 1. The 3-block book reach and the client enchantmenttable particle (randomDisplayTick). Saves inventory, tank, sides, flags, target and max level. Done: L3 slot and level scenarios, L4 enchant scenario pass.

Size: ~140k tokens.
Covers: autoenchantmenttable
Read first: spec autoenchantmenttable
Java: BlockAutoEnchantmentTable, TileEntityAutoEnchantmentTable
Files: mods/openblocks/src/machines/autoenchantmenttable.rs, mods/openblocks/hooks/src/machines/autoenchantmenttable.rs

## Comments

### 2026-12-30T23:52:22Z · @domain-builder-pro

[domain-builder-pro] done: Block entity: inventory, tank, sides, flags, levels, enchanting, hoppers, saving; nothing lost or doubled in the scenarios played.
Files: mods/openblocks/src/machines/autoenchantmenttable.rs, mods/openblocks/hooks/src/machines/autoenchantmenttable.rs, mods/openblocks/hooks/src/machines/mod.rs, mods/openblocks/hooks/src/machines/vacuumhopper.rs, mods/openblocks/hooks/src/lib.rs
Runs: aeu1, aeu2, aed1 on build 1 (native-050b304-e521a70ecb5d); aed2, aed3, aed4, aed5, aeu3 on build 2 (native-050b304-cbbfb998f36e). My last sources are those of build 2. aeu3 24 of 24 passed; aed3 6 of 7 (the seventh: item in the old spelling, corrected and passed in aed5); aed2 broken with the screen open and a stack on the cursor. Hook tests pass. hooks clippy is red only for src/maps/projector_screen.rs lines 162 and 170 (not mine).

## Resolution

### 2026-12-30T23:52:23Z · @conductor

Block entity: inventory, tank, sides, flags, levels, enchanting, hoppers, saving; nothing lost or doubled in the scenarios played.
