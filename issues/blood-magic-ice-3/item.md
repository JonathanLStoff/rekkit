---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:spells-impact-ice-melee
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-spell', '@blood-magic-core', '@blood-magic-contracts-21', '@blood-magic-contracts-22']
---

# blood_magic: Ice melee and tool impacts (4 melee, 2 tool)

Impact bodies: one function per Java class (impactEffects/<element>/<class>). Each returns core-world Acts (no engine call); P = power enhancements, Q = potency; cost enhancements are not used by impact bodies. Keep the block loops' skips (air and fluids) and the smash and removal order the spec gives. Block changes check may_change(owner, pos) first. Put the functions in the file named in files, keyed by (modifier, paradigm) and registered in impact/mod.rs (already dispatched by spells-chain). Numbers come from the spec section; read the Java only where the spec leaves a detail out. Melee: MeleeDefaultIce (hurt-resistant time minus Q+1), MeleeDefensiveIce (compass strip ice at range Q+1), MeleeEnvironmentalIce (P+1 snowballs), MeleeOffensiveIce (upward velocity 0.3P+0.9). Tool: ToolDefaultIce (slow 200 ticks, returns 0), ToolDefensiveIce (cube 2P+2 by 3P+2, slow then freeze). No ToolEnvironmentalIce or ToolOffensiveIce body is named in the spec: check the Java for one; if it is there, add it; if not, the cost row stands alone. Done: the impact functions compile and the spell scenarios for these classes at L3 pass (contract-check MOD=blood_magic clean for the spell features they serve).

Size: ~130k tokens.
Read first: spec Impact bodies: Ice (impactEffects/ice, all 16 read)
Java: MeleeDefaultIce, MeleeDefensiveIce, MeleeEnvironmentalIce, MeleeOffensiveIce, ToolDefaultIce, ToolDefensiveIce
Files: mods/blood_magic/src/spell/impact/ice_melee.rs
