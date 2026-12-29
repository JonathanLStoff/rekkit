---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:altar-sacrifice
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-altar-3', '@blood-magic-altar-4', '@blood-magic-altar-6']
---

# blood_magic: Self-sacrifice with incense (PlayerSacrificeHandler)

src/altar/sacrifice.rs: sacrificePlayerHealth is refused while Soul Fray (400 ticks) is active, needs incense >= 0 and health > max/10. LP = int((health - max/10) x 100 x (1 + incense x 0.001)). It finds an altar in x and z within 2, y from -2 to +1, and calls sacrificialDaggerCall(LP, false) then startCycle. Only if an altar is found: health = max/10, incense = 0, Soul Fray for 400 ticks, returns true; with no altar nothing happens. Done: the LP and the refusals match a test set and the crate builds; covers the feature, no contract id.

Size: ~120k tokens.
Covers: self_sacrifice_incense
Read first: spec Self-sacrifice with incense (`api/sacrifice/PlayerSacrificeHandler.java`), Dagger of Sacrifice (`common/items/DaggerOfSacrifice.java`, extends EnergyItems; registry "daggerOfSacrifice")
Java: PlayerSacrificeHandler#sacrificePlayerHealth
Files: mods/blood_magic/src/altar/sacrifice.rs, mods/blood_magic/src/altar/mod.rs
