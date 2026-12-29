---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:rituals_a-mobs-shepherd
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-ritual', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-aw004', '@blood-magic-contracts-17', '@blood-magic-contracts-18']
---

# blood_magic: AW012: Ritual of the Shepherd

Grows the box x..x+1, y+1..y+3, z..z+1 every 20 ticks: babies get the age setter (name not confirmed in the outline; check the Java). Build the Ritual impl(s) in the file named by the ticket (its module exists from scaffold with a register fn; the framework registry calls it). AW012 Ritual of the Shepherd: activation 10000 LP, refresh 2 LP, crystal 1, period every 20 ticks, on world time % 20 == 0.  Acts only: return Act values (core-acts carries them out); no engine call. Area scans are budgeted per tick and resume next tick; may_change(owner, pos) before any block changes; LP through the network, never EU; the original quirks stay and are named in the contract. Done: make contract-check clean for AW012; their scenarios pass at their levels.

Size: ~120k tokens.
Covers: ritual_animal_growth
Read first: spec Framework, AW012 Ritual of the Shepherd (animal growth), tier 1
Java: RitualEffectAnimalGrowth#performEffect, RitualEffectAnimalGrowth#getRitualComponentList
Files: mods/blood_magic/src/ritual/mobs.rs
