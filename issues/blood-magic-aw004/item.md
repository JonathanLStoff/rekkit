---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:rituals_a-mobs-interdiction-suffering
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-ritual', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-self', '@blood-magic-contracts-17', '@blood-magic-contracts-18']
---

# blood_magic: AW004 and AW013: Interdiction and Well of Suffering

Interdiction pushes living entities in range 5 away from the stone (velocity 0.1 x offset, fall distance cleared); refresh syphoned on even ticks. Well of Suffering needs a blood altar within x,z 5 and y 10 (altar lane, open) and hurts non-player living entities every 25 ticks. Build the Ritual impl(s) in the file named by the ticket (its module exists from scaffold with a register fn; the framework registry calls it). AW004 Interdiction Ritual: activation 1000 LP, refresh 1 LP, crystal 1, period every tick; refresh syphoned on even ticks. AW013 Well of Suffering: activation 50000 LP, refresh 2 LP, crystal 1, period every 25 ticks, on world time % 25 == 0.  Acts only: return Act values (core-acts carries them out); no engine call. Area scans are budgeted per tick and resume next tick; may_change(owner, pos) before any block changes; LP through the network, never EU; the original quirks stay and are named in the contract. Done: make contract-check clean for AW004, AW013; their scenarios pass at their levels.

Size: ~160k tokens.
Covers: ritual_interdiction, ritual_suffering
Read first: spec Framework, AW004 Interdiction Ritual (air), tier 1, AW013 Well of Suffering (suffering), tier 1
Java: RitualEffectInterdiction#performEffect, RitualEffectWellOfSuffering#performEffect
Files: mods/blood_magic/src/ritual/mobs.rs
