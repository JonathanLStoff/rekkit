---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:rituals_b-wards-expulsion-supression
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-ritual', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-contracts-19', '@blood-magic-contracts-20']
---

# blood_magic: AW021 and AW022: Expulsion and Supression

Area mob effects on the stone's range: Expulsion pushes mobs out, Supression holds them back. Keep the original's range and syphon numbers from the spec. Build the Ritual impl(s) in the file named by the ticket (its module exists from scaffold with a register fn; the framework registry calls it). AW021 Aura of Expulsion: activation 1000000 LP, refresh 1000 LP, crystal 1, period every tick. AW022 Dome of Supression: activation 10000 LP, refresh 2 LP, crystal 1, period every tick (one horizontal layer per tick; radius grows per run).  Acts only: return Act values (core-acts carries them out); no engine call. Area scans are budgeted per tick and resume next tick; may_change(owner, pos) before any block changes; LP through the network, never EU; the original quirks stay and are named in the contract. Done: make contract-check clean for AW021, AW022; their scenarios pass at their levels.

Size: ~150k tokens.
Covers: ritual_expulsion, ritual_supression
Read first: spec Framework, AW021Expulsion, AW022Supression
Java: RitualEffectExpulsion#performEffect, RitualEffectSupression#performEffect
Files: mods/blood_magic/src/ritual/wards.rs
