---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:machines-autoanvil-screen
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-autoanvil-block']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: autoanvil: screen

GuiAutoAnvil: tool at (14, 40), modifier at (56, 40), output at (110, 40), restricted; the hammer sprite at (80, 34), plus at (36, 41); tank bar at (140, 30), 17 by 37; four tabs (tool: diamond pickaxe blue; modifier: enchanted book lightblue; output: diamond pickaxe with fortune 1 green; XP: bucket yellow); player inventory from y 93; 176 by 175. Done: L3 scenarios for the slots and tabs pass; the screen opens for a player and shows the tank and the side selectors.

Size: ~60k tokens.
Covers: autoanvil
Read first: spec autoanvil
Java: TileEntityAutoAnvil
Files: mods/openblocks/src/machines/autoanvil_gui.rs

## Comments

### 2026-12-30T22:42:00Z · @domain-builder

[domain-builder] done: Own 176 x 175 screen with three slots, hammer, plus, gauge and four tabs.
Files: mods/openblocks/src/machines/autoanvil_gui.rs, mods/openblocks/hooks/src/machines/autoanvil_screen.rs, mods/openblocks/hooks/src/machines/tabs.rs
Played on build native-050b304-64541d090d4b, whose machine sources were compared with the tree and are the same. Passed: ad1 (gauge at a fifth, half, full; tool, modifier and output slot rules), ad2 (shift clicks from and to every slot), ad3 (four tabs, their sides and flags kept after a relog). In ad1 the relog got no reply and the run was cut at 560 s; alone in ad3 the same scenario passed. Screen and all four tabs looked at. tabs.rs gained property_at and draw_piece.

## Resolution

### 2026-12-30T22:42:00Z · @conductor

Own 176 x 175 screen with three slots, hammer, plus, gauge and four tabs.
