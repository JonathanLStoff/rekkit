---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:rituals_a-world-feathered-earth
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-ritual', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-aw010', '@blood-magic-contracts-17', '@blood-magic-contracts-18']
---

# blood_magic: AW016: Feathered Earth

Lightning on the four corners when the cooldown is set; clears fall distance for living entities in range; reagent drain every 10 ticks. Build the Ritual impl(s) in the file named by the ticket (its module exists from scaffold with a register fn; the framework registry calls it). AW016 Ritual of the Feathered Earth: activation 100000 LP, refresh 0 LP, crystal 2, period every tick; reagent drain every 10 ticks.  Acts only: return Act values (core-acts carries them out); no engine call. Area scans are budgeted per tick and resume next tick; may_change(owner, pos) before any block changes; LP through the network, never EU; the original quirks stay and are named in the contract. Done: make contract-check clean for AW016; their scenarios pass at their levels.

Size: ~130k tokens.
Covers: ritual_feathered_earth
Read first: spec Framework, AW016 Ritual of the Feathered Earth (feathered earth), tier 2
Java: RitualEffectFeatheredEarth#performEffect, RitualEffectFeatheredEarth#getRitualComponentList
Files: mods/blood_magic/src/ritual/world.rs
