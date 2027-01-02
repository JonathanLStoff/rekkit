---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# contract-check: a model with parent minecraft:block/block is reported as 'a vanilla or unknown model'

The brain jar model with its own elements was reported while its parent was minecraft:block/block with one #all texture, and passed with minecraft:block/cube and a texture key per face, same geometry. arcane_alembic (also block/block with #all) gets the same message; crucible, infernal_furnace and infusion_altar get it too, their models were not read.
