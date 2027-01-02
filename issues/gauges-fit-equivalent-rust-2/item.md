---
created: 2026-12-26
updated: 2026-12-26
type: bug
status: open
priority: high
epic: equivalent-exchange-2
labels:
- mod:equivalent_rust_2
- step:8
---

# equivalent_rust_2: 4 GUI gauges do not fill their wells

The redrawn fill and well have different shapes, as in @ic2-gui-gauges.

- GuiDMFurnace:29 dmfurnace at 49,36 from 179,0 size 14x14: full, it covers 54% of its well; the original's covers 100%
- GuiDMFurnace:33 dmfurnace at 73,34 from 179,14 size 25x16: full, it covers 49% of its well; the original's covers 100%
- GuiRMFurnace:29 rmfurnace at 65,36 from 210,0 size 14x14: full, it covers 54% of its well; the original's covers 100%
- GuiRMFurnace:33 rmfurnace at 88,34 from 210,14 size 24x16: full, it covers 49% of its well; the original's covers 100%

Done: `make gui-gauges MOD=equivalent_rust_2` has no PROBLEM, and the gauges it lists as `look` are checked by eye against the original's sheet.
