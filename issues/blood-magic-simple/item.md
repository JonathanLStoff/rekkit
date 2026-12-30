---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:spells-simple-a
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-spell-9', '@blood-magic-spell-7', '@blood-magic-spell', '@blood-magic-contracts-21', '@blood-magic-contracts-22']
---

# blood_magic: Simple spells A: Earth Bender, Explosions, Fire Burst, Frozen Water, Holy Blast

Simple spell held on an item (HomSpell): the paradigm index 0..3 (ranged, melee, defensive, environmental) is kept on the item; sneak plus use cycles it and does nothing else; a normal use checks owner and not sneaking, pays the item's energy (creative players skip it) and runs the effect. Energies in the setEnergies order (ranged, melee, defensive, environmental). The held item's registry id is not in the spec: find it (java-outline GREP=HomSpell) and report it if it is not in features.json. Keep every quirk the spec names. Energies per use: Earth Bender 100 / 150 / 350 / 200; Explosions 400 / 500 / 1900 / 1500 (its use returns null, not the item: keep it); Fire Burst 100 / 300 / 400 / 100; Frozen Water 100 / 200 / 150 / 100; Holy Blast 100 / 300 / 500 / 400. Done: make contract-check MOD=blood_magic clean for these features; L3 scenarios per use (ranged, melee, defensive, environmental) pass. Hooks check the blood_magic: namespace first. Contract ids follow planning/mods/blood_magic.contract*/. The LP is drawn twice: the cost first (no LP, no cast), then the value castSpell returns, whose failure is ignored: keep that quirk, never below 0 LP.

Size: ~150k tokens.
Covers: spell_earth_bender, spell_explosions, spell_fire_burst, spell_frozen_water, spell_holy_blast
Read first: spec Simple spells (common/spell/simple), HomSpell trigger items (AlchemicalWizardry 1434-1442)
Java: SpellEarthBender, SpellExplosions, SpellFireBurst, SpellFrozenWater, SpellHolyBlast
Files: mods/blood_magic/src/spell/simple/earth_bender.rs, mods/blood_magic/src/spell/simple/explosions.rs, mods/blood_magic/src/spell/simple/fire_burst.rs, mods/blood_magic/src/spell/simple/frozen_water.rs, mods/blood_magic/src/spell/simple/holy_blast.rs, mods/blood_magic/hooks/src/glue/spell_items.rs
