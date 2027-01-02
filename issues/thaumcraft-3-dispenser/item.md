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

# thaumrust_3: a dispenser facing down blows itself up with alumentum

Severity medium. Owner hook-engineer. hooks/src/glue/entities/projectiles.rs, dispenser_aim(): the aim is (x, 0.1, z), as BehaviorDispenseAlumetum:15, but dispensers of 1.4.7 had no up or down facing, so the original never met this case. Now a dispenser facing down makes the alumentum 0.7 below its middle and throws it up at 1.1, into the dispenser, where it explodes. Fix: add the facing's y to the aim, as the game's own projectile dispensing does; the four sides stay as they are. The test a_throw_has_its_speed_and_a_dispenser_aims_a_little_up asserts the wrong value for down.

## Resolution

### 2026-12-28T21:54:28Z · @conductor

In tc3-shards.
