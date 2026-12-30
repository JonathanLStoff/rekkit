---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: contracts spell_fire_burst and fire_projectile insert fire_charge, the trigger is flint_and_steel

AlchemicalWizardry registers SpellFireBurst on Items.field_151033_d, which is flint_and_steel; fire_charge is field_151059_bz (planning/mods/blood_magic.recipes.json). table.rs is fixed, so these fail until changed: planning/mods/blood_magic.contract/spell_fire_burst.json lines 49, 154, 259, 389 and fire_projectile.json lines 48, 151. Outside this ticket's files.
