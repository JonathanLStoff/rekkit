---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: Poison armour protection is not in the blast

Poison.poisonEntity skips a player wearing a full set of anti-poison armour (IAntiPoisonArmor); Body has no field for it, so chemical and contagious poison such players too. Add a protected flag to Body (blasts/mod.rs, not mine) or have the glue drop those bodies.
