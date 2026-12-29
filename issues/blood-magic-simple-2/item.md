---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:spells-simple-b
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-simple', '@blood-magic-spell', '@blood-magic-contracts-21', '@blood-magic-contracts-22']
---

# blood_magic: Simple spells B: Lightning Bolt, Teleport, Watery Grave, Wind Gust

Simple spell held on an item (HomSpell): the paradigm index 0..3 (ranged, melee, defensive, environmental) is kept on the item; sneak plus use cycles it and does nothing else; a normal use checks owner and not sneaking, pays the item's energy (creative players skip it) and runs the effect. Energies in the setEnergies order (ranged, melee, defensive, environmental). The held item's registry id is not in the spec: find it (java-outline GREP=HomSpell) and report it if it is not in features.json. Keep every quirk the spec names. Energies per use: Lightning Bolt 75 / 200 / 700 / 700 (the owner check is inverted in its ranged and melee uses: keep it); Teleport 500 / 300 / 500 / 1000 (inverted owner check in all four uses: keep it); Watery Grave 250 / 350 / 500 / 750 (inverted in all four); Wind Gust 300 / 400 / 300 / 500. Done: make contract-check MOD=blood_magic clean for these features; L3 scenarios per use pass. Hooks check the blood_magic: namespace first. Contract ids follow planning/mods/blood_magic.contract*/.

Size: ~120k tokens.
Covers: spell_lightning_bolt, spell_teleport, spell_watery_grave, spell_wind_gust
Read first: spec Simple spells (common/spell/simple), HomSpell trigger items (AlchemicalWizardry 1434-1442)
Java: SpellLightningBolt, SpellTeleport, SpellWateryGrave, SpellWindGust
Files: mods/blood_magic/src/spell/simple/lightning_bolt.rs, mods/blood_magic/src/spell/simple/teleport.rs, mods/blood_magic/src/spell/simple/watery_grave.rs, mods/blood_magic/src/spell/simple/wind_gust.rs, mods/blood_magic/hooks/src/glue/spell_items.rs
