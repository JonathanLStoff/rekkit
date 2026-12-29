---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:rituals_b-late-convocation-symmetry
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-ritual', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-aw027', '@blood-magic-demon-5', '@blood-magic-omega', '@blood-magic-contracts-19', '@blood-magic-contracts-20']
---

# blood_magic: AW031 and AW032: Convocation and Symmetry of the Omega

AW031 depends on the demons lane (demons-village: the demon portal and village). AW032 depends on the armour lane (armour-omega: the omega paradigms and armour). Both stay acts-only: no engine calls. Build the Ritual impl(s) in the file named by the ticket (its module exists from scaffold with a register fn; the framework registry calls it). AW031 Convocation of the Damned: activation 15000000 LP, refresh 0 LP, crystal 10 if isDemonRitualCreativeOnly else 2, period every tick, no world-time gate. AW032 Symmetry of the Omega: activation 15000000 LP, refresh 0 LP, crystal 2, period every 200 world ticks.  Acts only: return Act values (core-acts carries them out); no engine call. Area scans are budgeted per tick and resume next tick; may_change(owner, pos) before any block changes; LP through the network, never EU; the original quirks stay and are named in the contract. Done: make contract-check clean for AW031, AW032; their scenarios pass at their levels.

Size: ~190k tokens.
Covers: ritual_convocation, ritual_symmetry
Read first: spec Framework, AW031Convocation, AW032Symmetry
Java: RitualEffectDemonPortal#performEffect, RitualEffectOmegaTest#performEffect
Files: mods/blood_magic/src/ritual/late.rs
