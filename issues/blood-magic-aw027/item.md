---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:rituals_b-late-evaporation-stomach
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-ritual', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-aw024', '@blood-magic-contracts-19', '@blood-magic-contracts-20']
---

# blood_magic: AW027 and AW030: Evaporation and Full Stomach

Evaporation flood-fills air and spectral containers in a (2r+1) cube (r from the block below: 10, 30, 20, 15 or 10), removes the containers, syphons once, stone inactive (one shot): the fill is budgeted per tick. Full Stomach eats one food per player every 20 ticks (saturation only, hunger not raised: quirk kept). Build the Ritual impl(s) in the file named by the ticket (its module exists from scaffold with a register fn; the framework registry calls it). AW027 Song of Evaporation: activation 20000 LP, refresh 0 LP, crystal 1, period every tick. AW030 Requiem of the Satiated Stomach: activation 100000 LP, refresh 100 LP, crystal 1, period every 20 world ticks.  Acts only: return Act values (core-acts carries them out); no engine call. Area scans are budgeted per tick and resume next tick; may_change(owner, pos) before any block changes; LP through the network, never EU; the original quirks stay and are named in the contract. Done: make contract-check clean for AW027, AW030; their scenarios pass at their levels.

Size: ~180k tokens.
Covers: ritual_evaporation, ritual_full_stomach
Read first: spec Framework, AW027Evaporation, AW030FullStomach
Java: RitualEffectEvaporation#performEffect, RitualEffectFullStomach#performEffect
Files: mods/blood_magic/src/ritual/late.rs
