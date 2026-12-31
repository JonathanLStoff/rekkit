---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: startup warnings fail the e2e game log check (sky shaders without @invariant, minecraft:ambient_entity_effect)

6 of the 7 errors of the same run: 5 wgpu validation warnings (vs_sky three times, vs_sunrise_depth, vs_stars) and 1 'ignoring minecraft:ambient_entity_effect: no such vanilla particle in this version'. They come at startup, from the client and not from the mound, and make e2e-mod exits 1 though every scenario passes. Whether other mods' runs have them too was not checked.
