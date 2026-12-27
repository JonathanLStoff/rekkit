---
created: 2026-12-26
updated: 2026-12-26
type: bug
status: open
priority: high
epic: redpower-2
labels:
- mod:rustpower_2
- step:8
---

# rustpower_2: 11 GUI gauges do not fill their wells

The redrawn fill and well have different shapes, as in @ic2-gui-gauges.

- GuiCPU:58 cpugui at 102,99 from 227,32 size 8x8: full, it covers 81% of its well; the original's covers 100%
- GuiCPU:60 cpugui at 102,112 from 227,32 size 8x8: full, it covers 81% of its well; the original's covers 100%
- GuiBatteryBox:39 batbox at 82,37 from 197,0 size 10x8: full, it covers 60% of its well; the original's covers 100%
- GuiBatteryBox:43 batbox at 82,55 from 197,8 size 10x8: full, it covers 61% of its well; the original's covers 100%
- GuiBlueAlloyFurnace:30 btafurnace at 107,34 from 176,0 size 25x16: full, it covers 48% of its well; the original's covers 100%
- GuiBlueFurnace:30 btfurnace at 89,34 from 176,0 size 25x16: full, it covers 48% of its well; the original's covers 100%
- GuiChargingBench:39 charging at 32,51 from 197,0 size 10x8: full, it covers 60% of its well; the original's covers 100%
- GuiFilter:37 filter9 at 122,59 from 176,0 size 4x4: full, it covers 75% of its well; the original's covers 100%
- GuiManager:52 manager at 158,78 from 187,0 size 4x4: full, it covers 75% of its well; the original's covers 100%
- GuiRegulator:41 regulator at 140,60 from 212,0 size 4x4: full, it covers 75% of its well; the original's covers 100%
- GuiRetriever:49 retriever at 122,59 from 187,0 size 4x4: full, it covers 75% of its well; the original's covers 100%

Done: `make gui-gauges MOD=rustpower_2` has no PROBLEM, and the gauges it lists as `look` are checked by eye against the original's sheet.
