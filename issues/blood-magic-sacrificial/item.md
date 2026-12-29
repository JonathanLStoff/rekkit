---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:altar-knife-dagger
- mod:blood_magic
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@blood-magic-self', '@blood-magic-acts', '@blood-magic-contracts', '@blood-magic-contracts-2']
---

# blood_magic: Sacrificial knife and Dagger of Sacrifice: items and use

hooks/src/glue/sacrifice.rs: knife right-click without the flag: 2 HP cost (creative players skip the cost, not the fill), fills an altar in the player's box with 200 LP (20 with Soul Fray), then startCycle. The flagged knife starts a use and calls sacrificePlayerHealth on finish. Dagger hit on a mob: amount 500 default, villager 2000, slime 150, enderman 200, animal 250; skips players, children, bosses, hoard demons and health < 0.5; a mob with no altar in range survives; with one, it is killed. Creative knife and dagger: read their classes. Done: contract-check is clean for the three ids and their scenarios at their levels pass.

Size: ~150k tokens.
Covers: sacrificial_knife, creative_sacrificial_knife, dagger_of_sacrifice, sacrificial_knife_use, dagger_of_sacrifice_mobs
Read first: spec Sacrificial knife (`common/items/SacrificialDagger.java`, registry name "sacrificialKnife", field sacrificialDagger), Dagger of Sacrifice (`common/items/DaggerOfSacrifice.java`, extends EnergyItems; registry "daggerOfSacrifice")
Java: SacrificialDagger#func_77659_a, DaggerOfSacrifice#func_77644_a
Files: mods/blood_magic/hooks/src/glue/sacrifice.rs
