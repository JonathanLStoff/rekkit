---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: paradigm cast effects not ported (projectile spawn, self, melee, tool)

src/spell/paradigm.rs is a placeholder; cast_ported returns false, so a crystal cast never runs. Java: SpellParadigmProjectile/Self/Melee/Tool castSpell.
