---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:rituals_a-player-magnet-regen
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-ritual', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-aw008', '@blood-magic-contracts-17', '@blood-magic-contracts-18']
---

# blood_magic: AW009 and AW014: Magnetism and Regeneration

Magnetism swaps the next ore in the radius from y-1 into an empty slot; the radius comes from terrae and orbis terrae (read in the spec). Regeneration gives the potion to living entities in range 15 every 50 ticks (x3 with praesidium). Build the Ritual impl(s) in the file named by the ticket (its module exists from scaffold with a register fn; the framework registry calls it). AW009 Ritual of Magnetism: activation 5000 LP, refresh 50 LP, crystal 1, period every 10 ticks with potentia, else every 40 ticks. AW014 Ritual of Regeneration: activation 25000 LP, refresh 20 LP, crystal 1, period every 50 ticks, on world time % 50 == 0.  Acts only: return Act values (core-acts carries them out); no engine call. Area scans are budgeted per tick and resume next tick; may_change(owner, pos) before any block changes; LP through the network, never EU; the original quirks stay and are named in the contract. Done: make contract-check clean for AW009, AW014; their scenarios pass at their levels.

Size: ~180k tokens.
Covers: ritual_magnetism, ritual_regen
Read first: spec Framework, AW009 Ritual of Magnetism (magnetism), tier 1, AW014 Ritual of Regeneration (regen), tier 1
Java: RitualEffectMagnetic#performEffect, RitualEffectHealing#performEffect
Files: mods/blood_magic/src/ritual/player.rs
