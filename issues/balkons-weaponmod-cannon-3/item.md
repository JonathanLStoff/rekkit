---
created: 2026-12-29
updated: 2026-12-29
type: task
status: open
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:entities-models
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-cannon', '@balkons-weaponmod-training', '@balkons-weaponmod-entity-3', '@balkons-weaponmod-contracts-5', '@balkons-weaponmod-contracts-6']
---

# balkons_weaponmod: Cannon and training dummy models

Both renderers as ModelPart trees with the spec's boxes, turned and rocked by the synced state; the barrel follows the pitch; a powered cannon flickers by itself, not with the others. Done: both look as the original from four sides (compare with the boxes in the spec), and the L1 scenarios pass.

Size: ~110k tokens.
Covers: cannon, training_dummy
Read first: spec Cannon model, Training dummy model, Entities on Horizon
Java: WM_RenderCannon#renderCannon
Files: mods/balkons_weaponmod/hooks/src/entities/models.rs
