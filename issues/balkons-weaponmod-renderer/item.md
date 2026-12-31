---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: balkons-weaponmod-5
---

# balkons_weaponmod: renderer must build the cannon model on a 64x32 layout

cannon.png is 128x64 at 2 px a texel; a ModelPart built with a 128x64 texture size would sample the wrong pixels. The training dummy's file is entity/dummy, not entity/training_dummy, and the blunder shot uses entity/musket_bullet.
