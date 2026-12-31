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

# thaumrust_3: Haste must not speed up creative flight

New with this ticket's effect. EventHandler:243 skips Haste while the player flies. The enchantment file has no such condition, and Horizon fires the flying speed event while flying too (horizon-client motion/ladder.rs:114-131), so worn.rs air_speed multiplies flight speed by up to 2.485. Fix in hooks/src/glue/items/worn.rs: apply the factor only when the player is not flying, on client and server. The event carries no flying flag; if the living view cannot tell either, that is a horizon gap.

## Resolution

### 2026-12-28T22:19:09Z · @conductor

In tc3-last-points, taken into the contract, or seen in the step 8 run.
