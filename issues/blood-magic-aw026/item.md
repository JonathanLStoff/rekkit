---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:rituals_b-items-ellipsoid
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-ritual', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-aw020', '@blood-magic-contracts-19', '@blood-magic-contracts-20']
---

# blood_magic: AW026: Focus of the Ellipsoid

Needs an IInventory above with >= 3 slots (sizes in slots 0-2 give xSize, ySize, zSize). Places up to 10 ItemBlocks per run from the inventory below, 5 essence-equivalent (LP) each, resuming from the stored position. Build the Ritual impl(s) in the file named by the ticket (its module exists from scaffold with a register fn; the framework registry calls it). AW026 Focus of the Ellipsoid: activation 25000 LP, refresh 0 LP, crystal 1, period every tick, no world-time gate.  Acts only: return Act values (core-acts carries them out); no engine call. Area scans are budgeted per tick and resume next tick; may_change(owner, pos) before any block changes; LP through the network, never EU; the original quirks stay and are named in the contract. Done: make contract-check clean for AW026; their scenarios pass at their levels.

Size: ~150k tokens.
Covers: ritual_ellipsoid
Read first: spec Framework, AW026Ellipsoid
Java: RitualEffectEllipsoid#performEffect, RitualEffectEllipsoid#getRitualComponentList
Files: mods/blood_magic/src/ritual/items.rs
