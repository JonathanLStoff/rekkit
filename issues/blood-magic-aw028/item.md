---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:rituals_b-wards-spawn-veil
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-ritual', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-aw021', '@blood-magic-contracts-19', '@blood-magic-contracts-20']
---

# blood_magic: AW028 and AW029: Ward and Veil of Evil

Register the stone in the dimension's spawn map (range 32 horizontal / 32 vertical, one entry per coords). The consumer is the spawn event (CheckSpawn, lines 253-322): ward moves EntityMob results one step toward DENY; veil forces ALLOW for all mobs except creepers, first matching entry wins. Event hook owner key: open (core). Build the Ritual impl(s) in the file named by the ticket (its module exists from scaffold with a register fn; the framework registry calls it). AW028 Ward of Sacrosanctity: activation 150000 LP, refresh 15 LP, crystal 1, period every tick. AW029 Veil of Evil: activation 150000 LP, refresh 20 LP, crystal 1, period every tick.  Acts only: return Act values (core-acts carries them out); no engine call. Area scans are budgeted per tick and resume next tick; may_change(owner, pos) before any block changes; LP through the network, never EU; the original quirks stay and are named in the contract. Done: make contract-check clean for AW028, AW029; their scenarios pass at their levels.

Size: ~170k tokens.
Covers: ritual_spawn_ward, ritual_veil_of_evil
Read first: spec Framework, AW028SpawnWard, AW029VeilOfEvil
Java: RitualEffectSpawnWard#performEffect, RitualEffectVeilOfEvil#performEffect
Files: mods/blood_magic/src/ritual/wards.rs
