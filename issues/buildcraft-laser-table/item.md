---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part05-silicon-glue
- mod:buildrust
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@buildcraft-block-content', '@buildcraft-laser-target', '@buildcraft-assembly-table-2']
closed: 2026-12-24
---

# buildrust: Laser and table glue: menus, laser beam, power

Block entity ticks for laser and both tables on their logic; laser power input through MjReceiver; GUI 0 and 1 for the assembly tables (175x207 and 175x240, slots as the contracts); energy ledger in MJ. Done: contract-check clean for laser, assembly_table and advanced_crafting_table; their L2 to L5 scenarios pass. Copy the shape of hooks/src/glue/energy.rs.

Size: ~160k tokens.
Covers: laser, assembly_table, advanced_crafting_table
Read first: spec 3.6 Assembly Table & Lasers (Direwolf20 3.x only), 5. Hazards and Hooks
Java: GuiAssemblyTable, ContainerAssemblyTable
Files: mods/buildrust/hooks/src/glue/silicon.rs, mods/buildrust/hooks/src/glue/silicon_menus.rs

## Comments

### 2026-12-24T23:33:47Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
