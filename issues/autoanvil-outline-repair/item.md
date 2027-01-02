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

# autoanvil outline: repair period is 42 ticks, not 40

TileEntityAutoAnvil.func_145845_h (TileEntityAutoAnvil.java:114-116): 'if (this.cooldown-- < 0 && !this.hasOutput()) { repairItem(); cooldown = 40; }'. After a repair the counter sits at 40 and fires when it is below zero, so the next repair is 42 ticks later (41 ticks at 40..0, then -1), not every 40 ticks as the outline's 'every 40 ticks (counter below zero)' says. The scenarios do not depend on the exact period.

## Resolution

### 2026-12-30T01:32:15Z · @conductor

Corrected: 42 ticks (cooldown set to 40, tested with cooldown-- < 0).
