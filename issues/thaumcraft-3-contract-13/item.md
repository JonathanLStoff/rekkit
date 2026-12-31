---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3 contract_b: placement scenario of tallow_candle, orange, magenta, light_blue and yellow candles is flagged as a placeholder

contract-check on copy B: 'is placed only over a block with a solid top, whichever side is clicked' right-clicks [0, 1, 0], where no step placed a block. Before that use step add {"remove": [0, 1, 0]} and a setblock of the candle at [0, 1, 0], as in pink_tallow_candle.json. These files belong to another ticket, so I did not edit them.

## Resolution

### 2026-12-28T21:15:17Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
