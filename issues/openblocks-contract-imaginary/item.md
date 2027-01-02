---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks contract: the imaginary block has no crayon step sound

The contract says "step and place sound crayon.place". BlockImaginary overrides func_150495_a and func_150496_b (lines 32-37), not func_150498_e, so I play it on break and place. Someone with the 1.7.10 mappings should confirm the two names.

## Resolution

### 2026-12-30T12:20:42Z · @conductor

Checked in BlockImaginary 32-37: only the break and place sounds are overridden. Contract and outline corrected.
