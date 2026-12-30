---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:altar-sacrifice
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-altar-3', '@blood-magic-altar-4', '@blood-magic-altar-6']
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Self-sacrifice with incense (PlayerSacrificeHandler)

src/altar/sacrifice.rs: sacrificePlayerHealth is refused while Soul Fray (400 ticks) is active, needs incense >= 0 and health > max/10. LP = int((health - max/10) x 100 x (1 + incense x 0.001)). It finds an altar in x and z within 2, y from -2 to +1, and calls sacrificialDaggerCall(LP, false) then startCycle. Only if an altar is found: health = max/10, incense = 0, Soul Fray for 400 ticks, returns true; with no altar nothing happens. Done: the LP and the refusals match a test set and the crate builds; covers the feature, no contract id.

Size: ~120k tokens.
Covers: self_sacrifice_incense
Read first: spec Self-sacrifice with incense (`api/sacrifice/PlayerSacrificeHandler.java`), Dagger of Sacrifice (`common/items/DaggerOfSacrifice.java`, extends EnergyItems; registry "daggerOfSacrifice")
Java: PlayerSacrificeHandler#sacrificePlayerHealth
Files: mods/blood_magic/src/altar/sacrifice.rs, mods/blood_magic/src/altar/mod.rs

## Comments

### 2026-12-29T23:36:44Z · @domain-builder

[domain-builder] done: Self-sacrifice rule moved into the domain crate and checked against the Java; the knife is now flagged, held like a bow and sacrifices on release (it fired on the click before). Not played in the game.
Files: mods/blood_magic/src/altar/sacrifice.rs, mods/blood_magic/hooks/src/glue/sacrifice.rs, mods/blood_magic/hooks/src/glue/sigil_holding.rs, planning/mods/blood_magic.contract/sacrificial_knife.json, planning/mods/blood_magic.contract/incense_crucible.json
DOMAIN: altar::sacrifice::self_sacrifice(health, max, incense, frayed) -> Option<(lp, health left)> and SOUL_FRAY_TICKS = 400; the formula sat inline in the hooks glue. No unit tests written (as told), cargo test not run.
GLUE FIXED: (1) SacrificialDagger.func_77663_a/77626_a/77661_b/77615_a: a carried knife is marked (enchantment_glint_override, so it also glows as hasEffect does) while its holder has incense; a marked knife has a 72000 tick use with the bow pose and sacrifices in release_using. (2) The creative knife is marked and drawn the same way and does nothing on release, as the original. (3) sigil_holding::set_place made pub(super) and reused; its error text is now generic.
VERIFIED UNCHANGED: the altar box and its order, sacrificialDaggerCall/startCycle, the lockdown buffer, the crucible's radius 5 box, incrementIncense and its caps, one burn tick per raised player, state and comparator. Incense never decays: the original's only writers are incrementIncense and the reset to 0 after a sacrifice (closes the spec's 'incense decay: not read').
CONTRACT: 'flagged knife with no altar in range' expected nothing from a knife flagged by command with no incense, but func_77663_a clears that flag each tick and the click then costs 2 HP; it now raises incense at a crucible first. New scenario: exact LP at 200 incense, incense reset, Soul Fray, refusal of a second sacrifice. Soul Fray is cleared first in the flagged-knife and more-LP scenarios.
CHECKS: domain clippy -D warnings and fmt clean; hooks clippy -D warnings clean; contract-check matches; check-mods OK (existing entity attribute warnings only).
SCENARIOS TO PLAY: all of sacrificial_knife (flagged on an altar, no altar, self-sacrifice at 200 incense, knife costs 2 HP, creative 200 LP), incense_crucible (knife use gives more LP, raises within 5, caps at 200, comparator), byrrus (both), creative_sacrificial_knife.
NO SCENARIO AT ALL: the glow and bow pose of a prepared knife; 20 LP on a plain click under Soul Fray (its attribute is covered only for 200 LP); the creative knife's fill and its no-op when prepared (not in its contract's attributes); a lockdown altar taking self-sacrifice into its input buffer; incense lost on death (depends on the engine dropping the player's persistent data on respawn, not checked).

## Resolution

### 2026-12-29T23:36:44Z · @conductor

Self-sacrifice rule moved into the domain crate and checked against the Java; the knife is now flagged, held like a bow and sacrifices on release (it fired on the click before). Not played in the game
