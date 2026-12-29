---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:spells-impact-fire-tool
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-spell', '@blood-magic-core', '@blood-magic-contracts-21', '@blood-magic-contracts-22']
---

# blood_magic: Fire tool impacts (3)

Impact bodies: one function per Java class (impactEffects/<element>/<class>). Each returns core-world Acts (no engine call); P = power enhancements, Q = potency; cost enhancements are not used by impact bodies. Keep the block loops' skips (air and fluids) and the smash and removal order the spec gives. Block changes check may_change(owner, pos) first. Put the functions in the file named in files, keyed by (modifier, paradigm) and registered in impact/mod.rs (already dispatched by spells-chain). Numbers come from the spec section; read the Java only where the spec leaves a detail out. Classes: ToolDefaultFire (drops smelted), ToolOffensiveFire (left click, 3+4P seconds, returns 10(1+P) x 0.85^C), ToolEnvironmentalFire (on break, chance 0.35+0.15Q, returns cost 250(1-0.1P) x 0.85^C). ToolDefensiveFire has no impact body: CSE only. The cost returns: check their caller in the tool ticket (spells-mace) and say what you find. Done: the impact functions compile and the spell scenarios for these classes at L3 pass (contract-check MOD=blood_magic clean for the spell features they serve).

Size: ~100k tokens.
Read first: spec Impact bodies: Earth and Fire melee and tool (part 2; Earth tool digSurroundingArea and ToolOffensiveEarth#isMundaneBlock: see below)
Java: ToolDefaultFire, ToolOffensiveFire, ToolEnvironmentalFire
Files: mods/blood_magic/src/spell/impact/fire_tool.rs
