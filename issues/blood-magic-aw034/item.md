---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:rituals_b-late-crafting
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-ritual', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-aw033', '@blood-magic-contracts-19', '@blood-magic-contracts-20']
---

# blood_magic: AW034: Rhythm of the Beating Anvil

Runs every tick if potentia is present, else every 4 ticks; reads the 3x3 grid from the inventories around the stone (slot by stone direction). A failed craft sets didLastCraftFail. Crafting consumes first, then produces (no duplication): the output takes the whole stack or nothing; container items are replaced, the others lose one per use. Build the Ritual impl(s) in the file named by the ticket (its module exists from scaffold with a register fn; the framework registry calls it). AW034 Rhythm of the Beating Anvil: activation 15000 LP, refresh 10 LP, crystal 1, period every tick if potentia, else every 4 ticks.  Acts only: return Act values (core-acts carries them out); no engine call. Area scans are budgeted per tick and resume next tick; may_change(owner, pos) before any block changes; LP through the network, never EU; the original quirks stay and are named in the contract. Done: make contract-check clean for AW034; their scenarios pass at their levels.

Size: ~200k tokens.
Covers: ritual_crafting
Read first: spec Framework, AW034Crafting
Java: RitualEffectCrafting#performEffect, RitualEffectCrafting#getRitualComponentList
Files: mods/blood_magic/src/ritual/late.rs
