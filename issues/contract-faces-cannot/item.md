---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: thaumcraft-3-4
---

# Contract faces cannot state a tinted overlay (thaumrust_3 markers)

BlockMarkerRenderer:23-39 draws ss_core.png 65 in the marker's colour over sprite 64 on all six sides. The contract only names 64, so a port that leaves the overlay out, or tints it wrongly, could pass the texture check. The colours are in each file's notes; the faces format or a photo check should cover them.
