---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:rituals_b-late-harvest-conduit
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-ritual', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-aw028', '@blood-magic-altar-3', '@blood-magic-contracts-19', '@blood-magic-contracts-20']
---

# blood_magic: AW024 and AW025: Harvest and Cry of the Eternal Soul

Harvest: the harvest handler (outline feature harvest) is this ticket. Conduit scans 2541 cells every tick: budget it per tick (the scan resumes); it fills the last IFluidHandler blood altar with life essence min(essence/2, 10000), sets owner health to 2 when above 2 and fill > 0, syphons 2 x fill. Altar lane key: open. Build the Ritual impl(s) in the file named by the ticket (its module exists from scaffold with a register fn; the framework registry calls it). AW024 Reap of the Harvest Moon: activation 20000 LP, refresh 20 LP, crystal 1, period every 5 world ticks (earlier read). AW025 Cry of the Eternal Soul: activation 2000000 LP, refresh 0 LP, crystal 2, period every tick (no time gate).  Acts only: return Act values (core-acts carries them out); no engine call. Area scans are budgeted per tick and resume next tick; may_change(owner, pos) before any block changes; LP through the network, never EU; the original quirks stay and are named in the contract. Done: make contract-check clean for AW024, AW025; their scenarios pass at their levels.

Size: ~190k tokens.
Covers: ritual_harvest, ritual_conduit, harvest
Read first: spec Framework, AW024Harvest, AW025Conduit
Java: RitualEffectHarvest#performEffect, RitualEffectLifeConduit#performEffect
Files: mods/blood_magic/src/ritual/late.rs
