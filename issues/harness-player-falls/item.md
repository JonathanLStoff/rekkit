---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# harness: the player falls off the test platform in 'a hand mirror links to the last mirror it touched'

'look 180 0' and 'hold w 0.5' move the player to about z 1020.6, past the platform's edge. In a logged failing run the player was at y=59 when the stack was sent, so no aura node was in range. The scenario failed in 3 of 6 full sets on the current code.

## Resolution

### 2026-12-29T04:09:52Z · @conductor

Fixed in the contracts: the player now walks sideways, on the platform.
