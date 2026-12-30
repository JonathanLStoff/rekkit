---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: thaumcraft-3-4
---

# thaumrust_3 markers: the coloured overlay sprite ss_core.png#65 is not in a checked field

BlockMarkerRenderer draws #64 and then #65 tinted BlockMarkerItem.colors[meta] on every side. faces names only #64, so a port with 16 identical uncoloured markers could pass the face check. The colour needs a photo step or a field for a tinted overlay.
