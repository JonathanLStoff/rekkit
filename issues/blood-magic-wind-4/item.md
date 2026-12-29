---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:spells-impact-wind-melee
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-spell', '@blood-magic-core', '@blood-magic-contracts-21', '@blood-magic-contracts-22']
---

# blood_magic: Wind melee impacts (4 melee, 3 tool)

Impact bodies: one function per Java class (impactEffects/<element>/<class>). Each returns core-world Acts (no engine call); P = power enhancements, Q = potency; cost enhancements are not used by impact bodies. Keep the block loops' skips (air and fluids) and the smash and removal order the spec gives. Block changes check may_change(owner, pos) first. Put the functions in the file named in files, keyed by (modifier, paradigm) and registered in impact/mod.rs (already dispatched by spells-chain). Numbers come from the spec section; read the Java only where the spec leaves a detail out. Melee: MeleeDefaultWind (pull -(0.5+0.7P)), MeleeDefensiveWind (upward 0.5+0.5P), MeleeEnvironmentalWind (items within 5Q+3 collected), MeleeOffensiveWind (push at 1+P). Tool: ToolDefensiveWind, ToolEnvironmentalWind (items within 0.5 + P(P+1)/2), ToolOffensiveWind (returns 100(0.5Q+1)(P+1) x 0.85^C; the caller is not read, so say what you find). ToolDefaultWind has no body. Done: the impact functions compile and the spell scenarios for these classes at L3 pass (contract-check MOD=blood_magic clean for the spell features they serve).

Size: ~150k tokens.
Read first: spec Impact bodies: Wind (impactEffects/wind, 14 of 16 read; ProjectileDefensiveWind and ToolDefaultWind absent)
Java: MeleeDefaultWind, MeleeDefensiveWind, MeleeEnvironmentalWind, MeleeOffensiveWind, ToolDefensiveWind, ToolEnvironmentalWind, ToolOffensiveWind
Files: mods/blood_magic/src/spell/impact/wind_melee.rs
