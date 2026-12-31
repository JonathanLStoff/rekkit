---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-29
closed_by: conductor
---

# openblocks contracts change settings that need a restart

spongeonastick sets sponge.spongeStickUseCount (Config.java 280), crane_backpack sets crane.doCraneCollisionCheck (147), explosive sets features.explosiveEnchantGrief (235). None has @OnLineModifiable, and base.md's additions say such keys are read once. Decide: change the scenarios, or make these keys Live in config.rs (one word a row).

## Resolution

### 2026-12-30T02:49:02Z · @conductor

Decided: doCraneCollisionCheck, explosiveEnchantGrief, spongeStickUseCount and cursorMaxDistance become live; it harms nothing and lets a player change them without a restart.
