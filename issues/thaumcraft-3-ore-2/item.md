---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: thaumcraft-3-4
---

# thaumrust_3: ore generation tickets need chunk_regeneration for three of their scenarios

The harness world is superflat with no stone, so tries per chunk and heights are only shown by saving a stone chunk under one regen_key and loading it under another. Order chunk_regeneration and the config command before the final check of the cinnabar, amber and infused stone tickets, or close those on the placing scenarios first.
