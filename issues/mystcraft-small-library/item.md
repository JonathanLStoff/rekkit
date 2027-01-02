---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:structure_gen-small-library
- mod:mystcraft
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@mystcraft-mystcraft-caves', '@mystcraft-contracts-caves', '@mystcraft-contracts-b-32']
---

# mystcraft: Small library scattered feature

Place a 10x10x10 rotated library at ground level on a 32-block grid with 8-block minimum gap, using the distance key. One chest at local (4,1,2) rolls 4 to 8 items from the mystcraft treasure table. Five lectern spots (6,2,2), (8,2,4), (8,2,5), (8,2,6), (6,2,8) are placed when inside the box; each has a 60 percent chance of one table item, rerolled until the lectern accepts it. Done: level 4 scenario places a library and finds its lecterns with books (expect_blocks).

Size: ~150k tokens.
Covers: small_library
Read first: spec World generation & resources
Java: ComponentScatteredFeatureSmallLibrary#a, ComponentScatteredFeatureMyst#shouldBuildHere, MapGenScatteredFeatureMyst#a
Files: mods/mystcraft/hooks/src/worldgen/library.rs, mods/mystcraft/hooks/src/worldgen/mod.rs
