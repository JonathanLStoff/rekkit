---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: cinnabar and amber must also generate in flat worlds that have features off

ThaumcraftWorldGenerator#generateSurface:178-200 has no flat check, and the world_generation contract expects cinnabar in a flat world. Horizon's flat_without_features (generator.rs) says no biome feature decorates a superflat world with features off, so the biome modifiers do not reach it. Native code should run the two ore steps there, without doubling them where the biome modifier applies.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Now part of tc3-content-loose-3.
