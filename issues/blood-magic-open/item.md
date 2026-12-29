---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: open questions on the custom potions

1) Inhibit logic not in the methods read (onLivingHurtEvent, onEntityDamaged, onLivingJumpEvent, onEntityDeath, onEntityUpdate, omegaUpdateReagentAndHpEvent); 2) Planar Binding not read; 3) Ice cloak target block minecraft:ice assumes Blocks field_150432_aD is ice, unverified; 4) SpellHelper.getEntityBlockVector assumed to be floor of the feet position; 5) getEntitiesInRange assumed to be a box of +-range; 6) DamageSource names in_fire and reciprocation are labels the glue must map to the original sources.
