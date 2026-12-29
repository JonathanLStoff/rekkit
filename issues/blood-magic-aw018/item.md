---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:rituals_a-player-condor
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-ritual', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-aw009', '@blood-magic-contracts-17', '@blood-magic-contracts-18']
---

# blood_magic: AW018: Reverence of the Condor

Players in a column x,z 20 from the stone up to y 256 get the custom Flight potion (600 ticks with aether); reagent drain every 50 ticks. Build the Ritual impl(s) in the file named by the ticket (its module exists from scaffold with a register fn; the framework registry calls it). AW018 Reverence of the Condor: activation 1000000 LP, refresh 0 LP, crystal 2, period every tick; reagent drain every 50 ticks.  Acts only: return Act values (core-acts carries them out); no engine call. Area scans are budgeted per tick and resume next tick; may_change(owner, pos) before any block changes; LP through the network, never EU; the original quirks stay and are named in the contract. Done: make contract-check clean for AW018; their scenarios pass at their levels.

Size: ~120k tokens.
Covers: ritual_condor
Read first: spec Framework, AW018 Reverence of the Condor (flight), tier 2
Java: RitualEffectFlight#performEffect, RitualEffectFlight#getRitualComponentList
Files: mods/blood_magic/src/ritual/player.rs
