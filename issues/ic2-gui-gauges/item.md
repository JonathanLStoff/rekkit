---
created: 2026-12-26
updated: 2026-12-26
type: bug
status: open
priority: high
epic: industrialcraft-2
labels:
- mod:inrustrialcraft_2
- step:8
---

# IC2 GUI gauges do not fill their wells (13 gauges)

Reported by the user: the BatBox's energy bar is not tall enough for its indicator, and the other gauges fit no better.

Cause: `mods/inrustrialcraft_2/art/gui.json` draws the fill as an arrow or a triangle and the well as a plain box. The Rust draws at the original's spot and size (except the crop matron, its own ticket). The original's store gauge is a red battery that fills its frame, not an arrow.

- GuiGenerator:35 GUIGenerator at 66,36 from 176,0 size 14x14: full, it covers 54% of its well; the original's covers 100%
- GuiGenerator:39 GUIGenerator at 94,35 from 176,14 size 24x17: full, it covers 50% of its well; the original's covers 100%
- GuiSolarGenerator:34 GUISolarGenerator at 80,45 from 176,0 size 14x14: full, it covers 76% of its well; the original's covers 100%
- GuiCanner:39 GUICanner at 74,36 from 176,15 size 34x13: full, it covers 50% of its well; the original's covers 100%
- GuiCompressor:40 GUICompressor at 79,34 from 176,14 size 25x16: full, it covers 49% of its well; the original's covers 100%
- GuiCropmatron:35 GUICropmatron at 26,38 from 176,0 size 14x14: full, it covers 0% of its well; the original's covers 100%
- GuiElecFurnace:40 GUIElecFurnace at 79,34 from 176,14 size 25x16: full, it covers 49% of its well; the original's covers 100%
- GuiElectrolyzer:35 GUIElectrolyzer at 79,34 from 176,14 size 25x16: full, it covers 49% of its well; the original's covers 100%
- GuiExtractor:40 GUIExtractor at 79,34 from 176,14 size 25x16: full, it covers 49% of its well; the original's covers 100%
- GuiInduction:43 GUIInduction at 79,34 from 176,14 size 25x16: full, it covers 49% of its well; the original's covers 100%
- GuiMacerator:40 GUIMacerator at 79,34 from 176,14 size 25x16: full, it covers 49% of its well; the original's covers 100%
- GuiRecycler:40 GUIRecycler at 79,34 from 176,14 size 25x16: full, it covers 49% of its well; the original's covers 100%
- GuiElectricBlock:50 GUIElectricBlock at 79,34 from 176,14 size 25x16: full, it covers 49% of its well; the original's covers 96%

Done: `make gui-gauges MOD=inrustrialcraft_2` has no PROBLEM, the pump's three gauges it cannot read are checked by eye, and each screen passes `expect_photo` with `gauge` at half and full (planning/test-plan.md).
