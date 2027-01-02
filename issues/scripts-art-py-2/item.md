---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: tooling-test-writers
---

# scripts/art.py read_png: support interlaced PNGs, or name interlacing in the error

One interlaced original sheet in textures/gui crashes contract-check for the whole mod, and the message blames bit depth 8, which is supported. It happened here with gui_researchback.png, gui_infusionworkbench.png and guigolemclay2.png.
