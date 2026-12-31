---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# steps page example writes tank Amount:16000 for a machine tank: the XP bottler holds 160 mB (TANK_CAPACITY, TileEntityXPBottler 50)

planning/mods/openblocks.steps.md, 'Filling a machine's tank', line 85: the example's Amount 16000 is 100 times the XP bottler's 160 mB capacity and a writer copying it would overfill the tank; the example should use a capacity of its own machine or say the value is in mB of that machine.

## Resolution

### 2026-12-30T01:38:47Z · @conductor

Corrected: the example says 160 and the page names what each tank holds.
