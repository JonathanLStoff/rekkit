---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:rituals_a-world-gaia
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-ritual', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-aw016', '@blood-magic-contracts-17', '@blood-magic-contracts-18']
---

# blood_magic: AW017: Gaia's Transformation

One shot. Initial cooldown 200 ticks (getInitialCooldown override); the cooldown counts down with lightning on 1 tick in 15 above the stone, then the biome floods. Refresh cost is ritualCostGaia[1] (config default 0), activation ritualCostGaia[0] (1000000). Biome changes are an area scan: budget per tick and resume. Build the Ritual impl(s) in the file named by the ticket (its module exists from scaffold with a register fn; the framework registry calls it). AW017 Ritual of Gaia's Transformation: activation 1000000 LP, refresh 0 LP, crystal 2, period one shot: runs when the cooldown is 0, then the stone is set inactive..  Acts only: return Act values (core-acts carries them out); no engine call. Area scans are budgeted per tick and resume next tick; may_change(owner, pos) before any block changes; LP through the network, never EU; the original quirks stay and are named in the contract. Done: make contract-check clean for AW017; their scenarios pass at their levels.

Size: ~200k tokens.
Covers: ritual_gaia
Read first: spec Framework, AW017 Ritual of Gaia's Transformation (Gaia, `RitualEffectBiomeChanger`), tier 2, Gaia cooldown (AW017, rituals_a) and the ritual diviner
Java: RitualEffectBiomeChanger#performEffect, RitualEffectBiomeChanger#getInitialCooldown, RitualEffectBiomeChanger#getCostPerRefresh, RitualEffectBiomeChanger#getRitualComponentList
Files: mods/blood_magic/src/ritual/world.rs
