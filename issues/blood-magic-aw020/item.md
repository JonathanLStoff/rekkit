---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:rituals_b-items-ballad-zephyr
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-ritual', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-aw019', '@blood-magic-alchemy', '@blood-magic-contracts-19', '@blood-magic-contracts-20']
---

# blood_magic: AW020 and AW023: Ballad of Alchemy and Zephyr

Ballad of Alchemy uses the alchemy recipes (key alchemy-recipes) to brew from the reagent items. Zephyr pulls item entities in range into the inventory. Build the Ritual impl(s) in the file named by the ticket (its module exists from scaffold with a register fn; the framework registry calls it). AW020 Ballad of Alchemy: activation 20000 LP, refresh 10 LP, crystal 1, period every tick; the input refill branch runs every 10 ticks when nothing m. AW023 Call of the Zephyr: activation 25000 LP, refresh 5 LP, crystal 1, period every tick.  Acts only: return Act values (core-acts carries them out); no engine call. Area scans are budgeted per tick and resume next tick; may_change(owner, pos) before any block changes; LP through the network, never EU; the original quirks stay and are named in the contract. Done: make contract-check clean for AW020, AW023; their scenarios pass at their levels.

Size: ~190k tokens.
Covers: ritual_ballad_of_alchemy, ritual_zephyr
Read first: spec Framework, AW020BalladOfAlchemy, AW023Zephyr
Java: RitualEffectAutoAlchemy#performEffect, RitualEffectItemSuction#performEffect
Files: mods/blood_magic/src/ritual/items.rs
