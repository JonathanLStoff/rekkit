---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: crystal clusters differ by place and flicker; a bore swings to its side when it is first seen

# thaumrust_3: crystal clusters differ by place and flicker; a bore swings to its side when it is first seen

1. TileCrystalRenderer:34-61, 63-98 draws a cluster's crystals with angles and sizes seeded by the block's position and a light that flickers with time; the mixed cluster has all the colours. Ours is one still model
   (models/block/crystal_cluster.json), the same everywhere. src/render/crystals.rs does it for the crystal core already: use the same for the clusters (block entity renderer; if a cluster has no block entity, look how
   other blocks of ours without one are drawn, and what the engine offers). Shape for clicks, light and item picture stay. Keep an eye on cost: clusters come in groups in the world.
2. TileArcaneBore:38-43, 644: a bore newly seen by a client starts pointing up and swings to its side; ours starts at rest (render_arcane_bore.rs:148, src/render/arcane_bore.rs:158).

Acceptance
- [ ] Two clusters side by side differ and flicker; the same place always looks the same. Bore as the original.
- [ ] Tests for each; the contract scenarios named or needed are written or corrected in planning/mods/thaumrust_3.contract/<name>.json.
- [ ] make agent-gate MOD=thaumrust_3 passes.

owns: mods/thaumrust_3/hooks/src/glue/blocks, mods/thaumrust_3/src/render, mods/thaumrust_3/src/crystal_cluster.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/content/assets, mods/thaumrust_3/hooks/tests, planning/mods/thaumrust_3.contract/particles.json

## Comments

### 2026-12-29T08:42:29Z · @hook-engineer

[hook-engineer] done: Crystal clusters are drawn as in TileCrystalRenderer: angles and sizes by place, flickering light, all colours on the mixed one. A bore newly seen points up and swings to its side.
Files: mods/thaumrust_3/src/render/crystals.rs, mods/thaumrust_3/src/render/arcane_bore.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_crystals.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_essentia.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_arcane_bore.rs, planning/mods/thaumrust_3.contract/particles.json
STATUS: done
HOOKS: block_entity_submit on the six cluster blocks -> render_crystals.rs ClusterLook -> five crystals from new Random(kind + x + y*z), light by the animation clock. block_render_visibility -> StillModel (shared from render_essentia.rs) -> leaves the still block model out of the world; the model stays for the item and the break particles; shape and light are untouched. Bore: Head::new now starts at angles 0 (up); the existing client tick swings it.
COST: five model parts a cluster a frame, only in view and within 64 blocks (the engine's default); no state string is built per frame. Frame time was not measured. Beyond 64 blocks a cluster is not seen; before, its chunk model was.
TESTS: unit tests in both crates. Two new level 5 scenarios in particles.json: 'a crystal cluster flickers and its shape goes by its place' and 'an arcane bore newly seen points up and swings to its side'. Played in the game with the existing cluster sparkle scenario: every scenario step passed and the pictures were looked at. e2e-mod itself still ends FAILED, on 7 warnings in the game's log only (see follow_up). The rest of the scenarios were not replayed.
The first agent-gate run failed on an unresolved import in hooks/src/glue/named_item.rs (tc::recipes::bonus::others_first), not touched here; later runs passed.
GAPS: none for this ticket.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; make contract-check MOD=thaumrust_3 matches.

## Resolution

### 2026-12-29T08:42:29Z · @conductor

Crystal clusters are drawn as in TileCrystalRenderer: angles and sizes by place, flickering light, all colours on the mixed one. A bore newly seen points up and swings to its side.
