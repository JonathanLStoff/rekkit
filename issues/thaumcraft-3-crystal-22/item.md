---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: crystal clusters and the crystal core give off no sparkles

BlockCrystal.java:39-55 makes a sparkle at one display tick in 6 (one in 4 for the core, higher up by its speed) in the crystal's colour, random for the mixed cluster and the core. mods/thaumrust_3/hooks/src/lib.rs:643-650 (block_animate_tick) has nothing for these blocks, and neither crystal_cluster.rs, crystal_core.rs nor render_crystals.rs makes them. The capacitor has none in the original either. The contracts of the clusters and the core have no scenario for it.

## Resolution

### 2026-12-29T07:30:52Z · @conductor

Taken up in the tc3-late-* and tc3-recheck-a2/a3/b2/b3 tickets.
