---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:spells-impact-earth-melee
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-spell', '@blood-magic-core', '@blood-magic-contracts-21', '@blood-magic-contracts-22']
---

# blood_magic: Earth melee and tool impacts (4 melee, 2 tool)

Impact bodies: one function per Java class (impactEffects/<element>/<class>). Each returns core-world Acts (no engine call); P = power enhancements, Q = potency; cost enhancements are not used by impact bodies. Keep the block loops' skips (air and fluids) and the smash and removal order the spec gives. Block changes check may_change(owner, pos) first. Put the functions in the file named in files, keyed by (modifier, paradigm) and registered in impact/mod.rs (already dispatched by spells-chain). Numbers come from the spec section; read the Java only where the spec leaves a detail out. Melee classes: MeleeDefaultEarth (centred, falling-block entities), MeleeDefensiveEarth (teleposer-style swap), MeleeEnvironmentalEarth (dust drops x3), MeleeOffensiveEarth (smash). Tool classes: ToolEnvironmentalEarth (dig area, DigAreaEffect), ToolOffensiveEarth (drops filter by mundane list). ToolDefaultEarth and ToolDefensiveEarth have no impact body: they only set dig speed (CSE), keep that. Done: the impact functions compile and the spell scenarios for these classes at L3 pass (contract-check MOD=blood_magic clean for the spell features they serve).

Size: ~150k tokens.
Read first: spec Impact bodies: Earth and Fire melee (impactEffects/earth, fire; part 1), Impact bodies: Earth and Fire melee and tool (part 2; Earth tool digSurroundingArea and ToolOffensiveEarth#isMundaneBlock: see below)
Java: MeleeDefaultEarth, MeleeDefensiveEarth, MeleeEnvironmentalEarth, MeleeOffensiveEarth, ToolEnvironmentalEarth, ToolOffensiveEarth
Files: mods/blood_magic/src/spell/impact/earth_melee.rs
