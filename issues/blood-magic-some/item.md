---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: some 'procedural-quantized' textures are the originals with slight colour noise

default_spell_modifier_all.png and particle_generator_all.png differ from SpellModifierDefault.png and SpellParadigmProjectile.png by at most 10-11 of 255 per channel, with the same silhouette; planning/replaced-assets.json counts them as replaced. Only these and crucible_of_fire_all.png (1405 pixels differ, 4 in transparency) were compared.
