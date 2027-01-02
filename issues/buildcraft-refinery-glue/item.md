---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part05-refinery-glue
- mod:buildrust
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@buildcraft-refinery-oil', '@buildcraft-block-content', '@buildcraft-tank-pump-2']
closed: 2026-12-24
---

# buildrust: Refinery glue: fluid faces, GUI 31, render

Block entity tick on the refinery logic; a liquid container in hand fills the tank, otherwise right-click opens GUI 31; tank faces per the contract; the liquid level renders as the tank box 0.26..0.74 with 100 display stages. Done: contract-check clean for refinery; its L2 to L5 scenarios pass. Copy the shape of hooks/src/glue/energy.rs.

Size: ~150k tokens.
Covers: refinery
Read first: spec 3.4 Refinery (`BlockRefinery`, `TileRefinery`), 5. Hazards and Hooks
Java: TileRefinery, GuiRefinery, RenderRefinery
Files: mods/buildrust/hooks/src/glue/refinery.rs, mods/buildrust/hooks/src/glue/refinery_menu.rs

## Comments

### 2026-12-24T23:33:49Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
