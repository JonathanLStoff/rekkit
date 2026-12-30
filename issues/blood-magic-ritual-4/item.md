---
created: 2026-12-28
updated: 2026-12-29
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

## Comments

### 2026-12-30T03:48:34Z · @domain-builder

[domain-builder] partial: Ritual dismantler: the hook already existed; added the owner's may_change check before each stone is removed, stones handed back one by one (a large layout exceeds one stack), and the original's missing tooltip. Code complete; the 3 scenarios are unplayed.
Files: mods/blood_magic/hooks/src/glue/ritual_tools.rs, planning/mods/blood_magic.contract/ritual_dismantler.json
Checked: hooks-cargo check and clippy pass; domain crate cargo test (0 tests exist) and clippy pass; contract-check 0 problems; check-mods OK (existing warning: hooks do not register rekkit_hooks::logging). UNPLAYED: 'dismantler removes the water layout' (L3, now also expects slot 1 = 4 ritual stones), 'ritual_dismantler: max stack 1' (L2), 'ritual_dismantler: sprite' (L2). No scenario covers the tooltip, a protected area or a turned layout. Java read: energy per stone 0, stack 1, no durability. Differences from the original: (1) when several layouts match, the largest wins (same as activate(); the original's is HashMap order); (2) the matched facing is used for a ritual never activated (the original used the unturned one and missed stones); (3) stones go straight into the inventory, dropped at the feet when full, instead of item entities at the player. No shared-crate change needed.
