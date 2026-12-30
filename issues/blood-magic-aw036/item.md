---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:rituals_b-late-sphere
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-ritual', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-aw034', '@blood-magic-teleposer', '@blood-magic-contracts-19', '@blood-magic-contracts-20']
---

# blood_magic: AW036: Blood of the New Moon

Every tick, one swap per run at most. Cursor stored in the custom tag (hasWorked); a walk that ends sets the stone inactive. Each swap goes through the teleposer's swap (the sigils lane owns the teleposer: open) and may_change before the block changes. Build the Ritual impl(s) in the file named by the ticket (its module exists from scaffold with a register fn; the framework registry calls it). AW036 Blood of the New Moon: activation 10000 LP, refresh 0 LP, crystal 2, period every tick.  Acts only: return Act values (core-acts carries them out); no engine call. Area scans are budgeted per tick and resume next tick; may_change(owner, pos) before any block changes; LP through the network, never EU; the original quirks stay and are named in the contract. Done: make contract-check clean for AW036; their scenarios pass at their levels.

Size: ~190k tokens.
Covers: ritual_sphere_island
Read first: spec Framework, AW036SphereIsland
Java: RitualEffectSphereCreator#performEffect, RitualEffectSphereCreator#getLastPosition
Files: mods/blood_magic/src/ritual/late.rs
