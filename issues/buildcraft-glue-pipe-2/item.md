---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part06-glue-gui
- mod:buildrust
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@buildcraft-glue-item', '@buildcraft-glue-gates']
closed: 2026-12-24
---

# buildrust: Glue: pipe GUIs for diamond filter, emerald filter and gate

Engine glue for three GUIs: diamond filter (175x225, 6 rows of 9 filter slots at x 8+18c, y 18+18r; player rows at 140, hotbar at 198), emerald filter (175x132, 9 slots at y 18; player rows 50, hotbar 108), gate (175x207; slot positions per kind as in the spec; title centred y 15; inventory label y 110). Namespace check first. Done: contract-check OWNER=hook-engineer clean for the three; their level 3 scenarios for slots and labels pass.

Size: ~150k tokens.
Covers: pipe_items_diamond, pipe_items_emerald, pipe_gate
Read first: spec 6.2 Items, 2.3 Pipe Gates & Logic
Java: ContainerDiamondPipe:14-22, GuiDiamondPipe:17-38, GuiEmeraldPipe:16-27, GuiGateInterface:18-86
Files: mods/buildrust/hooks/src/glue/pipe_gui.rs

## Comments

### 2026-12-24T23:33:47Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
