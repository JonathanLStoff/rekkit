---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks paint mixer: the slider changes the shown colour but not the one that is mixed

As in the original: GuiPaintMixer's slider changes the picker's tone, the hex number and the colour box, but not selectedColor, so Mix sends the colour from before. Ported as it is; a person decides whether to keep it.

## Decisions

### 2026-12-30T15:21:28Z · @conductor

Decided by the user on 2026-12-30: the port mixes the shown colour, also after moving the slider. In work.

## Resolution

### 2026-12-30T15:44:28Z · @conductor

User's decision of 2026-12-30: the port mixes the shown colour. Played in ps1: the screen shows 83FF80 after the slider, and the can gets 0x83FF80.
