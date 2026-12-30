---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: gravity-gun-1
closed: 2026-12-28
closed_by: conductor
---

# gravity_gun: prove entity control on Horizon before building on it

Section 8: entity_set_velocity may refuse boats, minecarts, item frames or primed TNT; no host call found sets a fireball's acceleration; held entities may look jerky on clients. A failure is a horizon: follow_up.

## Resolution

### 2026-12-29T04:31:11Z · @conductor

Proved live: boats, minecarts, primed TNT, an item frame and a fireball are held and moved, and a launched fireball flies on (hold_and_drop and launch scenarios, suite ggd).
