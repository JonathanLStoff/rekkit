---
created: 2026-12-26
updated: 2026-12-26
type: bug
status: open
priority: normal
epic: industrialcraft-2
labels:
- mod:inrustrialcraft_2
- step:8
---

# Crop-matron draws its energy bolt in the wrong place

`hooks/src/glue/cropmatron.rs:150` draws the bolt at 24,20 and `art/gui.json` puts its well there. The original draws it at 26,38 (`GuiCropmatron.java:35`), where its sheet has the well; at 24,20 its sheet is bare panel. Found by `make gui-gauges`.

Done: both moved, and the `gauge` proof passes.
