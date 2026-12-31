---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-27
closed_by: conductor
---

# spec: Java timers use wall-clock time

Crystal clusters (300 s) and capacitors (5 s) use System.currentTimeMillis in the original. I specified game ticks (6000 and 100) so they can be tested and stop with the game. Confirm that is wanted.

## Comments

### 2026-12-27T22:35:16Z · @conductor

Decided: game ticks (6000 and 100), so they stop with the game and can be tested.
