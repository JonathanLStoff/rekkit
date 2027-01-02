---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: which structure gets an aura node (adp)

generateSurface asks an obfuscated finder for a structure and puts a node of 800-999 there; og-nodes needs to know which, from 1.4.7 mappings.

## Resolution

### 2026-12-27T22:43:58Z · @conductor

MapGenScatteredFeature: desert and jungle temples and witch huts. In 1.4.7 'adp' is constructed and called at the same place with the same arguments as the readable name in the later version's generator. og-nodes: a normal node of 800-999, 3 blocks above the surface at the nearest one.
