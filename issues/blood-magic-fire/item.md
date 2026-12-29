---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:spells-impact-fire-proj
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-spell', '@blood-magic-core', '@blood-magic-contracts-21', '@blood-magic-contracts-22']
---

# blood_magic: Fire projectile impacts (4)

Impact bodies: one function per Java class (impactEffects/<element>/<class>). Each returns core-world Acts (no engine call); P = power enhancements, Q = potency; cost enhancements are not used by impact bodies. Keep the block loops' skips (air and fluids) and the smash and removal order the spec gives. Block changes check may_change(owner, pos) first. Put the functions in the file named in files, keyed by (modifier, paradigm) and registered in impact/mod.rs (already dispatched by spells-chain). Numbers come from the spec section; read the Java only where the spec leaves a detail out. Classes: ProjectileDefaultFire, ProjectileDefensiveFire, ProjectileEnvironmentalFire (per tick), ProjectileOffensiveFire. The fire-block field name in the spec is unverified: find the vanilla block it means before you write it. Done: the impact functions compile and the spell scenarios for these classes at L3 pass (contract-check MOD=blood_magic clean for the spell features they serve).

Size: ~110k tokens.
Read first: spec Impact bodies: Earth and Fire, projectile and self (impactEffects/earth, fire)
Java: ProjectileDefaultFire, ProjectileDefensiveFire, ProjectileEnvironmentalFire, ProjectileOffensiveFire
Files: mods/blood_magic/src/spell/impact/fire_proj.rs
