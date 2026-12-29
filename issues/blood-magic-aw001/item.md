---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:rituals_a-world-fluids
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-ritual', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-contracts-17', '@blood-magic-contracts-18']
---

# blood_magic: AW001 and AW002: Water and Lava

Hydrates soil, drowns non-player entities in range (offensa spares players), fills; Lava sets Fire Fuse on the range and costs LP per hit. Build the Ritual impl(s) in the file named by the ticket (its module exists from scaffold with a register fn; the framework registry calls it). AW001 Ritual of the Full Spring: activation 500 LP, refresh 25 LP, crystal 1, period every tick. AW002 Serenade of the Nether: activation 10000 LP, refresh 500 LP, crystal 1, period every tick.  Acts only: return Act values (core-acts carries them out); no engine call. Area scans are budgeted per tick and resume next tick; may_change(owner, pos) before any block changes; LP through the network, never EU; the original quirks stay and are named in the contract. Done: make contract-check clean for AW001, AW002; their scenarios pass at their levels.

Size: ~150k tokens.
Covers: ritual_water, ritual_lava
Read first: spec Framework, AW001 Ritual of the Full Spring (Water), tier 1, AW002 Serenade of the Nether (Lava), tier 1
Java: RitualEffectWater#performEffect, RitualEffectLava#performEffect
Files: mods/blood_magic/src/ritual/world.rs
