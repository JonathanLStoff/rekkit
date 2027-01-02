---
created: 2026-12-26
updated: 2026-12-26
type: bug
status: open
priority: high
epic: absurdly-gabby-corn
labels:
- mod:buildrust
- step:8
---

# buildrust: 3 GUI gauges do not fill their wells

The redrawn fill and well have different shapes, as in @ic2-gui-gauges.

- GuiBlueprintLibrary:92 library_rw at 50,61 from 98,16 size 100x16: full, it covers 87% of its well; the original's covers 100%
- GuiTemplate:46 template_gui at 79,34 from 176,14 size 25x16: full, it covers 49% of its well; the original's covers 100%
- GuiSteamEngine:31 steam_engine_gui at 80,24 from 176,0 size 14x14: full, it covers 54% of its well; the original's covers 100%

Done: `make gui-gauges MOD=buildrust` has no PROBLEM, and the gauges it lists as `look` are checked by eye against the original's sheet.
