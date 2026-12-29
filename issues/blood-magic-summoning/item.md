---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:demons-summon
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-arcane', '@blood-magic-meteor', '@blood-magic-demon', '@blood-magic-soul-2', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
---

# blood_magic: Summoning with the registry and orb levels

Each registration is ring1, ring2, ring3, amountUsed 0 and orbLevel (level 4 for most, 5 for Bile Demon and Winged Fire Demon). The summon uses the owner's orb and LP through core-network (cost 0 in every registration, so the check is level only). Lookup maps the id to its class; an unknown id gives a pig, as the original. 24 summoned ids (8 mobs, 6 elementals, 10 grunts). Done: make contract-check clean for summoning; its level 1, 4 and 5 scenarios pass.

Size: ~180k tokens.
Covers: summoning
Read first: spec Demon summons (SummoningRegistry, AlchemicalWizardry init lines 1443-1577), Orbs (orbLevel)
Java: SummoningRegistry, SummoningRegistryComponent, SummoningHelper
Files: mods/blood_magic/src/demon/summon.rs, mods/blood_magic/hooks/src/glue/summon.rs
