---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:machines-autoenchantmenttable-screen
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-autoenchantmenttable-block']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: autoenchantmenttable: screen

GuiAutoEnchantmentTable: input at (18, 40) and output at (100, 40), restricted; the level slider at (44, 39), 45 px wide, values 1 to 30 (sends changeLevel, clamped); the max-level label at (40, 25); tank bar at (140, 30), 17 by 37; three tabs (input diamond pickaxe blue, output lightblue, XP bucket green); player inventory from y 93; 176 by 175. Done: L3 scenarios for the slots and tabs pass; the screen opens for a player and shows the tank and the side selectors.

Size: ~60k tokens.
Covers: autoenchantmenttable
Read first: spec autoenchantmenttable
Java: TileEntityAutoEnchantmentTable
Files: mods/openblocks/src/machines/autoenchantmenttable_gui.rs

## Comments

### 2026-12-30T23:52:34Z · @domain-builder

[domain-builder] done: Own screen with two slots, level slider, label, tank gauge and three tabs; slider, tabs, shift clicks and gauge played.
Files: mods/openblocks/src/machines/autoenchantmenttable_gui.rs, mods/openblocks/hooks/src/machines/autoenchantmenttable_screen.rs
Runs: aeu1, aeu2, aed1 on build 1 (native-050b304-e521a70ecb5d); aed2, aed3, aed4, aed5, aeu3 on build 2 (native-050b304-cbbfb998f36e). My last sources are those of build 2. Passed on build 2: shift clicks, gauge (aed2), slider, max level 8 and 0, screen with three tabs after a relog, level 1 (aed4), refused enchanted pickaxe (aed5). In aed2 the slider scenario failed by its own check on a text the screen step does not give. Pictures of the screen and of the tabs looked at.

## Resolution

### 2026-12-30T23:52:35Z · @conductor

Own screen with two slots, level slider, label, tank gauge and three tabs; slider, tabs, shift clicks and gauge played.
