---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:rituals_b-items-falling-tower
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-ritual', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-meteor', '@blood-magic-contracts-19', '@blood-magic-contracts-20']
---

# blood_magic: AW019: Falling Tower

Spawns EntityMeteor at (x+0.5, 257, z+0.5) for the first valid item in the column above. The meteor entity comes from the demons lane (key unknown: open). Build the Ritual impl(s) in the file named by the ticket (its module exists from scaffold with a register fn; the framework registry calls it). AW019 Mark of the Falling Tower: activation 1000000 LP, refresh 0 LP, crystal 2, period every tick (cooldown reset to 0 each run).  Acts only: return Act values (core-acts carries them out); no engine call. Area scans are budgeted per tick and resume next tick; may_change(owner, pos) before any block changes; LP through the network, never EU; the original quirks stay and are named in the contract. Done: make contract-check clean for AW019; their scenarios pass at their levels.

Size: ~170k tokens.
Covers: ritual_falling_tower
Read first: spec Framework, AW019FallingTower
Java: RitualEffectSummonMeteor#performEffect, RitualEffectSummonMeteor#getRitualComponentList
Files: mods/blood_magic/src/ritual/items.rs
