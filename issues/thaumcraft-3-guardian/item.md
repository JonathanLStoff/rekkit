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

# thaumrust_3: a guardian with a Dart Launcher keeps shooting at a foe that is too near

Low to medium. Owner: hook-engineer. hooks/src/glue/entities/golems/darts.rs, Shoot::can_continue goes on while its own walk is not done, and tick asks for the way again every 5 ticks. Java AIDartAttack#b:40-42 asks az(), the vanilla navigator; golems walk by getTCNavigator and no code found gives the vanilla one a path, so in effect b() equals a(). The Java goal then ends once the foe is nearer than sqrt(10) blocks or no longer a valid target. The port holds MOVE and LOOK meanwhile, so the strike goal (priority 3) waits, for long if the foe keeps moving. Fix: can_continue = can_use. Found by reading, not seen in the game.

## Resolution

### 2026-12-28T21:41:47Z · @conductor

In tc3-golem-looks.
