---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:spells-paradigms
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-paradigm', '@blood-magic-spell-2', '@blood-magic-spell-5', '@blood-magic-spell-7', '@blood-magic-spell', '@blood-magic-soul-2', '@blood-magic-acts', '@blood-magic-soul-3']
---

# blood_magic: Paradigm casting: projectile, self, melee, tool (engine side for block and projectile)

Casting in paradigm.rs (pure): the chain's order is castSpell reads its paradigm, runs the chain (modifySpellParadigm), applies the effects, then casts. Projectile: pay the cost (core-network syphon, before the spawn), then spawn one spell projectile with the buffered effects (glue/projectile.rs). Self: apply the effects first (so enhancements count), pay, then run each self effect. Melee: pay, run entity effects and world effects (world effects server side only). Tool: server side only; pay, prepare the tool from the crystal, put it in held slot 0 and run onSummonTool (the item side is spells-mace). The paid cost is LP from the owner's soul network, never EU or RF. The open question on a failed syphon (does the spell still run) is in the spec: read SoulNetworkHandler's syphon path in the Java and keep what it does. Done: make contract-check MOD=blood_magic clean for the four spell_paradigm_* features; L3 (cost paid, effects applied) and L4 (LP powers the cast) scenarios pass. Hooks check the blood_magic: namespace first. Contract ids follow planning/mods/blood_magic.contract*/.

Size: ~150k tokens.
Covers: spell_paradigm_projectile, spell_paradigm_self, spell_paradigm_melee, spell_paradigm_tool
Read first: spec Paradigms (api/spell; Particle Generator = projectile, Self Augmentator = self, Melee Aggregator = melee, Tool Forger = tool)
Java: TESpellParadigmBlock#castSpell, EntitySpellProjectile#onImpact
Files: mods/blood_magic/src/spell/paradigm.rs, mods/blood_magic/hooks/src/glue/spell.rs, mods/blood_magic/hooks/src/glue/projectile.rs
