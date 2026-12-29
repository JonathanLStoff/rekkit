---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:ritual_core-dismantler
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-ritual-3', '@blood-magic-six', '@blood-magic-contracts-3', '@blood-magic-contracts-4']
---

# blood_magic: Ritual dismantler: breaks a ritual stone at a master stone

Ritual dismantler (ItemRitualDismantler, EnergyItems): breakRitualStoneAtMasterStone (42-73) breaks a ritual stone at a master stone and returns it. may_change(owner, pos) before the break. Done: make contract-check clean for ritual_dismantler; its scenarios pass at their levels.

Size: ~110k tokens.
Covers: ritual_dismantler
Read first: spec Blood Magic: item registry (slice: items)
Java: ItemRitualDismantler#func_77648_a, ItemRitualDismantler#breakRitualStoneAtMasterStone
Files: mods/blood_magic/src/ritual/mod.rs, mods/blood_magic/hooks/src/glue/ritual_items.rs
