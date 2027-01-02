---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: Smite and Bane of Arthropods ignore the entity type tags

Smite V does the same 5.52 to thaumrust_3:angry_zombie as no enchantment, though the mod puts it in #minecraft:zombies. mobs/gear.rs undead() and legacy_combat.rs undead() are fixed species lists. A player's modern hit goes through horizon-items enchant.rs entity_matches, which does read Enchantments.entity_tags, so check whether a mod's entity types reach that table. Once fixed, remove smite_extra from thaumrust_3's zombies.rs.
