---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:rituals_a-world-groves
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-ritual', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-aw001', '@blood-magic-contracts-17', '@blood-magic-contracts-18']
---

# blood_magic: AW003 and AW005: Green Grove and Containment

Green Grove ticks plants at y+2 and hydrates y+1, gated by world time % speed; Containment pulls non-player mobs to the stone (factor -0.05, 10 range with terrae). Build the Ritual impl(s) in the file named by the ticket (its module exists from scaffold with a register fn; the framework registry calls it). AW003 Ritual of the Green Grove: activation 1000 LP, refresh 20 LP, crystal 1, period every tick, gated by world time % speed (speed from terrae/orbis terra. AW005 Ritual of Containment: activation 2000 LP, refresh 1 LP, crystal 1, period every tick; refresh syphoned on even ticks.  Acts only: return Act values (core-acts carries them out); no engine call. Area scans are budgeted per tick and resume next tick; may_change(owner, pos) before any block changes; LP through the network, never EU; the original quirks stay and are named in the contract. Done: make contract-check clean for AW003, AW005; their scenarios pass at their levels.

Size: ~150k tokens.
Covers: ritual_green_grove, ritual_containment
Read first: spec Framework, AW003 Ritual of the Green Grove (growth), tier 1, AW005 Ritual of Containment (earth), tier 1
Java: RitualEffectGrowth#performEffect, RitualEffectContainment#performEffect
Files: mods/blood_magic/src/ritual/world.rs
