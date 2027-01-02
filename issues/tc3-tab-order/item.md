---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:asset-smith
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the metal clusters' place in the creative tab, six node sheets in the wrong folder

# thaumrust_3: the metal clusters' place in the creative tab, six node sheets in the wrong folder

1. ItemNugget#a:20-44 adds the tin, silver and lead native clusters right after copper. `content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json` has them near its end, after the wisp essences: move the three lines after `native_copper_cluster` (they only show when the metal is there).
2. The nodes' pipelines (`aura_render.rs`) sample `thaumrust_3:block/<name>`, but `aura_1`, `aura_2`, `aura_3`, `pure`, `chaos` and `aura_lock` may be only in `content/assets/thaumrust_3/textures/particle`. Look first where they are now; if so, move the six PNGs to `textures/block` and change their six `out` paths in `asset-map.json` (no user of the particle copies was found; check again).

Acceptance: `make check-mods MOD=thaumrust_3 COMPLETE=1`, `make contract-check MOD=thaumrust_3 OWNER=asset-smith` and `make agent-gate MOD=thaumrust_3` pass.

owns: mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab, mods/thaumrust_3/content/assets/thaumrust_3/textures, mods/thaumrust_3/content/asset-map.json

## Comments

### 2026-12-28T23:31:27Z · @asset-smith

[asset-smith] done: Tin, silver and lead clusters now follow copper in the creative tab; the six node sheets are only in textures/block.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json, mods/thaumrust_3/asset-map.json, mods/thaumrust_3/content/assets/thaumrust_3/textures/particle/aura_1.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/particle/aura_2.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/particle/aura_3.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/particle/pure.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/particle/chaos.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/particle/aura_lock.png
The block/ copies and their asset-map entries already existed, byte-identical to the particle ones, so nodes were not missing textures. Removed the six particle PNGs (no user found in hooks, src, native, tests, particles, models, shaders) and merged each pair of asset-map entries into one with the block path and the original drawing note. The ticket names content/asset-map.json; the file is mods/thaumrust_3/asset-map.json. contract-check OWNER=asset-smith, check-mods COMPLETE=1 and agent-gate all passed. Not checked in game. TEXTURES: 0 new, 6 duplicates removed. SOUNDS: 0. UNMAPPED: none. GENERATED: none.

## Resolution

### 2026-12-28T23:31:27Z · @conductor

Tin, silver and lead clusters now follow copper in the creative tab; the six node sheets are only in textures/block.
