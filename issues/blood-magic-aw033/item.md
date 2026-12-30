---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:rituals_b-late-stalling
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-ritual', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-aw031', '@blood-magic-contracts-19', '@blood-magic-contracts-20']
---

# blood_magic: AW033: Duet of the Fused Souls

Every 20 ticks: beacon at (x, y+5, z) with levels >= 4; every player within 100 horizontal and 100 vertical whose network can syphon refresh gets the omega stalling 100 (OmegaRegistry paradigm from the armour lane, so armour-omega is a dependency). Syphon is (int) refresh x min(cost per tick, 1). Build the Ritual impl(s) in the file named by the ticket (its module exists from scaffold with a register fn; the framework registry calls it). AW033 Duet of the Fused Souls: activation 15000000 LP, refresh 5000 LP, crystal 2, period every 20 world ticks.  Acts only: return Act values (core-acts carries them out); no engine call. Area scans are budgeted per tick and resume next tick; may_change(owner, pos) before any block changes; LP through the network, never EU; the original quirks stay and are named in the contract. Done: make contract-check clean for AW033; their scenarios pass at their levels.

Size: ~150k tokens.
Covers: ritual_stalling
Read first: spec Framework, AW033Stalling
Java: RitualEffectOmegaStalling#performEffect
Files: mods/blood_magic/src/ritual/late.rs
